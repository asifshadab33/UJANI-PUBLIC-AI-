//! User-configured OpenAI-compatible cloud gateway. Keys are never persisted.
use reqwest::{header, redirect::Policy, Url};
use serde::{Deserialize, Serialize};
use std::{net::{IpAddr, SocketAddr}, time::Duration};
use zeroize::{Zeroize, Zeroizing};
const MAX_PROMPT:usize=32*1024; const MAX_KEY:usize=4096; const MAX_OUTPUT:usize=64*1024;
#[derive(Serialize)]
struct ChatRequest<'a> {
 model: &'a str,
 messages: [ChatMessage<'a>; 1],
 #[serde(skip_serializing_if = "Option::is_none")]
 max_tokens: Option<u16>,
 #[serde(skip_serializing_if = "Option::is_none")]
 max_completion_tokens: Option<u16>,
 stream: bool,
}
const DEFAULT_MAX_TOKENS: u16 = 2_048;
const REASONING_MAX_COMPLETION_TOKENS: u16 = 8_192;

/// Identifies model families that normally use the newer completion-token field.
fn is_reasoning_model(model: &str) -> bool {
 let model = model.trim().to_ascii_lowercase();
 model.starts_with("gpt-5")
  || model.starts_with("o1")
  || model.starts_with("o3")
  || model.starts_with("o4")
}

/// Selects a provider token field. "auto" preserves standard-model behaviour while
/// allowing recognised reasoning models on custom/Azure endpoints to use the
/// completion-token field. Explicit overrides support provider deployment aliases.
fn token_limits(model: &str, preference: &str) -> Result<(Option<u16>, Option<u16>), String> {
 let use_completion_tokens = match preference {
  "auto" => is_reasoning_model(model),
  "max_tokens" => false,
  "max_completion_tokens" => true,
  _ => return Err("Token parameter must be auto, max_tokens, or max_completion_tokens.".into()),
 };
 let budget = if is_reasoning_model(model) || use_completion_tokens {
  REASONING_MAX_COMPLETION_TOKENS
 } else {
  DEFAULT_MAX_TOKENS
 };
 Ok(if use_completion_tokens { (None, Some(budget)) } else { (Some(budget), None) })
}
#[derive(Serialize)] struct ChatMessage<'a>{role:&'static str,content:&'a str}
#[derive(Deserialize)] struct ChatResponse{choices:Vec<Choice>, #[serde(default)] usage: Option<Usage>}
#[derive(Deserialize)] struct Usage { total_tokens: Option<u64> }

/// Text and optional provider-reported token usage returned by one approved cloud request.
#[derive(Debug)]
pub struct CloudExecutionResult { pub text: String, pub total_tokens: Option<u64> }
#[derive(Deserialize)] struct Choice{message:Message}
#[derive(Deserialize)] struct Message{content:MessageContent}
#[derive(Deserialize)]
#[serde(untagged)]
enum MessageContent {
 Text(String),
 Parts(Vec<MessageContentPart>),
}
#[derive(Deserialize)]
struct MessageContentPart { #[serde(default)] text: Option<String> }
impl MessageContent {
 fn into_text(self) -> String {
  match self {
   Self::Text(text) => text,
   Self::Parts(parts) => parts.into_iter().filter_map(|part| part.text).collect::<Vec<_>>().join("\n"),
  }
 }
}
fn validate_endpoint(endpoint:&str)->Result<Url,String>{
 if endpoint.len()>512||endpoint.chars().any(char::is_control){return Err("Endpoint must be a valid HTTPS URL of at most 512 characters.".into());}
 let url=Url::parse(endpoint.trim()).map_err(|_|"Enter a valid HTTPS API endpoint.".to_string())?;
 if url.scheme()!="https"||url.host_str().is_none()||url.username()!=""||url.password().is_some()||url.query().is_some()||url.fragment().is_some(){return Err("Endpoint must use HTTPS and cannot contain credentials, query, or fragment.".into());}
 let host=url.host_str().unwrap_or_default();
 if host.eq_ignore_ascii_case("localhost")||host.ends_with(".localhost"){return Err("Localhost endpoints are not accepted.".into());}
 // URL host strings may retain square brackets around IPv6 literals. Strip
 // only that presentation syntax before IP parsing so loopback/private IPv6
 // addresses cannot bypass the literal-address policy.
 let raw_host=host.trim_start_matches('[').trim_end_matches(']');
 if let Ok(ip)=raw_host.parse::<IpAddr>(){if !is_public_ip(ip){return Err("Literal IP endpoints must be globally routable public addresses; private, loopback, link-local, multicast, broadcast, and reserved ranges are blocked.".into());}}
 Ok(url)
}
/// Returns the validated hostname for provenance without including endpoint paths or credentials.
pub fn endpoint_host(endpoint: &str) -> Option<String> {
    validate_endpoint(endpoint).ok()?.host_str().map(str::to_owned)
}

fn validate_mode(mode:&str)->Result<(),String>{
 if mode == "fortress" { return Err("Fortress mode is local-only; external transfer is blocked.".into()); }
 if mode != "smart" { return Err("The BYOK cloud gateway is available in Smart mode only; Worker/Partner peer execution is not implemented and Fortress is local-only.".into()); }
 Ok(())
}
fn validate(endpoint:&str,model:&str,key:&str,prompt:&str,approved:bool)->Result<Url,String>{
 if !approved{return Err("Cloud transfer was not approved for this task. No request was sent.".into());}
 let url=validate_endpoint(endpoint)?;
 if !ujani_core::validate_model_identifier(model){return Err("Model name must be a supported identifier of at most 128 characters, without whitespace or path traversal.".into());}
 if key.trim().is_empty()||key.len()>MAX_KEY||key.chars().any(char::is_control){return Err("Enter a valid API key (maximum 4 KiB).".into());}
 if prompt.trim().is_empty()||prompt.len()>MAX_PROMPT{return Err("Cloud prompt must be non-empty and no larger than 32 KiB.".into());}
 Ok(url)
}
fn is_public_ip(ip: IpAddr) -> bool {
 match ip {
  IpAddr::V4(v) => {
   let o = v.octets();
   let shared = o[0] == 100 && (64..=127).contains(&o[1]);
   let protocol = o[0] == 192 && o[1] == 0 && o[2] == 0;
   let documentation = (o[0] == 192 && o[1] == 0 && o[2] == 2)
    || (o[0] == 198 && o[1] == 51 && o[2] == 100)
    || (o[0] == 203 && o[1] == 0 && o[2] == 113);
   let benchmarking = o[0] == 198 && (o[1] == 18 || o[1] == 19);
   // Deprecated 6to4 relay space is not a valid direct public destination.
   let six_to_four_relay = o[0] == 192 && o[1] == 88 && o[2] == 99;
   !(v.is_private() || v.is_loopback() || v.is_link_local() || v.is_unspecified()
    || v.is_multicast() || v.is_broadcast() || o[0] == 0 || o[0] >= 240
    || shared || protocol || documentation || benchmarking || six_to_four_relay)
  },
  IpAddr::V6(v) => {
   if let Some(mapped) = v.to_ipv4_mapped() { return is_public_ip(IpAddr::V4(mapped)); }
   let segments = v.segments();
   let global_unicast = (segments[0] & 0xe000) == 0x2000;
   let documentation = segments[0] == 0x2001 && segments[1] == 0x0db8;
   // Reject special-purpose transition/relay prefixes. In particular, 6to4
   // can embed an IPv4 destination and Teredo can tunnel to one, defeating a
   // policy that only checks the outer IPv6 address for global-unicast scope.
   let special_purpose_2001 = segments[0] == 0x2001 && segments[1] <= 0x01ff;
   let six_to_four = segments[0] == 0x2002;
   let documentation_3fff = segments[0] == 0x3fff && (segments[1] & 0xf000) == 0;
   global_unicast && !documentation && !special_purpose_2001 && !six_to_four
    && !documentation_3fff && !v.is_loopback() && !v.is_unique_local()
    && !v.is_unicast_link_local() && !v.is_unspecified() && !v.is_multicast()
  }
 }
}

async fn resolve_public_addresses(url: &Url) -> Result<Vec<SocketAddr>, String> {
 let host = url.host_str().ok_or_else(|| "Cloud endpoint has no host.".to_string())?;
 let port = url.port_or_known_default().ok_or_else(|| "Cloud endpoint has no valid port.".to_string())?;
 let raw_host = host.trim_start_matches('[').trim_end_matches(']');
 if let Ok(ip) = raw_host.parse::<IpAddr>() {
  if !is_public_ip(ip) { return Err("Cloud endpoint resolves to a private or reserved address.".into()); }
  return Ok(vec![SocketAddr::new(ip, port)]);
 }
 let resolved = tokio::net::lookup_host((raw_host, port)).await
  .map_err(|_| "Could not resolve the cloud provider hostname.".to_string())?
  .collect::<Vec<_>>();
 validate_resolved_addresses(resolved)
}

/// Reject empty DNS results and any mixed public/private answer set. Do not
/// silently discard unsafe answers because that can mask DNS rebinding or split
/// resolver behaviour.
fn validate_resolved_addresses(resolved: Vec<SocketAddr>) -> Result<Vec<SocketAddr>, String> {
 if resolved.is_empty() || resolved.iter().any(|address| !is_public_ip(address.ip())) {
  return Err("Cloud hostname resolved to a private, local, or reserved address; request blocked.".into());
 }
 Ok(resolved)
}

/// Validate all local BYOK request fields before reserving quota or starting network work.
pub fn validate_request(
    endpoint: &str,
    model: &str,
    api_key: &str,
    prompt: &str,
    mode: &str,
    approved: bool,
    token_parameter: &str,
) -> Result<(), String> {
    validate_mode(mode)?;
    let _url = validate(endpoint, model, api_key, prompt, approved)?;
    let _limits = token_limits(model, token_parameter)?;
    Ok(())
}

/// The dispatch callback is the durable boundary after all local validation and DNS checks.
/// Sends one validated, user-approved BYOK request and marks the exact dispatch boundary.
#[allow(clippy::too_many_arguments)]
pub async fn execute(endpoint:String,model:String,api_key:String,prompt:String,mode:String,approved:bool,token_parameter:String,on_dispatch:impl FnOnce())->Result<CloudExecutionResult,String>{
 let api_key = Zeroizing::new(api_key);
 validate_request(&endpoint,&model,api_key.as_str(),&prompt,&mode,approved,&token_parameter)?;
 let url=validate(&endpoint,&model,api_key.as_str(),&prompt,approved)?;
 let host = url.host_str().ok_or_else(|| "Cloud endpoint has no host.".to_string())?.trim_start_matches('[').trim_end_matches(']').to_string();
 let addresses = resolve_public_addresses(&url).await?;
 let mut headers=header::HeaderMap::new();
 let mut auth_text=format!("Bearer {}",api_key.trim());
 let mut auth=header::HeaderValue::from_str(&auth_text).map_err(|_|"API key cannot be used in an authorization header.".to_string())?;
 auth_text.zeroize();
 auth.set_sensitive(true); headers.insert(header::AUTHORIZATION,auth); headers.insert(header::CONTENT_TYPE,header::HeaderValue::from_static("application/json"));
 let client=reqwest::Client::builder().connect_timeout(Duration::from_secs(10)).timeout(Duration::from_secs(90)).redirect(Policy::none()).no_proxy().resolve_to_addrs(&host, &addresses).default_headers(headers).build().map_err(|e|format!("Could not initialise cloud client: {e}"))?;
 let (max_tokens, max_completion_tokens) = token_limits(&model, &token_parameter)?;
 let body=ChatRequest {
  model:&model,
  messages:[ChatMessage{role:"user",content:&prompt}],
  max_tokens,
  max_completion_tokens,
  stream:false,
 };
 on_dispatch();
 let response=client.post(url).json(&body).send().await.map_err(|e|format!("Cloud request failed: {e}"))?;
 let status=response.status(); if !status.is_success(){return Err(format!("Cloud provider returned HTTP {status}. Check endpoint, model, key, quota, and billing."));}
 if response.content_length().is_some_and(|n|n>MAX_OUTPUT as u64){return Err("Cloud response exceeds the 64 KiB output limit.".into());}
 let mut response = response;
 let mut bytes = Vec::new();
 while let Some(chunk) = response.chunk().await.map_err(|e| format!("Could not read cloud response: {e}"))? {
  if bytes.len().saturating_add(chunk.len()) > MAX_OUTPUT {
   return Err("Cloud response exceeds the 64 KiB output limit.".into());
  }
  bytes.extend_from_slice(&chunk);
 }
 let parsed:ChatResponse=serde_json::from_slice(&bytes).map_err(|e|format!("Provider response was not valid OpenAI-compatible Chat Completions JSON: {e}"))?;
 let total_tokens = parsed.usage.and_then(|usage| usage.total_tokens).filter(|tokens| *tokens > 0);
 let text = parsed.choices.into_iter().next().map(|c|c.message.content.into_text()).filter(|s|!s.trim().is_empty()).ok_or_else(||"Cloud provider returned no assistant message.".to_string())?;
 Ok(CloudExecutionResult { text, total_tokens })
}
#[cfg(test)] mod tests{use super::*;#[test]fn provider_content_accepts_string_and_text_parts(){
 let plain: ChatResponse=serde_json::from_str(r#"{"choices":[{"message":{"content":"hello"}}]}"#).unwrap();
 assert_eq!(plain.choices.into_iter().next().unwrap().message.content.into_text(),"hello");
 let parts: ChatResponse=serde_json::from_str(r#"{"choices":[{"message":{"content":[{"type":"text","text":"first"},{"type":"text","text":"second"}]}}]}"#).unwrap();
 assert_eq!(parts.choices.into_iter().next().unwrap().message.content.into_text(),"first\nsecond");
}
#[test]fn provider_content_ignores_non_text_parts_without_failing(){
 let parts: ChatResponse=serde_json::from_str(r#"{"choices":[{"message":{"content":[{"type":"image","image_url":"data:image/png;base64,AAAA"},{"type":"text","text":"answer"}]}}]}"#).unwrap();
 assert_eq!(parts.choices.into_iter().next().unwrap().message.content.into_text(),"answer");
}
#[test]fn parses_provider_usage_when_available(){
 let response: ChatResponse=serde_json::from_str(r#"{"choices":[{"message":{"content":"answer"}}],"usage":{"prompt_tokens":12,"completion_tokens":8,"total_tokens":20}}"#).unwrap();
 assert_eq!(response.usage.and_then(|usage| usage.total_tokens).filter(|tokens| *tokens > 0),Some(20));
 let zero: ChatResponse=serde_json::from_str(r#"{"choices":[{"message":{"content":"answer"}}],"usage":{"total_tokens":0}}"#).unwrap();
 assert_eq!(zero.usage.and_then(|usage| usage.total_tokens).filter(|tokens| *tokens > 0),None);
}
#[test]fn requires_consent(){assert!(validate("https://api.example.com/v1/chat/completions","m","k","hi",false).is_err());}
#[test]fn only_smart_mode_can_use_the_byok_cloud_gateway(){assert!(validate_mode("fortress").is_err());assert!(validate_mode("smart").is_ok());assert!(validate_mode("worker").is_err());assert!(validate_mode("partner").is_err());assert!(validate_mode("unknown").is_err());}
#[test]fn endpoint_requires_safe_https(){assert!(!is_public_ip("10.0.0.1".parse().unwrap()));assert!(!is_public_ip("127.0.0.1".parse().unwrap()));assert!(!is_public_ip("198.51.100.10".parse().unwrap()));assert!(!is_public_ip("224.0.0.1".parse().unwrap()));assert!(!is_public_ip("255.255.255.255".parse().unwrap()));assert!(!is_public_ip("::ffff:127.0.0.1".parse().unwrap()));assert!(is_public_ip("8.8.8.8".parse().unwrap()));assert!(validate_endpoint("http://api.example.com").is_err());assert!(validate_endpoint("https://localhost/a").is_err());assert!(validate_endpoint("https://127.0.0.1/a").is_err());assert!(validate_endpoint("https://user:pass@example.com/a").is_err());assert!(validate_endpoint("https://api.example.com/v1/chat/completions").is_ok());}
#[test]fn automatic_token_selection_supports_reasoning_models_on_custom_hosts(){
 assert_eq!(token_limits("gpt-5","auto").unwrap(),(None,Some(REASONING_MAX_COMPLETION_TOKENS)));
 assert_eq!(token_limits("o3-mini","auto").unwrap(),(None,Some(REASONING_MAX_COMPLETION_TOKENS)));
 assert_eq!(token_limits("gpt-4o","auto").unwrap(),(Some(DEFAULT_MAX_TOKENS),None));
}
#[test]fn custom_provider_deployment_aliases_can_override_the_token_field(){
 assert_eq!(token_limits("azure-deployment-17","max_completion_tokens").unwrap(),(None,Some(REASONING_MAX_COMPLETION_TOKENS)));
 assert_eq!(token_limits("provider-model","max_tokens").unwrap(),(Some(DEFAULT_MAX_TOKENS),None));
 assert!(token_limits("provider-model","invalid").is_err());
}
#[test]fn input_limits_are_enforced(){assert!(validate("https://api.example.com/a"," ","k","hi",true).is_err());assert!(validate("https://api.example.com/a","m","","hi",true).is_err());assert!(validate("https://api.example.com/a","m","k",&"x".repeat(MAX_PROMPT+1),true).is_err());}}


#[cfg(test)]
mod cloud_gateway_boundary_regression_tests {
    use super::*;

    #[test]
    fn endpoint_rejects_credentials_query_fragment_and_local_names() {
        for endpoint in [
            "https://user:secret@example.com/v1",
            "https://api.example.com/v1?token=secret",
            "https://api.example.com/v1#fragment",
            "https://localhost/v1",
            "https://service.localhost/v1",
        ] {
            assert!(validate_endpoint(endpoint).is_err(), "accepted {endpoint}");
        }
    }

    #[test]
    fn endpoint_provenance_contains_only_the_validated_host() {
        assert_eq!(
            endpoint_host("https://api.example.com/v1/chat/completions"),
            Some("api.example.com".to_string())
        );
        assert_eq!(endpoint_host("http://api.example.com/v1"), None);
    }

    #[test]
    fn cloud_destination_filter_rejects_special_and_non_global_addresses() {
        for address in [
            "0.0.0.0", "100.64.0.1", "169.254.1.1", "192.0.2.1",
            "198.18.0.1", "203.0.113.1", "192.88.99.1", "224.0.0.1", "255.255.255.255",
            "::", "::1", "fc00::1", "fe80::1", "2001:db8::1",
            "2001:0::1", "2001:100::1", "2002:0808:0808::1", "3fff:0::1",
            "::ffff:10.0.0.1",
        ] {
            let ip: IpAddr = address.parse().unwrap();
            assert!(!is_public_ip(ip), "accepted non-global address {address}");
        }
        for address in ["8.8.8.8", "2606:4700:4700::1111"] {
            let ip: IpAddr = address.parse().unwrap();
            assert!(is_public_ip(ip), "rejected public address {address}");
        }
    }

    #[test]
    fn dns_resolution_rejects_empty_and_mixed_public_private_answer_sets() {
        assert!(validate_resolved_addresses(Vec::new()).is_err());
        let safe = vec![
            "8.8.8.8:443".parse().unwrap(),
            "[2606:4700:4700::1111]:443".parse().unwrap(),
        ];
        assert_eq!(validate_resolved_addresses(safe.clone()).unwrap(), safe);

        let mixed = vec![
            "8.8.8.8:443".parse().unwrap(),
            "127.0.0.1:443".parse().unwrap(),
        ];
        assert!(validate_resolved_addresses(mixed).is_err());

        for blocked in ["10.0.0.2:443", "169.254.1.1:443", "[::1]:443", "[fc00::1]:443"] {
            let answer = vec![blocked.parse().unwrap()];
            assert!(validate_resolved_addresses(answer).is_err(), "accepted {blocked}");
        }
    }

    #[test]
    fn cloud_transfer_requires_explicit_approval_before_dispatch_eligibility() {
        let result = validate_request(
            "https://api.example.com/v1/chat/completions",
            "provider-model",
            "test-key",
            "test prompt",
            "smart",
            false,
            "auto",
        );
        assert!(result.unwrap_err().contains("not approved"));
    }
}


#[cfg(test)]
mod cloud_gateway_mode_and_input_boundary_tests {
    use super::*;

    #[test]
    fn only_smart_mode_is_eligible_for_the_byok_gateway() {
        assert!(validate_mode("smart").is_ok());
        for mode in ["fortress", "worker", "partner", "unknown"] {
            assert!(validate_mode(mode).is_err(), "accepted mode {mode}");
        }
    }

    #[test]
    fn rejects_invalid_token_parameter_and_control_character_api_keys() {
        assert!(validate_request(
            "https://api.example.com/v1", "provider-model", "key", "prompt",
            "smart", true, "invalid"
        ).is_err());
        assert!(validate_request(
            "https://api.example.com/v1", "provider-model", "key\nInjected: true", "prompt",
            "smart", true, "auto"
        ).is_err());
    }

    #[test]
    fn cloud_request_requires_nonempty_prompt_and_explicit_approval() {
        assert!(validate_request(
            "https://api.example.com/v1", "provider-model", "key", " ",
            "smart", true, "auto"
        ).is_err());
        assert!(validate_request(
            "https://api.example.com/v1", "provider-model", "key", "prompt",
            "smart", false, "auto"
        ).is_err());
    }
}


#[cfg(test)]
mod cloud_endpoint_ssrf_regression_tests {
    use super::*;
    use std::net::SocketAddr;

    fn address(value: &str) -> SocketAddr {
        value.parse().expect("test socket address must parse")
    }

    #[test]
    fn cloud_endpoint_rejects_local_and_credentialed_destinations() {
        for endpoint in [
            "http://api.example.com/v1",
            "https://localhost/v1",
            "https://service.localhost/v1",
            "https://127.0.0.1/v1",
            "https://[::1]/v1",
            "https://user:secret@api.example.com/v1",
            "https://api.example.com/v1?token=secret",
            "https://api.example.com/v1#fragment",
        ] {
            assert!(
                validate_endpoint(endpoint).is_err(),
                "unsafe endpoint was accepted: {endpoint}"
            );
        }

        assert!(validate_endpoint("https://api.example.com/v1").is_ok());
    }

    #[test]
    fn cloud_dns_resolution_rejects_empty_or_mixed_public_private_answers() {
        assert!(validate_resolved_addresses(Vec::new()).is_err());

        let mixed = vec![
            address("8.8.8.8:443"),
            address("10.0.0.8:443"),
        ];
        assert!(
            validate_resolved_addresses(mixed).is_err(),
            "a mixed DNS answer set must fail closed rather than discard private addresses"
        );
    }

    #[test]
    fn cloud_dns_resolution_rejects_ipv4_special_purpose_ranges() {
        for value in [
            "0.0.0.1:443",
            "10.0.0.1:443",
            "100.64.0.1:443",
            "127.0.0.1:443",
            "169.254.1.1:443",
            "192.0.0.9:443",
            "192.0.2.1:443",
            "192.88.99.1:443",
            "198.18.0.1:443",
            "198.51.100.1:443",
            "203.0.113.1:443",
            "224.0.0.1:443",
            "240.0.0.1:443",
        ] {
            assert!(
                validate_resolved_addresses(vec![address(value)]).is_err(),
                "special-purpose IPv4 address was accepted: {value}"
            );
        }
    }

    #[test]
    fn cloud_dns_resolution_rejects_ipv6_local_mapped_and_transition_addresses() {
        for value in [
            "[::1]:443",
            "[::ffff:127.0.0.1]:443",
            "[fc00::1]:443",
            "[fe80::1]:443",
            "[ff02::1]:443",
            "[2001:db8::1]:443",
            "[2001:0::1]:443",
            "[2002:7f00:1::1]:443",
        ] {
            assert!(
                validate_resolved_addresses(vec![address(value)]).is_err(),
                "special-purpose IPv6 address was accepted: {value}"
            );
        }
    }

    #[test]
    fn cloud_dns_resolution_accepts_global_unicast_addresses() {
        let resolved = validate_resolved_addresses(vec![
            address("8.8.8.8:443"),
            address("[2001:4860:4860::8888]:443"),
        ])
        .expect("public global-unicast DNS answers should be accepted");
        assert_eq!(resolved.len(), 2);
    }
}
