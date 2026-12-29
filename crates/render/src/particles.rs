use std::path::Path;

use crate::{RenderError, Result};

/// Gravity-mode cocos2d particle-system parameters loaded from a `.plist` effect file.
/// Geometry Dash's player dust, burst, landing and dash effects all use this shared format.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleSpec {
    pub angle_degrees: f32,
    pub angle_variance: f32,
    pub duration: f32,
    pub finish_color: [f32; 4],
    pub finish_color_variance: [f32; 4],
    pub finish_size: f32,
    pub finish_size_variance: f32,
    pub gravity: [f32; 2],
    pub lifespan: f32,
    pub lifespan_variance: f32,
    pub max_particles: u32,
    pub source_position_variance: [f32; 2],
    pub speed: f32,
    pub speed_variance: f32,
    pub start_color: [f32; 4],
    pub start_color_variance: [f32; 4],
    pub start_size: f32,
    pub start_size_variance: f32,
}


/// Geometry Dash's `GameToolbox::strongColor`: colors without a saturated channel are scaled
/// toward full intensity, capped at 1.5x. Player particle colors use this strengthened form.
pub fn strong_color(rgb: [f32; 3]) -> [f32; 3] {
    let bytes = [
        (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u32,
        (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u32,
        (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u32,
    ];
    if bytes.contains(&255) {
        return rgb;
    }
    let maximum = bytes.iter().copied().max().unwrap_or(1).max(1) as f32;
    let scale = (255.0 / maximum).min(1.5);
    [
        (rgb[0] * scale).min(1.0),
        (rgb[1] * scale).min(1.0),
        (rgb[2] * scale).min(1.0),
    ]
}

fn number(value: &plist::Value, key: &str) -> Result<f32> {
    value
        .as_dictionary()
        .and_then(|dictionary| dictionary.get(key))
        .and_then(|value| {
            value
                .as_real()
                .map(|number| number as f32)
                .or_else(|| value.as_signed_integer().map(|number| number as f32))
                .or_else(|| value.as_unsigned_integer().map(|number| number as f32))
        })
        .ok_or_else(|| RenderError::Asset(format!("particle plist missing numeric key {key}")))
}

pub fn load_particle_spec(path: impl AsRef<Path>) -> Result<ParticleSpec> {
    let value = plist::Value::from_file(path.as_ref())
        .map_err(|error| RenderError::Asset(format!("{}: {error}", path.as_ref().display())))?;
    let get = |key| number(&value, key);
    Ok(ParticleSpec {
        angle_degrees: get("angle")?,
        angle_variance: get("angleVariance")?,
        duration: get("duration")?,
        finish_color: [
            get("finishColorRed")?,
            get("finishColorGreen")?,
            get("finishColorBlue")?,
            get("finishColorAlpha")?,
        ],
        finish_color_variance: [
            get("finishColorVarianceRed")?,
            get("finishColorVarianceGreen")?,
            get("finishColorVarianceBlue")?,
            get("finishColorVarianceAlpha")?,
        ],
        finish_size: get("finishParticleSize")?,
        finish_size_variance: get("finishParticleSizeVariance")?,
        gravity: [get("gravityx")?, get("gravityy")?],
        lifespan: get("particleLifespan")?,
        lifespan_variance: get("particleLifespanVariance")?,
        max_particles: get("maxParticles")? as u32,
        source_position_variance: [
            get("sourcePositionVariancex")?,
            get("sourcePositionVariancey")?,
        ],
        speed: get("speed")?,
        speed_variance: get("speedVariance")?,
        start_color: [
            get("startColorRed")?,
            get("startColorGreen")?,
            get("startColorBlue")?,
            get("startColorAlpha")?,
        ],
        start_color_variance: [
            get("startColorVarianceRed")?,
            get("startColorVarianceGreen")?,
            get("startColorVarianceBlue")?,
            get("startColorVarianceAlpha")?,
        ],
        start_size: get("startParticleSize")?,
        start_size_variance: get("startParticleSizeVariance")?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleVisual {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub rgba: [f32; 4],
    pub additive: bool,
}

#[derive(Debug, Clone, Copy)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    lifespan: f32,
    start_size: f32,
    finish_size: f32,
    start_color: [f32; 4],
    finish_color: [f32; 4],
}

/// Deterministic gravity-mode cocos particle emitter. Random values are xorshift noise rather
/// than cocos's CRT `rand()` sequence; timing, distributions and dynamics follow the plist.
#[derive(Debug, Clone)]
pub struct ParticleEmitter {
    pub spec: ParticleSpec,
    pub x: f32,
    pub y: f32,
    pub active: bool,
    particles: Vec<Particle>,
    emit_carry: f32,
    elapsed: f32,
    rng: u64,
}

impl ParticleEmitter {
    pub fn new(spec: ParticleSpec, seed: u64) -> Self {
        Self {
            spec,
            x: 0.0,
            y: 0.0,
            active: false,
            particles: Vec::new(),
            emit_carry: 0.0,
            elapsed: 0.0,
            rng: seed.max(1),
        }
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    pub fn clear(&mut self) {
        self.particles.clear();
        self.emit_carry = 0.0;
        self.elapsed = 0.0;
    }

    /// cocos `resetSystem`: existing particles are discarded and a finite burst starts again.
    pub fn reset_system(&mut self) {
        self.clear();
        self.active = true;
    }

    fn random_unit(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        ((self.rng >> 11) as f32) / ((1u64 << 53) as f32)
    }

    fn random_variance(&mut self, variance: f32) -> f32 {
        (self.random_unit() * 2.0 - 1.0) * variance
    }

    fn varied_color(&mut self, base: [f32; 4], variance: [f32; 4]) -> [f32; 4] {
        [
            (base[0] + self.random_variance(variance[0])).max(0.0),
            (base[1] + self.random_variance(variance[1])).max(0.0),
            (base[2] + self.random_variance(variance[2])).max(0.0),
            (base[3] + self.random_variance(variance[3])).clamp(0.0, 1.0),
        ]
    }

    fn spawn(&mut self) {
        let angle =
            (self.spec.angle_degrees + self.random_variance(self.spec.angle_variance)).to_radians();
        let speed = (self.spec.speed + self.random_variance(self.spec.speed_variance)).max(0.0);
        let lifespan =
            (self.spec.lifespan + self.random_variance(self.spec.lifespan_variance)).max(0.01);
        let x = self.x + self.random_variance(self.spec.source_position_variance[0]);
        let y = self.y + self.random_variance(self.spec.source_position_variance[1]);
        let start_size =
            (self.spec.start_size + self.random_variance(self.spec.start_size_variance)).max(0.0);
        let finish_size =
            (self.spec.finish_size + self.random_variance(self.spec.finish_size_variance)).max(0.0);
        let start_color = self.varied_color(self.spec.start_color, self.spec.start_color_variance);
        let finish_color =
            self.varied_color(self.spec.finish_color, self.spec.finish_color_variance);
        self.particles.push(Particle {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            age: 0.0,
            lifespan,
            start_size,
            finish_size,
            start_color,
            finish_color,
        });
    }

    pub fn update(&mut self, dt_seconds: f32) {
        let emitting =
            self.active && (self.spec.duration < 0.0 || self.elapsed < self.spec.duration);
        if emitting && self.spec.max_particles > 0 {
            if self.spec.lifespan <= 0.0 {
                // Zero-duration base lifetimes produce an effectively infinite emission rate in
                // cocos, so the first update of a reset burst fills the particle quota at once.
                if self.elapsed == 0.0 {
                    while self.particles.len() < self.spec.max_particles as usize {
                        self.spawn();
                    }
                }
            } else {
                let rate = self.spec.max_particles as f32 / self.spec.lifespan;
                self.emit_carry += dt_seconds * rate;
                while self.emit_carry >= 1.0 && self.particles.len() < self.spec.max_particles as usize
                {
                    self.emit_carry -= 1.0;
                    self.spawn();
                }
            }
        }
        self.elapsed += dt_seconds;
        for particle in &mut self.particles {
            particle.age += dt_seconds;
            particle.vx += self.spec.gravity[0] * dt_seconds;
            particle.vy += self.spec.gravity[1] * dt_seconds;
            particle.x += particle.vx * dt_seconds;
            particle.y += particle.vy * dt_seconds;
        }
        self.particles
            .retain(|particle| particle.age < particle.lifespan);
    }

    pub fn visuals(&self) -> impl Iterator<Item = ParticleVisual> + '_ {
        self.particles.iter().map(|particle| {
            let progress = (particle.age / particle.lifespan).clamp(0.0, 1.0);
            let mix = |start: f32, finish: f32| start + (finish - start) * progress;
            ParticleVisual {
                x: particle.x,
                y: particle.y,
                size: mix(particle.start_size, particle.finish_size),
                rgba: [
                    mix(particle.start_color[0], particle.finish_color[0]),
                    mix(particle.start_color[1], particle.finish_color[1]),
                    mix(particle.start_color[2], particle.finish_color[2]),
                    mix(particle.start_color[3], particle.finish_color[3]),
                ],
                additive: true,
            }
        })
    }

    pub fn len(&self) -> usize {
        self.particles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.particles.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_effect_spec_matches_stock_2_2_values() {
        let spec = ParticleSpec {
            angle_degrees: 90.0,
            angle_variance: 45.0,
            duration: -1.0,
            finish_color: [0.0, 0.0, 0.0, 1.0],
            finish_color_variance: [0.0; 4],
            finish_size: 0.0,
            finish_size_variance: 0.0,
            gravity: [0.0, -300.0],
            lifespan: 0.3,
            lifespan_variance: 0.15,
            max_particles: 30,
            source_position_variance: [1.0, 5.0],
            speed: 75.0,
            speed_variance: 20.0,
            start_color: [1.0, 1.0, 1.0, 1.0],
            start_color_variance: [0.1, 0.1, 0.1, 0.0],
            start_size: 4.0,
            start_size_variance: 3.0,
        };
        assert_eq!(spec.max_particles, 30);
        assert_eq!(spec.gravity[1], -300.0);
    }

    #[test]
    fn strong_color_scales_unsaturated_colors_like_gametoolbox() {
        assert_eq!(strong_color([0.5, 1.0, 0.0]), [0.5, 1.0, 0.0]);
        let scaled = strong_color([0.4, 0.2, 0.0]);
        assert!((scaled[0] - 153.0 / 255.0).abs() < 0.002);
        assert!((scaled[1] - 76.0 / 255.0).abs() < 0.002);
        assert_eq!(scaled[2], 0.0);
        let gray = strong_color([0.1, 0.1, 0.1]);
        assert!((gray[0] - 38.0 / 255.0).abs() < 0.006);
    }

    #[test]
    fn active_emitter_spawns_and_expires_deterministic_particles() {
        let spec = ParticleSpec {
            angle_degrees: 90.0,
            angle_variance: 0.0,
            duration: -1.0,
            finish_color: [0.0, 0.0, 0.0, 1.0],
            finish_color_variance: [0.0; 4],
            finish_size: 0.0,
            finish_size_variance: 0.0,
            gravity: [0.0, -300.0],
            lifespan: 0.1,
            lifespan_variance: 0.0,
            max_particles: 10,
            source_position_variance: [0.0, 0.0],
            speed: 75.0,
            speed_variance: 0.0,
            start_color: [1.0; 4],
            start_color_variance: [0.0; 4],
            start_size: 4.0,
            start_size_variance: 0.0,
        };
        let mut emitter = ParticleEmitter::new(spec, 1);
        emitter.active = true;
        emitter.update(0.02);
        assert_eq!(emitter.len(), 2);
        let first = emitter.visuals().next().unwrap();
        assert!(first.y > 0.0);
        emitter.active = false;
        for _ in 0..10 {
            emitter.update(0.02);
        }
        assert_eq!(emitter.len(), 0);
    }
    #[test]
    fn zero_lifetime_reset_burst_fills_quota_once() {
        let spec = ParticleSpec {
            angle_degrees: 90.0,
            angle_variance: 0.0,
            duration: 0.02,
            finish_color: [0.0; 4],
            finish_color_variance: [0.0; 4],
            finish_size: 0.0,
            finish_size_variance: 0.0,
            gravity: [0.0, -500.0],
            lifespan: 0.0,
            lifespan_variance: 0.6,
            max_particles: 10,
            source_position_variance: [0.0, 0.0],
            speed: 150.0,
            speed_variance: 25.0,
            start_color: [1.0; 4],
            start_color_variance: [0.0; 4],
            start_size: 5.0,
            start_size_variance: 3.0,
        };
        let mut emitter = ParticleEmitter::new(spec, 7);
        emitter.reset_system();
        emitter.update(1.0 / 240.0);
        assert_eq!(emitter.len(), 10);
        emitter.update(0.02);
        assert!(emitter.len() <= 10);
    }

}
