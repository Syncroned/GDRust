/// Geometry Dash easing identifiers, matching `GameToolbox::getEasedValue` as
/// reconstructed in GDPlayer. `rate` drives both power exponents and elastic periods.
pub fn ease(mut t: f64, kind: i32, rate: f64) -> f64 {
    t = t.clamp(0.0, 1.0);
    let rate = if rate > 0.0 { rate } else { 2.0 };
    match kind {
        1 => {
            let u = 2.0 * t;
            if u >= 1.0 {
                1.0 - (2.0 - u).powf(rate) * 0.5
            } else {
                u.powf(rate) * 0.5
            }
        }
        2 => t.powf(rate),
        3 => t.powf(1.0 / rate),
        4..=6 => {
            let period = rate;
            match kind {
                4 => {
                    if t <= 0.0 || t >= 1.0 {
                        t
                    } else {
                        let u = 2.0 * t - 1.0;
                        let wave = ((u - period * 0.25) * 2.0 * std::f64::consts::PI / period).sin();
                        if u < 0.0 {
                            -0.5 * 2f64.powf(10.0 * u) * wave
                        } else {
                            2f64.powf(-10.0 * u) * wave * 0.5 + 1.0
                        }
                    }
                }
                5 => {
                    if t <= 0.0 || t >= 1.0 {
                        t
                    } else {
                        let u = t - 1.0;
                        -(2f64.powf(10.0 * u)
                            * ((u - period * 0.25) * 2.0 * std::f64::consts::PI / period).sin())
                    }
                }
                _ => {
                    if t <= 0.0 || t >= 1.0 {
                        t
                    } else {
                        2f64.powf(-10.0 * t)
                            * ((t - period * 0.25) * 2.0 * std::f64::consts::PI / period).sin()
                            + 1.0
                    }
                }
            }
        }
        7..=9 => {
            fn bounce_out(mut t: f64) -> f64 {
                if t < 1.0 / 2.75 {
                    7.5625 * t * t
                } else if t < 2.0 / 2.75 {
                    t -= 1.5 / 2.75;
                    7.5625 * t * t + 0.75
                } else if t < 2.5 / 2.75 {
                    t -= 2.25 / 2.75;
                    7.5625 * t * t + 0.9375
                } else {
                    t -= 2.625 / 2.75;
                    7.5625 * t * t + 0.984375
                }
            }
            match kind {
                7 => {
                    if t < 0.5 {
                        (1.0 - bounce_out(1.0 - 2.0 * t)) * 0.5
                    } else {
                        bounce_out(2.0 * t - 1.0) * 0.5 + 0.5
                    }
                }
                8 => 1.0 - bounce_out(1.0 - t),
                _ => bounce_out(t),
            }
        }
        10..=12 => match kind {
            10 => {
                let u = 2.0 * t - 1.0;
                if 2.0 * t < 1.0 {
                    2f64.powf(10.0 * u) * 0.5
                } else {
                    (2.0 - 2f64.powf(-10.0 * u)) * 0.5
                }
            }
            11 => {
                if t <= 0.0 {
                    0.0
                } else {
                    2f64.powf(10.0 * (t - 1.0)) - 0.001
                }
            }
            _ => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - 2f64.powf(-10.0 * t)
                }
            }
        },
        13 => -0.5 * ((std::f64::consts::PI * t).cos() - 1.0),
        14 => 1.0 - (t * std::f64::consts::FRAC_PI_2).cos(),
        15 => (t * std::f64::consts::FRAC_PI_2).sin(),
        16..=18 => {
            let s = 1.70158f64;
            let ease_in = |t: f64| t * t * ((s + 1.0) * t - s);
            let ease_out = |t: f64| {
                let t = t - 1.0;
                t * t * ((s + 1.0) * t + s) + 1.0
            };
            match kind {
                16 => {
                    let s = s * 1.525;
                    if t < 0.5 {
                        let t = 2.0 * t;
                        0.5 * t * t * ((s + 1.0) * t - s)
                    } else {
                        let t = 2.0 * t - 2.0;
                        0.5 * (t * t * ((s + 1.0) * t + s) + 2.0)
                    }
                }
                17 => ease_in(t),
                _ => ease_out(t),
            }
        }
        _ => t,
    }
}

#[cfg(test)]
mod tests {
    use super::ease;

    #[test]
    fn easing_endpoints_and_power_curves() {
        for kind in 0..=18 {
            assert!((ease(0.0, kind, 2.0)).abs() < 0.01, "kind {kind}");
            assert!((ease(1.0, kind, 2.0) - 1.0).abs() < 0.01, "kind {kind}");
        }
        assert_eq!(ease(0.5, 0, 2.0), 0.5);
        assert_eq!(ease(0.5, 2, 2.0), 0.25);
        assert!((ease(0.25, 3, 2.0) - 0.5).abs() < 1e-12);
    }
}
