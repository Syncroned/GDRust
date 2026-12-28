use gd_sim::trace::StateSample;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TestkitError {
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Divergence {
    pub tick: u64,
    pub field: String,
    pub reference: f64,
    pub actual: f64,
    pub absolute_difference: f64,
    pub relative_difference: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonReport {
    pub compared_samples: usize,
    pub first_divergence: Option<Divergence>,
    pub maximum_absolute_difference: f64,
    pub accumulated_absolute_difference: f64,
}

pub fn compare_traces(
    reference: &[StateSample],
    actual: &[StateSample],
    tolerance: f64,
) -> ComparisonReport {
    let count = reference.len().min(actual.len());
    let mut first = None;
    let mut maximum = 0.0f64;
    let mut accumulated = 0.0f64;

    for index in 0..count {
        let a = &reference[index];
        let b = &actual[index];
        for (field, reference_value, actual_value) in numeric_fields(a, b) {
            let absolute = (reference_value - actual_value).abs();
            let relative = if reference_value == 0.0 {
                absolute
            } else {
                absolute / reference_value.abs()
            };
            maximum = maximum.max(absolute);
            accumulated += absolute;
            if first.is_none() && absolute > tolerance {
                first = Some(Divergence {
                    tick: a.tick,
                    field: field.to_owned(),
                    reference: reference_value,
                    actual: actual_value,
                    absolute_difference: absolute,
                    relative_difference: relative,
                });
            }
        }

        if first.is_none()
            && (a.mode != b.mode
                || a.on_ground != b.on_ground
                || a.dead != b.dead
                || a.gravity_sign != b.gravity_sign)
        {
            first = Some(Divergence {
                tick: a.tick,
                field: "discrete_state".to_owned(),
                reference: 0.0,
                actual: 1.0,
                absolute_difference: 1.0,
                relative_difference: 1.0,
            });
        }
    }

    ComparisonReport {
        compared_samples: count,
        first_divergence: first,
        maximum_absolute_difference: maximum,
        accumulated_absolute_difference: accumulated,
    }
}

fn numeric_fields(a: &StateSample, b: &StateSample) -> [(&'static str, f64, f64); 10] {
    [
        ("x", a.x, b.x),
        ("y", a.y, b.y),
        ("velocity_x", a.velocity_x, b.velocity_x),
        ("velocity_y", a.velocity_y, b.velocity_y),
        ("rotation", a.rotation as f64, b.rotation as f64),
        ("camera_x", a.camera_x as f64, b.camera_x as f64),
        ("camera_y", a.camera_y as f64, b.camera_y as f64),
        ("camera_zoom", a.camera_zoom as f64, b.camera_zoom as f64),
        ("gravity_sign", a.gravity_sign as f64, b.gravity_sign as f64),
        (
            "dead",
            if a.dead { 1.0 } else { 0.0 },
            if b.dead { 1.0 } else { 0.0 },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use gd_sim::GameMode;

    fn sample(x: f64) -> StateSample {
        StateSample {
            tick: 1,
            x,
            y: 0.0,
            velocity_x: 0.0,
            velocity_y: 0.0,
            rotation: 0.0,
            gravity_sign: 1,
            mode: GameMode::Cube,
            on_ground: false,
            dead: false,
            camera_x: 0.0,
            camera_y: 0.0,
            camera_zoom: 1.0,
        }
    }

    #[test]
    fn reports_first_divergence() {
        let report = compare_traces(&[sample(1.0)], &[sample(1.1)], 0.01);
        assert_eq!(report.first_divergence.unwrap().field, "x".to_owned());
    }
}
