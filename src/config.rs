use crate::color::Rgb;

pub const GREEN: Rgb = Rgb(152, 195, 121);
pub const YELLOW: Rgb = Rgb(229, 192, 123);
pub const RED: Rgb = Rgb(224, 108, 117);

pub const FIVE_HOUR_SECS: f64 = 5.0 * 3600.0;
pub const SEVEN_DAY_SECS: f64 = 7.0 * 86400.0;
pub const FIVE_HOUR_WARMUP: f64 = 0.20;
pub const SEVEN_DAY_WARMUP: f64 = 0.15;

pub const RATE_STOPS: [(f64, Rgb); 4] = [(60.0, GREEN), (75.0, YELLOW), (85.0, YELLOW), (95.0, RED)];
pub const RATE_STOP_SHIFT: f64 = 5.0;

pub const WARMUP_YELLOW_AT: f64 = 50.0;
pub const WARMUP_RED_AT: f64 = 80.0;

pub const CONTEXT_STOPS: [(f64, Rgb); 3] = [(25.0, GREEN), (35.0, YELLOW), (50.0, RED)];
