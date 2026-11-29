use std::{fmt::{Display, Formatter}, str::FromStr};

use serde::{Deserialize, Serialize};

/// An instant in time, (de)serialized as an RFC 3339 string.
///
/// see <https://github.com/cdevents/spec/blob/main/spec.md#timestamp>
///
/// Conversions to and from other date-time crates are available with the features:
/// - `jiff`: `jiff::Timestamp`
/// - `time`: `time::OffsetDateTime`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(jiff::Timestamp);

impl Timestamp {
    pub fn now() -> Self {
        Self(jiff::Timestamp::now())
    }
}

impl Display for Timestamp {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Timestamp {
    type Err = crate::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse()
            .map(Self)
            .map_err(|e: jiff::Error| crate::Error::InvalidTimestamp(Box::new(e)))
    }
}

#[cfg(feature = "jiff")]
impl From<jiff::Timestamp> for Timestamp {
    fn from(v: jiff::Timestamp) -> Self {
        Self(v)
    }
}

#[cfg(feature = "jiff")]
impl From<Timestamp> for jiff::Timestamp {
    fn from(v: Timestamp) -> Self {
        v.0
    }
}

#[cfg(feature = "time")]
/// # Panics
///
/// Panics if `v` is outside the range of `jiff::Timestamp`
/// (the first or last day of the years -9999 and 9999).
impl From<time::OffsetDateTime> for Timestamp {
    fn from(v: time::OffsetDateTime) -> Self {
        jiff::Timestamp::from_nanosecond(v.unix_timestamp_nanos())
            .map(Self)
            .expect("time::OffsetDateTime should be inside jiff::Timestamp range")
    }
}

#[cfg(feature = "time")]
impl From<Timestamp> for time::OffsetDateTime {
    fn from(v: Timestamp) -> Self {
        time::OffsetDateTime::from_unix_timestamp_nanos(v.0.as_nanosecond())
            .expect("jiff::Timestamp range is inside time::OffsetDateTime range")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_roundtrip_keeps_rfc3339_text() {
        for txt in ["2023-03-20T14:27:05.315384Z", "2022-11-11T13:52:20.079Z", "2018-04-05T17:31:00Z"] {
            let json = serde_json::Value::String(txt.to_owned());
            let ts: Timestamp = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(serde_json::to_value(ts).unwrap(), json);
        }
    }

    #[test]
    fn from_str_rejects_missing_offset() {
        assert!("2023-03-20T14:27:05".parse::<Timestamp>().is_err());
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_roundtrip() {
        let ts: Timestamp = "2023-03-20T14:27:05.315384Z".parse().unwrap();
        let j: jiff::Timestamp = ts.into();
        assert_eq!(Timestamp::from(j), ts);
    }

    #[cfg(feature = "time")]
    #[test]
    fn time_roundtrip() {
        let ts: Timestamp = "2023-03-20T14:27:05.315384Z".parse().unwrap();
        let t: time::OffsetDateTime = ts.into();
        assert_eq!(t.unix_timestamp_nanos(), 1_679_322_425_315_384_000);
        assert_eq!(Timestamp::from(t), ts);
    }

    #[cfg(feature = "time")]
    #[test]
    fn with_timestamp_accepts_time() {
        let t = time::OffsetDateTime::from_unix_timestamp(1_679_322_425).unwrap();
        let cdevent = crate::CDEvent::from(crate::Subject::from(crate::latest::build_queued::Content {}))
            .with_timestamp(t);
        assert_eq!(time::OffsetDateTime::from(*cdevent.timestamp()), t);
    }
}
