//! GitHub sends RFC 3339 strings; PRism stores Unix seconds.

use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::model::Timestamp;

pub(super) fn unix(value: Option<&str>) -> Timestamp {
    value
        .and_then(|text| OffsetDateTime::parse(text, &Rfc3339).ok())
        .map(|time| time.unix_timestamp())
        .unwrap_or(0)
}

pub(super) fn optional(value: Option<&str>) -> Option<Timestamp> {
    let text = value?;
    OffsetDateTime::parse(text, &Rfc3339)
        .ok()
        .map(|time| time.unix_timestamp())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rfc_3339_including_offsets() {
        assert_eq!(unix(Some("2026-05-19T10:00:00Z")), 1_779_184_800);
        assert_eq!(unix(Some("2026-05-19T20:00:00+10:00")), 1_779_184_800);
        assert_eq!(optional(Some("2026-05-19T10:00:00Z")), Some(1_779_184_800));
    }

    #[test]
    fn missing_or_broken_times_do_not_fail_the_mapping() {
        assert_eq!(unix(None), 0);
        assert_eq!(unix(Some("not a date")), 0);
        assert_eq!(optional(None), None);
        assert_eq!(optional(Some("not a date")), None);
    }
}
