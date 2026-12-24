use crate::color::{dim, gradient, paint};
use crate::config::CONTEXT_STOPS;
use crate::format::{percent, tokens};
use crate::input::ContextWindow;

pub fn segment(window: Option<&ContextWindow>) -> String {
    let tokens_used = window.and_then(|w| w.total_input_tokens).unwrap_or(0.0);
    let size = window.and_then(|w| w.context_window_size).unwrap_or(0.0);
    let used = window
        .and_then(|w| w.used_percentage)
        .or_else(|| (size > 0.0 && tokens_used > 0.0).then(|| tokens_used * 100.0 / size));
    match used {
        Some(pct) => format!(
            "ctx {}",
            paint(&format!("{} {}", percent(pct), tokens(tokens_used)), gradient(pct, &CONTEXT_STOPS))
        ),
        None => dim("ctx —"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::strip_ansi;
    use crate::config::{GREEN, RED};

    fn window(tokens: Option<f64>, size: Option<f64>, pct: Option<f64>) -> ContextWindow {
        ContextWindow { total_input_tokens: tokens, context_window_size: size, used_percentage: pct }
    }

    #[test]
    fn shows_percent_and_tokens() {
        let w = window(Some(84_000.0), Some(200_000.0), Some(42.0));
        assert_eq!(strip_ansi(&segment(Some(&w))), "ctx 42% 84k");
    }

    #[test]
    fn prefers_reported_percentage_over_full_window_ratio() {
        let w = window(Some(84_000.0), Some(200_000.0), Some(55.0));
        assert_eq!(strip_ansi(&segment(Some(&w))), "ctx 55% 84k");
    }

    #[test]
    fn falls_back_to_full_window_ratio() {
        let w = window(Some(50_000.0), Some(200_000.0), None);
        assert_eq!(strip_ansi(&segment(Some(&w))), "ctx 25% 50k");
    }

    #[test]
    fn placeholder_before_first_response() {
        assert_eq!(strip_ansi(&segment(Some(&window(Some(0.0), Some(200_000.0), None)))), "ctx —");
        assert_eq!(strip_ansi(&segment(None)), "ctx —");
    }

    #[test]
    fn colors_follow_context_stops() {
        assert_eq!(segment(Some(&window(Some(1.0), None, Some(25.0)))), format!("ctx {}", paint("25% 1", GREEN)));
        assert_eq!(segment(Some(&window(Some(1.0), None, Some(50.0)))), format!("ctx {}", paint("50% 1", RED)));
    }
}
