//! Privacy-minimised metadata contract for optional Security Watch notifications.
//!
//! This module deliberately contains no mail transport, address, credential, prompt,
//! filesystem path, command-line, packet or diagnostic-bundle field. Local Security
//! Watch remains authoritative; this DTO is not evidence that email delivery exists.

use serde::Serialize;

const MAX_IDENTIFIER_BYTES: usize = 128;
const MAX_LABEL_BYTES: usize = 64;
const MAX_SUMMARY_BYTES: usize = 240;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityNotificationSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SecurityNotificationMetadata {
    pub event_id: String,
    pub severity: SecurityNotificationSeverity,
    pub occurred_at_unix_ms: u64,
    pub component: String,
    pub provenance: String,
    pub summary: String,
    pub local_alert_ref: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationMetadataError {
    InvalidIdentifier,
    InvalidLabel,
    InvalidSummary,
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_IDENTIFIER_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
}

fn valid_label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_LABEL_BYTES
        && !value.chars().any(char::is_control)
}

impl SecurityNotificationMetadata {
    /// Construct an allowlisted, bounded notification payload.
    ///
    /// Callers must pass a pre-redacted summary. This validator bounds and rejects
    /// control characters; it cannot infer or redact secrets embedded in prose.
    pub fn new(
        event_id: String,
        severity: SecurityNotificationSeverity,
        occurred_at_unix_ms: u64,
        component: String,
        provenance: String,
        summary: String,
        local_alert_ref: String,
    ) -> Result<Self, NotificationMetadataError> {
        if !valid_identifier(&event_id) || !valid_identifier(&local_alert_ref) {
            return Err(NotificationMetadataError::InvalidIdentifier);
        }
        if !valid_label(&component) || !valid_label(&provenance) {
            return Err(NotificationMetadataError::InvalidLabel);
        }
        if summary.is_empty()
            || summary.len() > MAX_SUMMARY_BYTES
            || summary.chars().any(char::is_control)
        {
            return Err(NotificationMetadataError::InvalidSummary);
        }

        Ok(Self {
            event_id,
            severity,
            occurred_at_unix_ms,
            component,
            provenance,
            summary,
            local_alert_ref,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SecurityNotificationMetadata {
        SecurityNotificationMetadata::new(
            "evt-01".into(),
            SecurityNotificationSeverity::Warning,
            1_800_000_000_000,
            "integrity".into(),
            "local_signature_check".into(),
            "A local integrity check needs attention.".into(),
            "alert-01".into(),
        )
        .unwrap()
    }

    #[test]
    fn serialized_payload_contains_only_allowlisted_metadata() {
        let value = serde_json::to_value(sample()).unwrap();
        let object = value.as_object().unwrap();
        let mut keys: Vec<_> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "component",
                "event_id",
                "local_alert_ref",
                "occurred_at_unix_ms",
                "provenance",
                "severity",
                "summary",
            ]
        );
    }

    #[test]
    fn identifiers_and_labels_are_bounded_and_control_free() {
        assert_eq!(
            SecurityNotificationMetadata::new(
                "../private".into(),
                SecurityNotificationSeverity::Error,
                1,
                "integrity".into(),
                "local".into(),
                "safe".into(),
                "alert-1".into(),
            )
            .unwrap_err(),
            NotificationMetadataError::InvalidIdentifier
        );
        assert_eq!(
            SecurityNotificationMetadata::new(
                "event-1".into(),
                SecurityNotificationSeverity::Error,
                1,
                "bad\nlabel".into(),
                "local".into(),
                "safe".into(),
                "alert-1".into(),
            )
            .unwrap_err(),
            NotificationMetadataError::InvalidLabel
        );
    }

    #[test]
    fn summary_is_bounded_and_rejects_control_characters() {
        let mut metadata = sample();
        metadata.summary = "x".repeat(MAX_SUMMARY_BYTES + 1);
        assert_eq!(
            SecurityNotificationMetadata::new(
                metadata.event_id,
                metadata.severity,
                metadata.occurred_at_unix_ms,
                metadata.component,
                metadata.provenance,
                metadata.summary,
                metadata.local_alert_ref,
            )
            .unwrap_err(),
            NotificationMetadataError::InvalidSummary
        );
    }

    #[test]
    fn metadata_contract_has_no_email_or_secret_fields() {
        let json = serde_json::to_string(&sample()).unwrap();
        for forbidden in [
            "email",
            "address",
            "credential",
            "password",
            "token",
            "prompt",
            "path",
            "command_line",
            "packet",
            "diagnostic_bundle",
        ] {
            assert!(!json.contains(forbidden));
        }
    }
}
