use anyhow::{anyhow, Result};
use chrono::{DateTime, Duration, Local, NaiveTime};

/// "HH:MM:SS"、"HH:MM"、"HHMMSS"、"HHMM" の各形式をパース
pub fn parse_time(input: &str) -> Result<NaiveTime> {
    let s = input.trim();

    if let Ok(t) = NaiveTime::parse_from_str(s, "%H:%M:%S") {
        return Ok(t);
    }
    if let Ok(t) = NaiveTime::parse_from_str(s, "%H:%M") {
        return Ok(t);
    }
    if s.len() == 6 && s.chars().all(|c| c.is_ascii_digit()) {
        let fmt = format!("{}:{}:{}", &s[0..2], &s[2..4], &s[4..6]);
        if let Ok(t) = NaiveTime::parse_from_str(&fmt, "%H:%M:%S") {
            return Ok(t);
        }
    }
    if s.len() == 4 && s.chars().all(|c| c.is_ascii_digit()) {
        let fmt = format!("{}:{}", &s[0..2], &s[2..4]);
        if let Ok(t) = NaiveTime::parse_from_str(&fmt, "%H:%M") {
            return Ok(t);
        }
    }

    Err(anyhow!("形式は HH:MM または HH:MM:SS で入力してください"))
}

/// 現在時刻から target_time までの残り時間を返す（過ぎていれば翌日分に換算）
pub fn time_until(target: NaiveTime) -> Duration {
    let now = Local::now().time();
    let diff = target - now;
    if diff < Duration::zero() {
        diff + Duration::hours(24)
    } else {
        diff
    }
}

/// wait_start から fire_at までの進捗率 [0.0, 1.0] を返す
pub fn progress(fire_at: DateTime<Local>, wait_start: DateTime<Local>) -> f64 {
    let total = (fire_at - wait_start).num_milliseconds() as f64;
    if total <= 0.0 {
        return 1.0;
    }
    let elapsed = (Local::now() - wait_start).num_milliseconds() as f64;
    (elapsed / total).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    #[test]
    fn parse_hhmm() {
        let t = parse_time("14:30").unwrap();
        assert_eq!(t.hour(), 14);
        assert_eq!(t.minute(), 30);
        assert_eq!(t.second(), 0);
    }

    #[test]
    fn parse_hhmmss() {
        let t = parse_time("09:05:30").unwrap();
        assert_eq!(t.hour(), 9);
        assert_eq!(t.minute(), 5);
        assert_eq!(t.second(), 30);
    }

    #[test]
    fn parse_digits_only() {
        let t = parse_time("1430").unwrap();
        assert_eq!(t.hour(), 14);
        assert_eq!(t.minute(), 30);

        let t2 = parse_time("143000").unwrap();
        assert_eq!(t2.second(), 0);
    }

    #[test]
    fn parse_invalid() {
        assert!(parse_time("99:99").is_err());
        assert!(parse_time("abc").is_err());
        assert!(parse_time("").is_err());
    }
}
