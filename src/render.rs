use std::path::Path;

use crate::color::dim;
use crate::input::{Input, Window};
use crate::location::{describe, Repo};
use crate::rate::{self, WindowSpec, FIVE_HOUR, SEVEN_DAY};

pub fn render(input: &Input, now: f64, home: Option<&Path>, repo: Option<&Repo>) -> String {
    let mut segments = Vec::new();
    if let Some(name) = input.model.as_ref().and_then(|m| m.display_name.as_deref()) {
        segments.push(name.to_string());
    }
    segments.push(crate::context::segment(input.context_window.as_ref()));
    if let Some(limits) = &input.rate_limits {
        segments.extend(window_segment(limits.five_hour.as_ref(), now, FIVE_HOUR));
        segments.extend(window_segment(limits.seven_day.as_ref(), now, SEVEN_DAY));
    }
    let mut out = segments.join(&dim(" │ "));
    if let Some(cwd) = input.current_dir() {
        out.push('\n');
        out.push_str(&dim(&describe(Path::new(cwd), home, repo)));
    }
    out
}

fn window_segment(window: Option<&Window>, now: f64, spec: WindowSpec) -> Option<String> {
    let window = window?;
    Some(rate::segment(window.used_percentage?, window.resets_at?, now, spec))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::strip_ansi;
    use std::path::PathBuf;

    const NOW: f64 = 2_000_000_000.0;

    fn parse(json: &str) -> Input {
        serde_json::from_str(json).unwrap()
    }

    fn plain(input: &Input, repo: Option<&Repo>) -> String {
        strip_ansi(&render(input, NOW, Some(Path::new("/home/m")), repo))
    }

    #[test]
    fn subscriber_session() {
        let json = format!(
            r#"{{
                "cwd": "/home/m/src/site",
                "model": {{"id": "claude-opus-5-5", "display_name": "Opus 5.5"}},
                "workspace": {{"current_dir": "/home/m/src/site/lib", "project_dir": "/home/m/src/site"}},
                "context_window": {{"total_input_tokens": 84000, "total_output_tokens": 900,
                    "context_window_size": 200000, "used_percentage": 42, "remaining_percentage": 58,
                    "current_usage": {{"input_tokens": 10}}}},
                "rate_limits": {{
                    "five_hour": {{"used_percentage": 31, "resets_at": {}}},
                    "seven_day": {{"used_percentage": 18.2, "resets_at": {}}}
                }}
            }}"#,
            NOW + 3.0 * 3600.0,
            NOW + 4.0 * 86400.0
        );
        let repo = Repo { root: PathBuf::from("/home/m/src/site"), branch: Some("main".into()) };
        assert_eq!(
            plain(&parse(&json), Some(&repo)),
            "Opus 5.5 │ ctx 42% 84k │ 5h 31%→78% 3h00m │ 7d 18%→42% 4d\nsite/lib  ⎇ main"
        );
    }

    #[test]
    fn api_key_session_has_no_rate_limits() {
        let json = r#"{"cwd": "/home/m/notes", "model": {"display_name": "Sonnet 5.5"},
            "context_window": {"total_input_tokens": 1500, "context_window_size": 200000, "used_percentage": 1}}"#;
        assert_eq!(plain(&parse(json), None), "Sonnet 5.5 │ ctx 1% 2k\n~/notes");
    }

    #[test]
    fn before_first_response() {
        let json = r#"{"cwd": "/home/m", "model": {"display_name": "Opus 5.5"},
            "context_window": {"total_input_tokens": 0, "context_window_size": 200000,
                "used_percentage": null, "current_usage": null}}"#;
        assert_eq!(plain(&parse(json), None), "Opus 5.5 │ ctx —\n~");
    }

    #[test]
    fn missing_and_null_fields_are_tolerated() {
        let json = r#"{"rate_limits": {"five_hour": null, "seven_day": {"used_percentage": 5}}}"#;
        assert_eq!(plain(&parse(json), None), "ctx —");
    }

    #[test]
    fn unknown_fields_are_ignored() {
        let json = r#"{"exceeds_200k_tokens": false, "cost": {"total_cost_usd": 1.2}, "vim": {"mode": "INSERT"}}"#;
        assert_eq!(plain(&parse(json), None), "ctx —");
    }
}
