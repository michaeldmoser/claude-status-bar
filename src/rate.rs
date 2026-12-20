use crate::color::{dim, gradient, paint_opt, shift_stops, Rgb};
use crate::config::*;
use crate::format::{duration, percent};

#[derive(Debug, Clone, Copy)]
pub struct WindowSpec {
    pub label: &'static str,
    pub length_secs: f64,
    pub warmup_fraction: f64,
}

pub const FIVE_HOUR: WindowSpec = WindowSpec {
    label: "5h",
    length_secs: FIVE_HOUR_SECS,
    warmup_fraction: FIVE_HOUR_WARMUP,
};

pub const SEVEN_DAY: WindowSpec = WindowSpec {
    label: "7d",
    length_secs: SEVEN_DAY_SECS,
    warmup_fraction: SEVEN_DAY_WARMUP,
};

#[derive(Debug, PartialEq)]
pub enum Phase {
    Reset,
    Exhausted { remaining_secs: f64 },
    WarmUp { used: f64, remaining_secs: f64 },
    Projected {
        used: f64,
        projected: f64,
        elapsed_fraction: f64,
        remaining_secs: f64,
        run_out_secs: Option<f64>,
    },
}

pub fn assess(used: f64, resets_at: f64, now: f64, spec: WindowSpec) -> Phase {
    let remaining_secs = resets_at - now;
    if remaining_secs <= 0.0 {
        return Phase::Reset;
    }
    if used >= 100.0 {
        return Phase::Exhausted { remaining_secs };
    }
    let elapsed_secs = (spec.length_secs - remaining_secs).clamp(0.0, spec.length_secs);
    let elapsed_fraction = elapsed_secs / spec.length_secs;
    if elapsed_fraction < spec.warmup_fraction {
        return Phase::WarmUp { used, remaining_secs };
    }
    let projected = used / elapsed_fraction;
    let run_out_secs = (projected > 100.0).then(|| (100.0 - used) / (used / elapsed_secs));
    Phase::Projected { used, projected, elapsed_fraction, remaining_secs, run_out_secs }
}

pub fn phase_color(phase: &Phase) -> Option<Rgb> {
    match *phase {
        Phase::Reset => None,
        Phase::Exhausted { .. } => Some(RED),
        Phase::WarmUp { used, .. } if used >= WARMUP_RED_AT => Some(RED),
        Phase::WarmUp { used, .. } if used >= WARMUP_YELLOW_AT => Some(YELLOW),
        Phase::WarmUp { .. } => None,
        Phase::Projected { projected, elapsed_fraction, .. } => {
            let stops = shift_stops(&RATE_STOPS, RATE_STOP_SHIFT * elapsed_fraction);
            Some(gradient(projected, &stops))
        }
    }
}

pub fn segment(used: f64, resets_at: f64, now: f64, spec: WindowSpec) -> String {
    let phase = assess(used, resets_at, now, spec);
    let color = phase_color(&phase);
    let label = spec.label;
    match phase {
        Phase::Reset => dim(&format!("{label} reset")),
        Phase::Exhausted { remaining_secs } => format!(
            "{label} {} {}",
            paint_opt("100% ⚠", color),
            duration(remaining_secs)
        ),
        Phase::WarmUp { used, remaining_secs } => format!(
            "{label} {} {}",
            paint_opt(&percent(used), color),
            duration(remaining_secs)
        ),
        Phase::Projected { used, projected, remaining_secs, run_out_secs, .. } => {
            let mut value = format!("{}→{}", percent(used), percent(projected));
            if let Some(secs) = run_out_secs {
                value.push_str(&format!(" ⚠ out ~{}", duration(secs)));
            }
            format!("{label} {} {}", paint_opt(&value, color), duration(remaining_secs))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_000_000.0;

    fn at_fraction(fraction: f64, spec: WindowSpec) -> f64 {
        NOW + spec.length_secs * (1.0 - fraction)
    }

    #[test]
    fn past_reset_time_is_reset() {
        assert_eq!(assess(40.0, NOW - 1.0, NOW, FIVE_HOUR), Phase::Reset);
    }

    #[test]
    fn full_usage_is_exhausted() {
        let resets = at_fraction(0.5, FIVE_HOUR);
        assert_eq!(assess(100.0, resets, NOW, FIVE_HOUR), Phase::Exhausted { remaining_secs: 9000.0 });
    }

    #[test]
    fn early_window_is_warmup() {
        let resets = at_fraction(0.19, FIVE_HOUR);
        assert!(matches!(assess(4.0, resets, NOW, FIVE_HOUR), Phase::WarmUp { used: 4.0, .. }));
    }

    #[test]
    fn seven_day_warmup_is_shorter_fraction() {
        let resets = at_fraction(0.16, SEVEN_DAY);
        assert!(matches!(assess(4.0, resets, NOW, SEVEN_DAY), Phase::Projected { .. }));
    }

    #[test]
    fn projects_average_pace_to_reset() {
        let resets = at_fraction(0.4, FIVE_HOUR);
        match assess(31.0, resets, NOW, FIVE_HOUR) {
            Phase::Projected { projected, run_out_secs, .. } => {
                assert!((projected - 77.5).abs() < 1e-9);
                assert_eq!(run_out_secs, None);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn over_pace_reports_run_out_time() {
        let resets = at_fraction(0.5, FIVE_HOUR);
        match assess(60.0, resets, NOW, FIVE_HOUR) {
            Phase::Projected { projected, run_out_secs: Some(secs), .. } => {
                assert!((projected - 120.0).abs() < 1e-9);
                assert!((secs - 6000.0).abs() < 1e-6);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn warmup_is_neutral_unless_heavy() {
        let resets = at_fraction(0.1, FIVE_HOUR);
        assert_eq!(phase_color(&assess(20.0, resets, NOW, FIVE_HOUR)), None);
        assert_eq!(phase_color(&assess(55.0, resets, NOW, FIVE_HOUR)), Some(YELLOW));
        assert_eq!(phase_color(&assess(85.0, resets, NOW, FIVE_HOUR)), Some(RED));
    }

    #[test]
    fn low_projection_is_green() {
        let resets = at_fraction(0.5, FIVE_HOUR);
        assert_eq!(phase_color(&assess(25.0, resets, NOW, FIVE_HOUR)), Some(GREEN));
    }

    #[test]
    fn ninety_five_projected_is_red_early_but_eases_late() {
        let early = assess(95.0 * 0.25, at_fraction(0.25, FIVE_HOUR), NOW, FIVE_HOUR);
        let late = assess(95.0 * 0.95, at_fraction(0.95, FIVE_HOUR), NOW, FIVE_HOUR);
        let early_color = phase_color(&early).unwrap();
        let late_color = phase_color(&late).unwrap();
        assert_eq!(early_color, gradient(95.0, &shift_stops(&RATE_STOPS, 1.25)));
        assert_ne!(early_color, RED);
        assert!(late_color.1 > early_color.1, "late should be less red: {early_color:?} vs {late_color:?}");
    }

    #[test]
    fn far_over_projection_is_red() {
        let resets = at_fraction(0.5, FIVE_HOUR);
        assert_eq!(phase_color(&assess(70.0, resets, NOW, FIVE_HOUR)), Some(RED));
    }

    #[test]
    fn segment_text_shapes() {
        let strip = |s: String| crate::color::strip_ansi(&s);
        assert_eq!(strip(segment(31.0, at_fraction(0.4, FIVE_HOUR), NOW, FIVE_HOUR)), "5h 31%→78% 3h00m");
        assert_eq!(strip(segment(60.0, at_fraction(0.5, FIVE_HOUR), NOW, FIVE_HOUR)), "5h 60%→120% ⚠ out ~1h40m 2h30m");
        assert_eq!(strip(segment(4.0, at_fraction(0.1, FIVE_HOUR), NOW, FIVE_HOUR)), "5h 4% 4h30m");
        assert_eq!(strip(segment(100.0, at_fraction(0.5, FIVE_HOUR), NOW, FIVE_HOUR)), "5h 100% ⚠ 2h30m");
        assert_eq!(strip(segment(50.0, NOW - 5.0, NOW, FIVE_HOUR)), "5h reset");
    }
}
