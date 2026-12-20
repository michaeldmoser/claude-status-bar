pub fn duration(secs: f64) -> String {
    let total_minutes = (secs.max(0.0) / 60.0).floor() as u64;
    let days = total_minutes / 1440;
    let hours = (total_minutes % 1440) / 60;
    let minutes = total_minutes % 60;
    if days > 0 {
        if hours > 0 { format!("{days}d{hours}h") } else { format!("{days}d") }
    } else if hours > 0 {
        format!("{hours}h{minutes:02}m")
    } else {
        format!("{minutes}m")
    }
}

pub fn percent(value: f64) -> String {
    format!("{:.0}%", value)
}

pub fn tokens(count: f64) -> String {
    if count < 1000.0 {
        format!("{:.0}", count)
    } else if count < 1_000_000.0 {
        format!("{:.0}k", count / 1000.0)
    } else {
        format!("{:.1}M", count / 1_000_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(duration(30.0), "0m");
        assert_eq!(duration(42.0 * 60.0), "42m");
        assert_eq!(duration(2.0 * 3600.0 + 10.0 * 60.0), "2h10m");
        assert_eq!(duration(3600.0 + 5.0 * 60.0), "1h05m");
        assert_eq!(duration(4.0 * 86400.0), "4d");
        assert_eq!(duration(3.0 * 86400.0 + 4.0 * 3600.0 + 59.0), "3d4h");
        assert_eq!(duration(-10.0), "0m");
    }

    #[test]
    fn percents_round() {
        assert_eq!(percent(31.4), "31%");
        assert_eq!(percent(77.5), "78%");
    }

    #[test]
    fn token_counts() {
        assert_eq!(tokens(850.0), "850");
        assert_eq!(tokens(84_321.0), "84k");
        assert_eq!(tokens(1_234_567.0), "1.2M");
    }
}
