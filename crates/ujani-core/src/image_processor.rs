//! Basic image-header inspection from user-supplied bytes; no filesystem access.
use crate::file_processor::valid_display_file_name;
use serde::{Deserialize, Serialize};

pub const MAX_IMAGE_BYTES: usize = 64 * 1024;
pub const MAX_ORIGINAL_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImageInfo {
    pub file_name: String,
    pub format: String,
    pub size_bytes: u64,
    pub dimensions: Option<(u32, u32)>,
    pub description: String,
}

/// Parse dimensions from JPEG start-of-frame markers within the bounded header bytes.
fn jpeg_dimensions(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 2 || data[..2] != [0xff, 0xd8] {
        return None;
    }
    let mut offset = 2usize;
    while offset + 1 < data.len() {
        if data[offset] != 0xff {
            return None;
        }
        while offset < data.len() && data[offset] == 0xff {
            offset += 1;
        }
        let marker = *data.get(offset)?;
        offset += 1;
        // Standalone markers do not carry segment lengths.
        if marker == 0xd8 || marker == 0xd9 || marker == 0x01 || (0xd0..=0xd7).contains(&marker) {
            if marker == 0xd9 {
                return None;
            }
            continue;
        }
        let length_bytes = data.get(offset..offset + 2)?;
        let segment_length = u16::from_be_bytes([length_bytes[0], length_bytes[1]]) as usize;
        if segment_length < 2 {
            return None;
        }
        let segment_end = offset.checked_add(segment_length)?;
        if segment_end > data.len() {
            return None;
        }
        // SOF marker families (excluding DHT/JPG/DAC markers).
        let is_sof = matches!(
            marker,
            0xc0 | 0xc1 | 0xc2 | 0xc3 | 0xc5 | 0xc6 | 0xc7 | 0xc9 | 0xca | 0xcb | 0xcd | 0xce | 0xcf
        );
        if is_sof {
            if segment_length < 8 {
                return None;
            }
            let component_count = data[offset + 7] as usize;
            let expected_length = 8usize.checked_add(3usize.checked_mul(component_count)?)?;
            if component_count == 0 || segment_length != expected_length {
                return None;
            }
            let height = u16::from_be_bytes([data[offset + 3], data[offset + 4]]) as u32;
            let width = u16::from_be_bytes([data[offset + 5], data[offset + 6]]) as u32;
            return (width > 0 && height > 0).then_some((width, height));
        }
        if marker == 0xda {
            // Start-of-scan means frame headers were not found in the prefix.
            return None;
        }
        offset = segment_end;
    }
    None
}

pub fn inspect_image(file_name: &str, data: &[u8], original_size_bytes: u64) -> Result<ImageInfo, String> {
    if !valid_display_file_name(file_name) { return Err("A valid image file name without path separators or control characters is required.".into()); }
    if data.is_empty() || data.len() > MAX_IMAGE_BYTES || original_size_bytes == 0 || original_size_bytes > MAX_ORIGINAL_IMAGE_BYTES || data.len() as u64 > original_size_bytes { return Err("Image must be 1 byte–20 MiB; only its first 64 KiB header is processed.".into()); }
    let ext = file_name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let (format, dimensions) = match ext.as_str() {
        "png" => {
            if data.len() < 24 || &data[..8] != b"\x89PNG\r\n\x1a\n" || &data[12..16] != b"IHDR" { return Err("Invalid PNG header or missing IHDR chunk.".into()); }
            let w = u32::from_be_bytes(data[16..20].try_into().map_err(|_| "Invalid PNG width.")?);
            let h = u32::from_be_bytes(data[20..24].try_into().map_err(|_| "Invalid PNG height.")?);
            if w == 0 || h == 0 { return Err("Invalid PNG dimensions.".into()); }
            ("PNG", Some((w, h)))
        }
        "jpg" | "jpeg" => {
            if data.len() < 3 || data[..2] != [0xff, 0xd8] { return Err("Invalid JPEG header.".into()); }
            ("JPEG", jpeg_dimensions(data))
        }
        "gif" => {
            if data.len() < 10 || !(&data[..6] == b"GIF87a" || &data[..6] == b"GIF89a") { return Err("Invalid GIF header.".into()); }
            let w = u16::from_le_bytes([data[6], data[7]]) as u32;
            let h = u16::from_le_bytes([data[8], data[9]]) as u32;
            if w == 0 || h == 0 { return Err("Invalid GIF dimensions.".into()); }
            ("GIF", Some((w, h)))
        }
        "webp" => {
            if data.len() < 12 || &data[..4] != "RIFF".as_bytes() || &data[8..12] != "WEBP".as_bytes() { return Err("Invalid WebP header.".into()); }
            ("WebP", None)
        }
        "bmp" => {
            if data.len() < 54 || &data[..2] != b"BM" { return Err("Invalid BMP header.".into()); }
            let dib_header_size = u32::from_le_bytes(data[14..18].try_into().map_err(|_| "Invalid BMP DIB header size.")?);
            if dib_header_size < 40 { return Err("Unsupported BMP DIB header; only 40-byte or larger Windows DIB headers are accepted.".into()); }
            let w = i32::from_le_bytes(data[18..22].try_into().map_err(|_| "Invalid BMP width.")?).unsigned_abs();
            let h = i32::from_le_bytes(data[22..26].try_into().map_err(|_| "Invalid BMP height.")?).unsigned_abs();
            if w == 0 || h == 0 { return Err("Invalid BMP dimensions.".into()); }
            ("BMP", Some((w, h)))
        }
        _ => return Err("Unsupported image type. Supported: PNG, JPEG, GIF, WebP and BMP.".into()),
    };
    let dimension_text = dimensions.map(|(w,h)| format!(", {w} × {h} pixels")).unwrap_or_else(|| ", dimensions unavailable from basic header inspection".into());
    Ok(ImageInfo { file_name: file_name.into(), format: format.into(), size_bytes: original_size_bytes, dimensions, description: format!("{format} image, {original_size_bytes} bytes{dimension_text}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_png_dimensions_from_header() {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&[0,0,0,13,b'I',b'H',b'D',b'R']);
        bytes.extend_from_slice(&640u32.to_be_bytes());
        bytes.extend_from_slice(&480u32.to_be_bytes());
        let info = inspect_image("sample.png", &bytes, bytes.len() as u64).unwrap();
        assert_eq!(info.dimensions, Some((640,480)));
    }

    #[test]
    fn rejects_mismatched_image_headers() {
        assert!(inspect_image("sample.png", b"not png", 7).is_err());
    }

    #[test]
    fn rejects_zero_dimensions_and_size_mismatches() {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&[0,0,0,13,b'I',b'H',b'D',b'R']);
        bytes.extend_from_slice(&0_u32.to_be_bytes());
        bytes.extend_from_slice(&10_u32.to_be_bytes());
        assert!(inspect_image("sample.png", &bytes, bytes.len() as u64).is_err());
        assert!(inspect_image("sample.png", &bytes, 1).is_err());
    }

    #[test]
    fn rejects_unsupported_and_oversized_headers() {
        assert!(inspect_image("sample.svg", b"<svg/>", 6).is_err());
        assert!(inspect_image("sample.png", &vec![0; MAX_IMAGE_BYTES + 1], (MAX_IMAGE_BYTES + 1) as u64).is_err());
    }

    #[test]
    fn rejects_path_like_and_control_character_image_names() {
        let jpeg = [0xff, 0xd8, 0xff];
        for name in ["../photo.jpg", "folder/photo.jpg", "photo\n.jpg", ".", ".."] {
            assert!(inspect_image(name, &jpeg, jpeg.len() as u64).is_err(), "accepted {name:?}");
        }
        assert!(inspect_image(&"n".repeat(256), &jpeg, jpeg.len() as u64).is_err());
        assert!(inspect_image("photo.jpg", &jpeg, jpeg.len() as u64).is_ok());
        #[cfg(windows)]
        {
            assert!(inspect_image(r"C:\Users\person\photo.jpg", &jpeg, jpeg.len() as u64).is_err());
            assert!(inspect_image("photo:stream.jpg", &jpeg, jpeg.len() as u64).is_err());
        }
    }
}


#[cfg(test)]
mod additional_format_tests {
    use super::*;

    #[test]
    fn inspects_jpeg_gif_webp_and_bmp_headers() {
        let jpeg = inspect_image("photo.jpg", &[0xff, 0xd8, 0xff], 3).unwrap();
        assert_eq!(jpeg.format, "JPEG");
        assert_eq!(jpeg.dimensions, None);

        let gif = inspect_image("animation.gif", b"GIF89a\x20\x00\x10\x00", 10).unwrap();
        assert_eq!(gif.format, "GIF");
        assert_eq!(gif.dimensions, Some((32, 16)));

        let webp = inspect_image("picture.webp", b"RIFF\x04\x00\x00\x00WEBP", 12).unwrap();
        assert_eq!(webp.format, "WebP");

        let mut bmp = vec![0_u8; 54];
        bmp[..2].copy_from_slice(b"BM");
        bmp[14..18].copy_from_slice(&40_u32.to_le_bytes());
        bmp[18..22].copy_from_slice(&32_i32.to_le_bytes());
        bmp[22..26].copy_from_slice(&16_i32.to_le_bytes());
        let bmp_info = inspect_image("bitmap.bmp", &bmp, bmp.len() as u64).unwrap();
        assert_eq!(bmp_info.dimensions, Some((32, 16)));
    }

    #[test]
    fn rejects_png_without_ihdr_and_legacy_os2_bmp_header() {
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend_from_slice(&[0, 0, 0, 13, b'B', b'A', b'D', b'!']);
        png.extend_from_slice(&1_u32.to_be_bytes());
        png.extend_from_slice(&1_u32.to_be_bytes());
        assert!(inspect_image("bad.png", &png, png.len() as u64).is_err());

        let mut bmp = vec![0_u8; 54];
        bmp[..2].copy_from_slice(b"BM");
        bmp[14..18].copy_from_slice(&12_u32.to_le_bytes());
        bmp[18..22].copy_from_slice(&32_i32.to_le_bytes());
        bmp[22..26].copy_from_slice(&16_i32.to_le_bytes());
        assert!(inspect_image("legacy-os2.bmp", &bmp, bmp.len() as u64).is_err());
    }

    #[test]
    fn reads_jpeg_dimensions_from_sof_marker_after_app_segment() {
        let mut jpeg = vec![0xff, 0xd8, 0xff, 0xe0, 0x00, 0x04, b'J', b'F'];
        jpeg.extend_from_slice(&[
            0xff, 0xc0, 0x00, 0x11, 8, 0x01, 0x2c, 0x02, 0x58, 3,
            1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0,
        ]);
        let info = inspect_image("photo.jpeg", &jpeg, jpeg.len() as u64).unwrap();
        assert_eq!(info.dimensions, Some((600, 300)));
    }

    #[test]
    fn malformed_jpeg_sof_is_reported_as_dimensions_unavailable() {
        let jpeg = [0xff, 0xd8, 0xff, 0xc0, 0x00, 0x04, 8, 0, 0];
        let info = inspect_image("photo.jpg", &jpeg, jpeg.len() as u64).unwrap();
        assert_eq!(info.dimensions, None);

        let mut short_components = vec![0xff, 0xd8, 0xff, 0xc0, 0x00, 0x08, 8, 0, 1, 0, 1, 3];
        short_components.extend_from_slice(&[1, 0x11, 0, 2, 0x11, 0]);
        let info = inspect_image("photo.jpg", &short_components, short_components.len() as u64).unwrap();
        assert_eq!(info.dimensions, None);

        // A SOF segment with trailing bytes beyond its component table is malformed.
        let extra_byte_sof = [
            0xff, 0xd8, 0xff, 0xc0, 0x00, 0x0c, 8, 0, 1, 0, 1, 1, 1, 0x11, 0, 0,
        ];
        let info = inspect_image("photo.jpg", &extra_byte_sof, extra_byte_sof.len() as u64).unwrap();
        assert_eq!(info.dimensions, None);
    }

    #[test]
    fn rejects_extension_and_header_mismatch_for_other_formats() {
        assert!(inspect_image("photo.jpg", b"GIF89a\x01\x00\x01\x00", 10).is_err());
        assert!(inspect_image("picture.webp", b"RIFF\x00\x00\x00\x00NOPE", 12).is_err());
        assert!(inspect_image("bitmap.bmp", b"not a bitmap header at all", 26).is_err());
    }
}
