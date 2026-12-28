//! Geometry Dash color-channel transforms and HSV adjustment encoding.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HsvAdjust {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub s_abs: bool,
    pub v_abs: bool,
}

impl HsvAdjust {
    /// Parse Geometry Dash's `h a s a v a sAbs a vAbs` encoding.
    pub fn parse(encoded: &str) -> Option<Self> {
        let parts: Vec<f64> = encoded
            .split('a')
            .filter_map(|part| part.parse().ok())
            .collect();
        (parts.len() >= 3).then(|| Self {
            h: parts[0],
            s: parts[1],
            v: parts[2],
            s_abs: parts.get(3).copied().unwrap_or(0.0) != 0.0,
            v_abs: parts.get(4).copied().unwrap_or(0.0) != 0.0,
        })
    }
}

/// `GameToolbox::transformColor`: hue additive, saturation/value multiplicative
/// unless their absolute flags are set, then conversion back to normalized RGB.
pub fn transform_color(rgb: [f64; 3], adjust: HsvAdjust) -> [f64; 3] {
    let (mut h, mut s, mut v) = rgb_to_hsv(rgb);
    h = (h + adjust.h).rem_euclid(360.0);
    s = if adjust.s_abs { s + adjust.s } else { s * adjust.s };
    v = if adjust.v_abs { v + adjust.v } else { v * adjust.v };
    hsv_to_rgb(h, s.clamp(0.0001, 1.0), v.clamp(0.0001, 1.0))
}

fn rgb_to_hsv(rgb: [f64; 3]) -> (f64, f64, f64) {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let delta = max - min;
    let h = if delta <= f64::EPSILON {
        0.0
    } else if max == rgb[0] {
        60.0 * ((rgb[1] - rgb[2]) / delta).rem_euclid(6.0)
    } else if max == rgb[1] {
        60.0 * ((rgb[2] - rgb[0]) / delta + 2.0)
    } else {
        60.0 * ((rgb[0] - rgb[1]) / delta + 4.0)
    };
    let s = if max <= f64::EPSILON { 0.0 } else { delta / max };
    (h, s, max)
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> [f64; 3] {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + m, g + m, b + m]
}

#[cfg(test)]
mod tests {
    use super::{transform_color, HsvAdjust};

    #[test]
    fn parses_and_applies_multiplicative_hsv_adjustments() {
        let adjust = HsvAdjust::parse("0a0.65a0.15a0a1").unwrap();
        let rgb = transform_color([1.0, 0.0, 0.0], adjust);
        assert!((rgb[0] - 1.0).abs() < 0.000001);
        assert!((rgb[1] - 0.35).abs() < 0.000001);
    }
}
