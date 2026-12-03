//! RGB colors.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const BLACK: Color = Color::new(0, 0, 0);
    pub const WHITE: Color = Color::new(255, 255, 255);
    pub const RED: Color = Color::new(255, 0, 0);
    pub const GREEN: Color = Color::new(0, 255, 0);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parses `#rrggbb` or `rrggbb`; anything else becomes black.
    pub fn from_hex(s: &str) -> Self {
        let s = s.trim().trim_start_matches('#');
        let channel = |i: usize| s.get(i..i + 2).and_then(|v| u8::from_str_radix(v, 16).ok());
        match (channel(0), channel(2), channel(4)) {
            (Some(r), Some(g), Some(b)) => Self::new(r, g, b),
            _ => Self::BLACK,
        }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Hue in degrees, saturation and value in `[0, 1]`.
    pub fn from_hsv(h: f64, s: f64, v: f64) -> Self {
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (r, g, b) = match h {
            h if (0.0..60.0).contains(&h) => (c, x, 0.0),
            h if (60.0..120.0).contains(&h) => (x, c, 0.0),
            h if (120.0..180.0).contains(&h) => (0.0, c, x),
            h if (180.0..240.0).contains(&h) => (0.0, x, c),
            h if (240.0..300.0).contains(&h) => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let conv = |v: f64| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
        Self::new(conv(r), conv(g), conv(b))
    }

    pub fn scale(&self, factor: f64) -> Self {
        let conv = |v: u8| (v as f64 * factor).round().clamp(0.0, 255.0) as u8;
        Self::new(conv(self.r), conv(self.g), conv(self.b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_and_hex() {
        assert_eq!(Color::from_hsv(0.0, 1.0, 1.0), Color::RED);
        assert_eq!(Color::from_hsv(120.0, 1.0, 1.0), Color::GREEN);
        assert_eq!(Color::from_hex("#0a0B0c"), Color::new(10, 11, 12));
        assert_eq!(Color::from_hex("0a0b0c").to_hex(), "#0a0b0c");
        assert_eq!(Color::from_hex("nope"), Color::BLACK);
        assert_eq!(Color::from_hex("ññññ"), Color::BLACK);
    }
}
