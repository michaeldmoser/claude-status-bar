#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

pub fn gradient(value: f64, stops: &[(f64, Rgb)]) -> Rgb {
    let (first_pos, first) = stops[0];
    if value <= first_pos {
        return first;
    }
    for pair in stops.windows(2) {
        let (a_pos, a) = pair[0];
        let (b_pos, b) = pair[1];
        if value <= b_pos {
            let t = if b_pos > a_pos { (value - a_pos) / (b_pos - a_pos) } else { 1.0 };
            return lerp(a, b, t);
        }
    }
    stops[stops.len() - 1].1
}

pub fn shift_stops(stops: &[(f64, Rgb)], by: f64) -> Vec<(f64, Rgb)> {
    stops.iter().map(|&(pos, c)| (pos + by, c)).collect()
}

fn lerp(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    Rgb(mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

pub fn paint(text: &str, color: Rgb) -> String {
    format!("\x1b[38;2;{};{};{}m{}\x1b[0m", color.0, color.1, color.2, text)
}

pub fn paint_opt(text: &str, color: Option<Rgb>) -> String {
    match color {
        Some(c) => paint(text, c),
        None => text.to_string(),
    }
}

pub fn dim(text: &str) -> String {
    format!("\x1b[2m{}\x1b[0m", text)
}

pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Rgb = Rgb(0, 0, 0);
    const B: Rgb = Rgb(100, 200, 50);
    const C: Rgb = Rgb(200, 0, 250);

    #[test]
    fn below_first_stop_is_first_color() {
        assert_eq!(gradient(-5.0, &[(10.0, A), (20.0, B)]), A);
    }

    #[test]
    fn above_last_stop_is_last_color() {
        assert_eq!(gradient(500.0, &[(10.0, A), (20.0, B)]), B);
    }

    #[test]
    fn interpolates_between_stops() {
        assert_eq!(gradient(15.0, &[(10.0, A), (20.0, B)]), Rgb(50, 100, 25));
    }

    #[test]
    fn holds_flat_between_equal_colored_stops() {
        let stops = [(10.0, A), (20.0, B), (30.0, B), (40.0, C)];
        assert_eq!(gradient(25.0, &stops), B);
        assert_eq!(gradient(35.0, &stops), Rgb(150, 100, 150));
    }

    #[test]
    fn shifting_moves_every_stop() {
        let shifted = shift_stops(&[(10.0, A), (20.0, B)], 2.5);
        assert_eq!(shifted, vec![(12.5, A), (22.5, B)]);
    }

    #[test]
    fn strip_ansi_removes_escapes() {
        assert_eq!(strip_ansi(&format!("a{}c", paint("b", A))), "abc");
        assert_eq!(strip_ansi(&dim("x")), "x");
    }

    #[test]
    fn paint_wraps_in_truecolor_escape() {
        assert_eq!(paint("x", Rgb(1, 2, 3)), "\x1b[38;2;1;2;3mx\x1b[0m");
    }
}
