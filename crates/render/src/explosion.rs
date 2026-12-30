//! Player death explosion: the original game breaks the player icon into rectangular
//! fragments that fly outward with rotation under gravity, alongside a burst of small
//! square particles in the player colors. Fragment sprites are produced by slicing the
//! composed icon frames into a fixed grid at load time. Exact fragment velocities and
//! the original random distribution are not yet decompilation-validated; the current
//! constants are visually matched against 2.2091 gameplay captures and documented as
//! approximation pending binary analysis.

use image::RgbaImage;

/// One icon fragment in flight.
#[derive(Debug, Clone, Copy)]
pub struct ExplosionFragment {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub rotation: f32,
    pub angular_velocity: f32,
    /// Index into the fragment texture list produced by `slice_icon_frames`.
    pub piece: usize,
    /// Which tint layer this fragment belongs to: 0 = primary, 1 = secondary.
    pub layer: usize,
}

pub struct DeathExplosion {
    pub fragments: Vec<ExplosionFragment>,
    pub age_seconds: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    rng: u64,
}

/// Fragment lifetime in seconds; fragments fade out over the final third.
pub const FRAGMENT_LIFETIME: f32 = 0.55;
const GRAVITY: f32 = -1150.0;

fn next_unit(rng: &mut u64) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    ((*rng >> 11) as f32) / ((1u64 << 53) as f32)
}

impl DeathExplosion {
    /// Spawn the fragment burst at the player center. `piece_count` is the number of
    /// grid slices per layer available (pieces per layer = grid*grid).
    pub fn spawn(x: f32, y: f32, pieces_per_layer: usize, seed: u64) -> Self {
        let mut rng = seed.max(1);
        let mut fragments = Vec::with_capacity(pieces_per_layer * 2);
        for layer in 0..2 {
            for piece in 0..pieces_per_layer {
                let angle = std::f32::consts::PI * (0.15 + 0.7 * next_unit(&mut rng));
                let speed = 140.0 + 320.0 * next_unit(&mut rng);
                fragments.push(ExplosionFragment {
                    x,
                    y,
                    vx: angle.cos() * speed * (0.6 + 0.8 * next_unit(&mut rng)),
                    vy: angle.sin() * speed,
                    rotation: next_unit(&mut rng) * 360.0,
                    angular_velocity: (next_unit(&mut rng) * 2.0 - 1.0) * 720.0,
                    piece,
                    layer,
                });
            }
        }
        Self {
            fragments,
            age_seconds: 0.0,
            origin_x: x,
            origin_y: y,
            rng,
        }
    }

    pub fn update(&mut self, dt_seconds: f32) {
        self.age_seconds += dt_seconds;
        for fragment in &mut self.fragments {
            fragment.vy += GRAVITY * dt_seconds;
            fragment.x += fragment.vx * dt_seconds;
            fragment.y += fragment.vy * dt_seconds;
            fragment.rotation += fragment.angular_velocity * dt_seconds;
        }
    }

    pub fn alive(&self) -> bool {
        self.age_seconds < FRAGMENT_LIFETIME
    }

    /// Opacity multiplier for fragments at the current age.
    pub fn opacity(&self) -> f32 {
        let fade_start = FRAGMENT_LIFETIME * 0.66;
        if self.age_seconds <= fade_start {
            1.0
        } else {
            1.0 - (self.age_seconds - fade_start) / (FRAGMENT_LIFETIME - fade_start)
        }
    }
}

/// Slice an icon frame into a grid of piece images, row-major, for fragment rendering.
/// Pieces keep their original pixel resolution so they render at the same scale as the
/// unsliced icon.
pub fn slice_icon_frame(frame: &RgbaImage, grid: u32) -> Vec<RgbaImage> {
    let width = frame.width();
    let height = frame.height();
    let mut pieces = Vec::with_capacity((grid * grid) as usize);
    for row in 0..grid {
        for column in 0..grid {
            let x0 = column * width / grid;
            let x1 = (column + 1) * width / grid;
            let y0 = row * height / grid;
            let y1 = (row + 1) * height / grid;
            let mut piece = RgbaImage::new(x1 - x0, y1 - y0);
            for y in y0..y1 {
                for x in x0..x1 {
                    piece.put_pixel(x - x0, y - y0, *frame.get_pixel(x, y));
                }
            }
            pieces.push(piece);
        }
    }
    pieces
}

/// Piece-center offset (in GD units, y-up) of a grid piece within the unsliced frame,
/// given the frame's rendered size in GD units. Used to position fragments at their
/// correct initial offsets within the player icon.
pub fn piece_offset(piece: usize, grid: u32, frame_width: f32, frame_height: f32) -> (f32, f32) {
    let grid = grid as usize;
    let row = piece / grid;
    let column = piece % grid;
    let cell_w = frame_width / grid as f32;
    let cell_h = frame_height / grid as f32;
    (
        (column as f32 + 0.5) * cell_w - frame_width * 0.5,
        frame_height * 0.5 - (row as f32 + 0.5) * cell_h,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slicing_preserves_total_pixels() {
        let frame = RgbaImage::from_pixel(30, 30, image::Rgba([255, 255, 255, 255]));
        let pieces = slice_icon_frame(&frame, 3);
        assert_eq!(pieces.len(), 9);
        assert_eq!(pieces[0].dimensions(), (10, 10));
    }

    #[test]
    fn fragments_fall_and_fade() {
        let mut explosion = DeathExplosion::spawn(0.0, 100.0, 9, 7);
        assert!(!explosion.fragments.is_empty());
        let start_y = explosion.fragments[0].y;
        for _ in 0..30 {
            explosion.update(1.0 / 240.0);
        }
        assert!(explosion.alive());
        assert_ne!(explosion.fragments[0].y, start_y);
        for _ in 0..200 {
            explosion.update(1.0 / 240.0);
        }
        assert!(!explosion.alive());
    }

    #[test]
    fn piece_offsets_center_grid() {
        let (x0, y0) = piece_offset(0, 3, 30.0, 30.0);
        let (x8, y8) = piece_offset(8, 3, 30.0, 30.0);
        assert!(x0 < 0.0 && y0 > 0.0);
        assert!(x8 > 0.0 && y8 < 0.0);
        assert!((x0 + x8).abs() < 1e-4);
    }
}

/// Expanding shockwave bubble shown at death: a soft radial-gradient circle that
/// expands rapidly and fades, tinted with the player primary color. Visual constants
/// fitted against live 2.2091 death captures; not yet decompilation-validated.
// Frame-counted against live 2.2091 death captures: the real bubble expands
// over roughly 0.4 seconds, holds near peak, then collapses within about
// 0.15-0.2 seconds; total visible lifetime ~0.6 seconds.
pub const BUBBLE_LIFETIME: f32 = 0.6;
pub const BUBBLE_EXPAND_SECONDS: f32 = 0.38;
pub const BUBBLE_MAX_RADIUS: f32 = 60.0;

/// Bubble radius in world units at the given age.
pub fn bubble_radius(age_seconds: f32) -> f32 {
    let t = (age_seconds / BUBBLE_EXPAND_SECONDS).min(1.0);
    // ease-out expansion
    let ease = 1.0 - (1.0 - t) * (1.0 - t);
    BUBBLE_MAX_RADIUS * ease
}

/// Bubble opacity at the given age.
pub fn bubble_opacity(age_seconds: f32) -> f32 {
    if age_seconds >= BUBBLE_LIFETIME {
        0.0
    } else {
        // The real bubble holds opacity through expansion and fades fast in
        // the final quarter of its lifetime.
        let fade_start = BUBBLE_LIFETIME * 0.72;
        // Peak opacity fitted against live captures: the real bubble is a
        // translucent shell - the background mosaic stays visible through its
        // center, so the peak sits well below full white-out.
        const PEAK: f32 = 0.55;
        if age_seconds < fade_start {
            PEAK
        } else {
            (1.0 - (age_seconds - fade_start) / (BUBBLE_LIFETIME - fade_start)) * PEAK
        }
    }
}

/// Generate a soft radial-gradient circle sprite (white, alpha falls off to the edge).
pub fn bubble_texture(diameter: u32) -> RgbaImage {
    let mut image = RgbaImage::new(diameter, diameter);
    let center = (diameter as f32 - 1.0) / 2.0;
    for y in 0..diameter {
        for x in 0..diameter {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt() / center.max(1.0);
            let alpha = if dist >= 1.0 {
                0u8
            } else {
                // fitted against live 2.2091 death captures: nearly uniform bright
                // core out to ~55% radius, then a smooth falloff to the edge
                let fall = if dist < 0.55 {
                    1.0
                } else {
                    1.0 - (dist - 0.55) / 0.45
                };
                (fall * 255.0) as u8
            };
            image.put_pixel(x, y, image::Rgba([255, 255, 255, alpha]));
        }
    }
    image
}
