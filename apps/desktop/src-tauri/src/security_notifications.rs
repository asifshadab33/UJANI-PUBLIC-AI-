//! Privacy-minimised metadata contract for optional Security Watch notifications.
//!
//! This module deliberately contains no mail transport, recipient, credential, prompt,
//! filesystem path, command-line, packet, diagnostic-bundle or free-form summary field.
//! Notification text is represented by an allowlisted template code. Local Security Watch
//! remains authoritative; this DTO is not evidence that email delivery exists.

use serde::{Deserialize, Serialize};

const MAX_IDENTIFIER_BYTES: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityNotificationSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SecurityNotificationMetadata {
    event_id: String,
    severity: SecurityNotificationSeverity,
    occurred_at_unix_ms: u64,
    category: SecurityNotificationCategory,
    summary_code: SecurityNotificationSummaryCode,
    local_alert_ref: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationMetadataError {
    InvalidIdentifier,
}

fn valid_identifier(value: &str) -> bool {
    let Some(first) = value.bytes().next() else {
        return false;
    };
    first.is_ascii_alphanumeric()
        && value.len() <= MAX_IDENTIFIER_BYTES
        && !value.contains("..")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
}

impl SecurityNotificationMetadata {
    /// Construct a bounded notification payload without accepting arbitrary prose.
    /// The summary is an allowlisted template code rendered by the trusted client.
    pub fn new(
        event_id: String,
        severity: SecurityNotificationSeverity,
        occurred_at_unix_ms: u64,
        category: SecurityNotificationCategory,
        summary_code: SecurityNotificationSummaryCode,
        local_alert_ref: String,
    ) -> Result<Self, NotificationMetadataError> {
        if !valid_identifier(&event_id) || !valid_identifier(&local_alert_ref) {
            return Err(NotificationMetadataError::InvalidIdentifier);
        }

        Ok(Self {
            event_id,
            severity,
            occurred_at_unix_ms,
            category,
            summary_code,
            local_alert_ref,
        })
    }

    pub fn event_id(&self) -> &str { &self.event_id }
    pub fn severity(&self) -> SecurityNotificationSeverity { self.severity }
    pub fn occurred_at_unix_ms(&self) -> u64 { self.occurred_at_unix_ms }
    pub fn category(&self) -> SecurityNotificationCategory { self.category }
    pub fn summary_code(&self) -> SecurityNotificationSummaryCode { self.summary_code }
    pub fn local_alert_ref(&self) -> &str { &self.local_alert_ref }
}


/// Categories are explicit so a future dispatcher cannot broaden delivery by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityNotificationCategory {
    Integrity,
    PolicyDrift,
    PermissionChange,
    ProviderHealth,
    LocalTaskFailure,
}

/// Static message-template identifiers only; never caller-provided notification prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityNotificationSummaryCode {
    IntegrityCheckNeedsAttention,
    PolicyDriftNeedsReview,
    PermissionChangeNeedsReview,
    ProviderHealthDegraded,
    LocalTaskFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationDeliveryMode {
    Immediate,
    Digest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuietHoursUtc {
    pub start_minute: u16,
    pub end_minute: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecurityNotificationPreferences {
    /// Versioned local preferences schema; unknown versions must be migrated explicitly.
    pub schema_version: u16,
    pub enabled: bool,
    /// Cached UI/policy state only; never proof of destination ownership or authority to send.
    /// A future dispatcher must independently verify the destination with its provider.
    pub destination_verified: bool,
    pub minimum_severity: SecurityNotificationSeverity,
    pub categories: Vec<SecurityNotificationCategory>,
    pub quiet_hours_utc: Option<QuietHoursUtc>,
    pub delivery_mode: NotificationDeliveryMode,
    pub max_messages_per_hour: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationPreferencesError {
    DestinationNotVerified,
    NoCategoriesSelected,
    InvalidRateLimit,
    InvalidQuietHours,
    DuplicateCategory,
    UnsupportedSchemaVersion,
}

impl Default for SecurityNotificationPreferences {
    fn default() -> Self {
        Self {
            schema_version: 1,
            enabled: false,
            destination_verified: false,
            minimum_severity: SecurityNotificationSeverity::Warning,
            categories: Vec::new(),
            quiet_hours_utc: None,
            delivery_mode: NotificationDeliveryMode::Immediate,
            max_messages_per_hour: 3,
        }
    }
}

impl SecurityNotificationPreferences {
    /// Validate before persistence or dispatch. Disabled preferences remain valid
    /// even when no destination has been configured or verified.
    pub fn validate(&self) -> Result<(), NotificationPreferencesError> {
        if self.schema_version != 1 {
            return Err(NotificationPreferencesError::UnsupportedSchemaVersion);
        }
        if !(1..=10).contains(&self.max_messages_per_hour) {
            return Err(NotificationPreferencesError::InvalidRateLimit);
        }
        if let Some(hours) = self.quiet_hours_utc {
            if hours.start_minute >= 1440
                || hours.end_minute >= 1440
                || hours.start_minute == hours.end_minute
            {
                return Err(NotificationPreferencesError::InvalidQuietHours);
            }
        }
        for (index, category) in self.categories.iter().enumerate() {
            if self.categories[index + 1..].contains(category) {
                return Err(NotificationPreferencesError::DuplicateCategory);
            }
        }
        if self.enabled {
            if !self.destination_verified {
                return Err(NotificationPreferencesError::DestinationNotVerified);
            }
            if self.categories.is_empty() {
                return Err(NotificationPreferencesError::NoCategoriesSelected);
            }
        }
        Ok(())
    }

    /// Advisory local category/severity filter only; never sufficient authorization to send.
    /// A future dispatcher must independently verify destination ownership and current consent.
    /// Quiet-hours scheduling and delivery rate limiting remain dispatcher duties.
    pub fn permits_event(
        &self,
        severity: SecurityNotificationSeverity,
        category: SecurityNotificationCategory,
    ) -> bool {
        if self.validate().is_err()
            || !self.enabled
            || !self.destination_verified
            || !self.categories.contains(&category)
        {
            return false;
        }
        severity_rank(severity) >= severity_rank(self.minimum_severity)
    }

    /// Apply the configured quiet-hours suppression to a UTC minute-of-day value.
    /// The interval is start-inclusive/end-exclusive and supports midnight wrap.
    /// Returns false for invalid preferences or an out-of-range clock value.
    pub fn permits_event_at_utc_minute(
        &self,
        severity: SecurityNotificationSeverity,
        category: SecurityNotificationCategory,
        minute_of_day: u16,
    ) -> bool {
        if minute_of_day >= 1440 || !self.permits_event(severity, category) {
            return false;
        }
        let Some(hours) = self.quiet_hours_utc else {
            return true;
        };
        let suppressed = if hours.start_minute < hours.end_minute {
            (hours.start_minute..hours.end_minute).contains(&minute_of_day)
        } else {
            minute_of_day >= hours.start_minute || minute_of_day < hours.end_minute
        };
        !suppressed
    }
}

fn severity_rank(severity: SecurityNotificationSeverity) -> u8 {
    match severity {
        SecurityNotificationSeverity::Info => 1,
        SecurityNotificationSeverity::Warning => 2,
        SecurityNotificationSeverity::Error => 3,
        SecurityNotificationSeverity::Critical => 4,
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
            SecurityNotificationCategory::Integrity,
            SecurityNotificationSummaryCode::IntegrityCheckNeedsAttention,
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
                "category",
                "event_id",
                "local_alert_ref",
                "occurred_at_unix_ms",
                "severity",
                "summary_code",
            ]
        );
    }

    #[test]
    fn identifiers_are_bounded_and_path_free() {
        assert_eq!(
            SecurityNotificationMetadata::new(
                "../private".into(),
                SecurityNotificationSeverity::Error,
                1,
                SecurityNotificationCategory::Integrity,
                SecurityNotificationSummaryCode::IntegrityCheckNeedsAttention,
                "alert-1".into(),
            )
            .unwrap_err(),
            NotificationMetadataError::InvalidIdentifier
        );
        assert_eq!(
            SecurityNotificationMetadata::new(
                "x".repeat(MAX_IDENTIFIER_BYTES + 1),
                SecurityNotificationSeverity::Error,
                1,
                SecurityNotificationCategory::Integrity,
                SecurityNotificationSummaryCode::IntegrityCheckNeedsAttention,
                "alert-1".into(),
            )
            .unwrap_err(),
            NotificationMetadataError::InvalidIdentifier
        );
    }

    #[test]
    fn summary_code_is_an_allowlisted_static_template_identifier() {
        let value = serde_json::to_value(sample()).unwrap();
        assert_eq!(value["summary_code"], "integrity_check_needs_attention");
        assert!(value.get("summary").is_none());
    }

    #[test]
    fn preferences_are_versioned_strictly_deserialized_and_policy_filtered() {
        let mut preferences = SecurityNotificationPreferences {
            enabled: true,
            destination_verified: true,
            minimum_severity: SecurityNotificationSeverity::Error,
            categories: vec![SecurityNotificationCategory::Integrity],
            ..SecurityNotificationPreferences::default()
        };

        assert!(preferences.permits_event(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity
        ));
        assert!(!preferences.permits_event(
            SecurityNotificationSeverity::Warning,
            SecurityNotificationCategory::Integrity
        ));
        assert!(!preferences.permits_event(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::ProviderHealth
        ));

        let encoded = serde_json::to_vec(&preferences).unwrap();
        let decoded: SecurityNotificationPreferences = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded, preferences);

        let unknown = String::from_utf8(encoded).unwrap().replace(
            "\"schema_version\":1",
            "\"schema_version\":1,\"unexpected\":true"
        );
        assert!(serde_json::from_str::<SecurityNotificationPreferences>(&unknown).is_err());

        preferences.schema_version = 2;
        assert_eq!(
            preferences.validate(),
            Err(NotificationPreferencesError::UnsupportedSchemaVersion)
        );
    }

    #[test]
    fn quiet_hours_suppress_daytime_and_overnight_intervals_with_exact_boundaries() {
        let mut preferences = SecurityNotificationPreferences {
            enabled: true,
            destination_verified: true,
            categories: vec![SecurityNotificationCategory::Integrity],
            quiet_hours_utc: Some(QuietHoursUtc {
                start_minute: 60,
                end_minute: 120,
            }),
            ..SecurityNotificationPreferences::default()
        };

        assert!(!preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            60
        ));
        assert!(!preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            119
        ));
        assert!(preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            120
        ));

        preferences.quiet_hours_utc = Some(QuietHoursUtc {
            start_minute: 1380,
            end_minute: 420,
        });
        assert!(!preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            23
        ));
        assert!(!preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            419
        ));
        assert!(preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            420
        ));
        assert!(preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            1379
        ));
        assert!(!preferences.permits_event_at_utc_minute(
            SecurityNotificationSeverity::Critical,
            SecurityNotificationCategory::Integrity,
            1440
        ));
    }

    #[test]
    fn notifications_are_disabled_by_default_and_require_verified_opt_in() {
        let defaults = SecurityNotificationPreferences::default();
        assert!(!defaults.enabled);
        assert!(defaults.validate().is_ok());

        let mut preferences = SecurityNotificationPreferences {
            enabled: true,
            categories: vec![SecurityNotificationCategory::Integrity],
            ..SecurityNotificationPreferences::default()
        };
        assert_eq!(
            preferences.validate(),
            Err(NotificationPreferencesError::DestinationNotVerified)
        );
        preferences.destination_verified = true;
        assert!(preferences.validate().is_ok());
    }

    #[test]
    fn notification_preferences_reject_empty_categories_duplicate_and_bad_rate() {
        let mut preferences = SecurityNotificationPreferences {
            enabled: true,
            destination_verified: true,
            ..SecurityNotificationPreferences::default()
        };
        assert_eq!(
            preferences.validate(),
            Err(NotificationPreferencesError::NoCategoriesSelected)
        );
        preferences.categories = vec![
            SecurityNotificationCategory::Integrity,
            SecurityNotificationCategory::Integrity,
        ];
        assert_eq!(
            preferences.validate(),
            Err(NotificationPreferencesError::DuplicateCategory)
        );
        preferences.categories = vec![SecurityNotificationCategory::Integrity];
        preferences.max_messages_per_hour = 0;
        assert_eq!(
            preferences.validate(),
            Err(NotificationPreferencesError::InvalidRateLimit)
        );
    }

    #[test]
    fn quiet_hours_are_bounded_and_must_have_distinct_endpoints() {
        let mut preferences = SecurityNotificationPreferences {
            quiet_hours_utc: Some(QuietHoursUtc {
                start_minute: 60,
                end_minute: 60,
            }),
            ..SecurityNotificationPreferences::default()
        };
        assert_eq!(
            preferences.validate(),
            Err(NotificationPreferencesError::InvalidQuietHours)
        );
        preferences.quiet_hours_utc = Some(QuietHoursUtc {
            start_minute: 1380,
            end_minute: 420,
        });
        assert!(preferences.validate().is_ok());
        preferences.quiet_hours_utc = Some(QuietHoursUtc {
            start_minute: 1440,
            end_minute: 420,
        });
        assert_eq!(
            preferences.validate(),
            Err(NotificationPreferencesError::InvalidQuietHours)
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
