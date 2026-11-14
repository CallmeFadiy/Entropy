use chrono::{DateTime, SecondsFormat, Utc};

pub fn to_db(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn from_db(value: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
    DateTime::parse_from_rfc3339(value).map(|d| d.with_timezone(&Utc))
}

pub fn now() -> DateTime<Utc> {
    Utc::now()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    #[test]
    fn round_trips_utc_with_z() {
        let value = Utc::now().with_nanosecond(0).unwrap();
        let stored = to_db(value);
        assert!(stored.ends_with('Z'));
        assert_eq!(from_db(&stored).unwrap(), value);
    }
}
