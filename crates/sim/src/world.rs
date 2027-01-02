/// Static collision geometry in Geometry Dash's internal engine coordinates.
///
/// Level-object coordinates use the level-space y axis; adding 90 converts them to the runtime's
/// internal playfield space. This type currently models unrotated rectangular solids only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidBox {
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub top: f64,
    /// Breakable bricks remain solid support from above but do not kill the player on
    /// side/underside contact. Persistent destruction state is still modeled separately.
    pub breakable: bool,
    /// Platformer ice surface (object property 137).
    pub ice: bool,
}

impl SolidBox {
    pub fn from_internal_center(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            left: x - width * 0.5,
            right: x + width * 0.5,
            bottom: y - height * 0.5,
            top: y + height * 0.5,
            breakable: false,
            ice: false,
        }
    }

    pub fn from_level_center(x: f64, level_y: f64, width: f64, height: f64) -> Self {
        Self::from_internal_center(x, level_y + 90.0, width, height)
    }

    pub fn with_breakable(mut self, breakable: bool) -> Self {
        self.breakable = breakable;
        self
    }

    pub fn with_ice(mut self, ice: bool) -> Self {
        self.ice = ice;
        self
    }

    fn overlaps(self, other: SolidBox) -> bool {
        self.left < other.right
            && self.right > other.left
            && self.bottom < other.top
            && self.top > other.bottom
    }
}

pub fn player_outer_box(x: f64, y: f64) -> SolidBox {
    player_outer_box_scaled(x, y, 1.0)
}

/// Empirical non-platformer dash slope from the x64 2.2 executable. The original
/// measures rotation in screen space but keeps horizontal dash travel forward, making
/// the vertical slope `-sin(rotation) / abs(cos(rotation))`, limited to ±tan(70°).
pub fn nonplatformer_dash_slope(rotation_degrees: f64) -> f64 {
    let normalized = rotation_degrees.rem_euclid(360.0);
    if (normalized % 180.0).abs() < 0.000_001 || (normalized % 180.0 - 180.0).abs() < 0.000_001 {
        return 0.0;
    }
    let radians = normalized.to_radians();
    let raw = -radians.sin() / radians.cos().abs();
    raw.clamp(-70.0_f64.to_radians().tan(), 70.0_f64.to_radians().tan())
}

pub fn player_outer_box_scaled(x: f64, y: f64, scale: f64) -> SolidBox {
    SolidBox::from_internal_center(x, y, 30.0 * scale, 30.0 * scale)
}

pub fn player_mode_outer_box_scaled(x: f64, y: f64, scale: f64, mode: crate::GameMode) -> SolidBox {
    let (width, height) = match mode {
        crate::GameMode::Wave => (10.0, 10.0),
        crate::GameMode::Spider => (27.0, 27.0),
        // Real-binary measurement (2.2091 memory trace + visual capture, PARITY_BOARD
        // handoffs 156-158): the ship rides flat ground at center+6 and ceiling-pins
        // symmetrically — its collision rect is 30 wide but only ~12 tall, unlike the
        // cube's 30x30. The machine-translated oracle's generic 30x30 rect is wrong here.
        crate::GameMode::Ship => (30.0, 12.0),
        _ => (30.0, 30.0),
    };
    SolidBox::from_internal_center(x, y, width * scale, height * scale)
}

pub fn player_inner_box(x: f64, y: f64) -> SolidBox {
    player_inner_box_scaled(x, y, 1.0)
}

pub fn player_inner_box_scaled(x: f64, y: f64, scale: f64) -> SolidBox {
    player_mode_inner_box_scaled(x, y, scale, crate::GameMode::Cube)
}

pub fn player_mode_inner_box_scaled(x: f64, y: f64, scale: f64, mode: crate::GameMode) -> SolidBox {
    let size = match mode {
        crate::GameMode::Wave => 3.0,
        crate::GameMode::Spider => 8.1,
        _ => 9.0,
    } * scale;
    SolidBox::from_internal_center(x, y, size, size)
}

/// Objects exposing an axis-aligned broad-phase bounding box.
pub trait CollisionBounds {
    fn bounds(&self) -> SolidBox;
}

impl CollisionBounds for SolidBox {
    fn bounds(&self) -> SolidBox {
        *self
    }
}

/// A static slope in internal engine coordinates.
///
/// `direction` is the original orientation index 0-7 computed by
/// `GameObject::determineSlopeDirection` from quarter rotation and flip state. Directions 0-3
/// are vertical-response floor/ceiling orientations; 4-7 are axis-swapped wall orientations.
/// Direction 0 is the canonical unrotated object-289 footprint whose surface ascends
/// left-to-right. Orientation geometric validation is in flux: early oracle probes used a
/// harness whose slope metadata was uninitialized (see RESEARCH.md), so fixture provenance
/// is being regenerated with canonical metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlopeObject {
    pub bounds: SolidBox,
    pub direction: u8,
}

impl SlopeObject {
    pub fn unrotated(bounds: SolidBox) -> Self {
        Self { bounds, direction: 0 }
    }

    /// Horizontal mirror: direction 2/3 (and wall variants 6/7) mirror the canonical
    /// descending footprint left-to-right.
    pub fn mirrored_horizontal(&self) -> bool {
        matches!(self.direction, 2 | 3 | 6 | 7)
    }

    /// Vertical mirror: directions 1/3 are ceiling orientations whose solid side faces
    /// downward; the player rides the underside while upside-down.
    pub fn ceiling(&self) -> bool {
        matches!(self.direction, 1 | 3)
    }

    /// Axis-swapped wall orientations produced by 90/270 degree rotation.
    pub fn wall(&self) -> bool {
        self.direction >= 4
    }

    /// Canonical ascending-floor surface height in the slope's local (unmirrored) frame.
    /// Direction 0 is the unrotated object-289 triangle, whose edge ascends left-to-right
    /// (verified against the 2.2091 sprite alpha mask and the decompiled `slopeYPos`).
    /// `x` here is the player x already mirrored into the local frame.
    pub fn local_surface_y(&self, x: f64) -> f64 {
        let ratio = (self.bounds.top - self.bounds.bottom) / (self.bounds.right - self.bounds.left);
        self.bounds.bottom + (x - self.bounds.left) * ratio
    }

    /// World-frame surface height of the slope edge line at world x. Extrapolates beyond the
    /// rectangular object ends exactly like the original `GameObject::slopeYPos`.
    pub fn oriented_surface_y(&self, x: f64) -> f64 {
        let mirror_x = self.bounds.left + self.bounds.right;
        let mirror_y = self.bounds.top + self.bounds.bottom;
        let local_x = if self.mirrored_horizontal() { mirror_x - x } else { x };
        let local = self.local_surface_y(local_x);
        if self.ceiling() { mirror_y - local } else { local }
    }

    /// World x mirrored into the slope's local frame.
    pub fn local_x(&self, x: f64) -> f64 {
        if self.mirrored_horizontal() {
            self.bounds.left + self.bounds.right - x
        } else {
            x
        }
    }


    /// Solid triangle vertices in internal coordinates, honoring the orientation mirrors.
    /// The canonical floor slope fills below the ascending edge (right-angle corner at the
    /// bottom-right); horizontal and vertical mirrors move the right-angle corner accordingly.
    pub fn solid_triangle(&self) -> [[f64; 2]; 3] {
        let (l, r, b, t) = (
            self.bounds.left,
            self.bounds.right,
            self.bounds.bottom,
            self.bounds.top,
        );
        match (self.mirrored_horizontal(), self.ceiling()) {
            (false, false) => [[l, b], [r, b], [r, t]],
            (true, false) => [[l, b], [r, b], [l, t]],
            (false, true) => [[l, t], [r, t], [r, b]],
            (true, true) => [[l, t], [r, t], [l, b]],
        }
    }

    /// Conservative overlap test between the slope's solid triangle and an axis-aligned box,
    /// covering corner containment in both directions plus edge crossings.
    pub fn solid_overlaps(&self, player: SolidBox) -> bool {
        let tri = self.solid_triangle();
        let point_in_triangle = |px: f64, py: f64| {
            let sign = |a: [f64; 2], b: [f64; 2]| (px - b[0]) * (a[1] - b[1]) - (a[0] - b[0]) * (py - b[1]);
            let d1 = sign(tri[0], tri[1]);
            let d2 = sign(tri[1], tri[2]);
            let d3 = sign(tri[2], tri[0]);
            let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
            let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
            !(has_neg && has_pos)
        };
        let corners = [
            [player.left, player.bottom],
            [player.right, player.bottom],
            [player.left, player.top],
            [player.right, player.top],
        ];
        if corners.iter().any(|[x, y]| point_in_triangle(*x, *y)) {
            return true;
        }
        let point_in_box = |px: f64, py: f64| {
            px >= player.left && px <= player.right && py >= player.bottom && py <= player.top
        };
        if tri.iter().any(|[x, y]| point_in_box(*x, *y)) {
            return true;
        }
        // Edge crossing: the diagonal edge can pierce the box without either containment.
        let edges = [[0, 1], [1, 2], [2, 0]];
        let segments_intersect = |a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]| {
            let cross = |o: [f64; 2], p: [f64; 2], q: [f64; 2]| {
                (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0])
            };
            let d1 = cross(c, d, a);
            let d2 = cross(c, d, b);
            let d3 = cross(a, b, c);
            let d4 = cross(a, b, d);
            ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
        };
        let box_edges = [
            [[player.left, player.bottom], [player.right, player.bottom]],
            [[player.right, player.bottom], [player.right, player.top]],
            [[player.right, player.top], [player.left, player.top]],
            [[player.left, player.top], [player.left, player.bottom]],
        ];
        edges.iter().any(|[i, j]| {
            box_edges
                .iter()
                .any(|[c, d]| segments_intersect(tri[*i], tri[*j], *c, *d))
        })
    }

    pub fn surface_y(&self, x: f64) -> f64 {
        self.local_surface_y(x)
    }

    pub fn angle(&self) -> f64 {
        ((self.bounds.top - self.bounds.bottom) / (self.bounds.right - self.bounds.left)).atan()
    }
}

/// Original `GameObject::determineSlopeDirection` orientation index from quarter rotation and
/// flip state, transcribed from the decompilation. Returns `None` for non-quarter rotations
/// whose direction the original leaves invalid.
pub fn slope_direction(rotation_degrees: f64, flip_x: bool, flip_y: bool) -> Option<u8> {
    let rr = rotation_degrees.round().rem_euclid(360.0) as i64;
    let quarter = (rotation_degrees - rotation_degrees.round()).abs() < 0.000_001
        && rr % 90 == 0;
    if !quarter {
        return None;
    }
    let dir = if flip_x && flip_y {
        match rr {
            180 => 0,
            0 => 3,
            270 => 4,
            90 => 5,
            _ => return None,
        }
    } else if flip_x {
        match rr {
            180 => 1,
            0 => 2,
            90 => 6,
            270 => 7,
            _ => return None,
        }
    } else if flip_y {
        match rr {
            0 => 1,
            180 => 2,
            270 => 6,
            90 => 7,
            _ => return None,
        }
    } else {
        match rr {
            0 => 0,
            180 => 3,
            90 => 4,
            270 => 5,
            _ => return None,
        }
    };
    Some(dir)
}

impl SlopeObject {
    /// Decompiled `GameObject::slopeWallLeft`: true for directions 2, 3, 4 and 6.
    pub fn wall_left(&self) -> bool {
        matches!(self.direction, 2 | 3 | 4 | 6)
    }

    /// Decompiled `GameObject::slopeFloorTop`: true for directions 1, 3, 5 and 6.
    pub fn floor_top(&self) -> bool {
        matches!(self.direction, 1 | 3 | 5 | 6)
    }
}

impl CollisionBounds for SlopeObject {
    fn bounds(&self) -> SolidBox {
        self.bounds
    }
}

/// A circular hazard in internal engine coordinates.
///
/// Geometry Dash's normal object-circle test is intentionally imperfect: it accepts containment of
/// the circle center in the player rectangle or intersection with any rectangle corner, but does
/// not perform a complete closest-point rectangle/circle test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircularHazard {
    pub center_x: f64,
    pub center_y: f64,
    pub radius: f64,
    pub bounds: SolidBox,
}

impl CircularHazard {
    pub fn from_level_center(x: f64, level_y: f64, radius: f64) -> Self {
        let center_x = x;
        let center_y = level_y + 90.0;
        Self {
            center_x,
            center_y,
            radius,
            bounds: SolidBox {
                left: center_x - radius,
                right: center_x + radius,
                bottom: center_y - radius,
                top: center_y + radius,
                breakable: false,
                ice: false,
            },
        }
    }

    pub fn intersects_player(&self, player: SolidBox) -> bool {
        if self.center_x >= player.left
            && self.center_x <= player.right
            && self.center_y >= player.bottom
            && self.center_y <= player.top
        {
            return true;
        }
        let radius_squared = self.radius * self.radius;
        [
            (player.right, player.top),
            (player.right, player.bottom),
            (player.left, player.bottom),
            (player.left, player.top),
        ]
        .into_iter()
        .any(|(x, y)| {
            let dx = x - self.center_x;
            let dy = y - self.center_y;
            dx * dx + dy * dy < radius_squared
        })
    }
}

impl CollisionBounds for CircularHazard {
    fn bounds(&self) -> SolidBox {
        self.bounds
    }
}

/// Static hazard geometry, preserving whether the authored object uses a rectangle or circle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HazardObject {
    Rect(SolidBox),
    Circle(CircularHazard),
}

impl From<SolidBox> for HazardObject {
    fn from(value: SolidBox) -> Self {
        Self::Rect(value)
    }
}

impl CollisionBounds for HazardObject {
    fn bounds(&self) -> SolidBox {
        match self {
            Self::Rect(bounds) => *bounds,
            Self::Circle(circle) => circle.bounds,
        }
    }
}

impl HazardObject {
    pub fn intersects_player_outer(&self, player: SolidBox) -> bool {
        match self {
            Self::Rect(bounds) => boxes_overlap(*bounds, player),
            Self::Circle(circle) => circle.intersects_player(player),
        }
    }
}

/// Broad-phase indexed static object list.
///
/// Objects are inserted into every overlapping 100x100 engine-space cell. Queries return objects in
/// original insertion order so narrow-phase behavior remains deterministic and equivalent to
/// scanning the unindexed list.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionList<T = SolidBox> {
    // Static geometry is immutable once the level is built but the list is cloned into
    // every per-mode kernel (and again per batch simulation). Arc-sharing keeps those
    // clones at refcount cost; the rare runtime mutations (breakable blocks) copy-on-write.
    items: std::sync::Arc<Vec<T>>,
    cells: std::sync::Arc<std::collections::HashMap<(i32, i32), Vec<usize>>>,
    dynamic_items: std::sync::Arc<Vec<T>>,
    dynamic_cells: std::sync::Arc<std::collections::HashMap<(i32, i32), Vec<usize>>>,
}

impl<T> Default for CollisionList<T> {
    fn default() -> Self {
        Self {
            items: std::sync::Arc::new(Vec::new()),
            cells: std::sync::Arc::new(std::collections::HashMap::new()),
            dynamic_items: std::sync::Arc::new(Vec::new()),
            dynamic_cells: std::sync::Arc::new(std::collections::HashMap::new()),
        }
    }
}

impl<T> CollisionList<T>
where
    T: CollisionBounds + Copy,
{
    const CELL_SIZE: f64 = 100.0;

    fn cell_range(minimum: f64, maximum: f64) -> (i32, i32) {
        (
            (minimum / Self::CELL_SIZE).floor() as i32,
            (maximum / Self::CELL_SIZE).floor() as i32,
        )
    }

    pub fn push(&mut self, object: T) {
        let index = self.items.len();
        let bounds = object.bounds();
        let (min_x, max_x) = Self::cell_range(bounds.left, bounds.right);
        let (min_y, max_y) = Self::cell_range(bounds.bottom, bounds.top);
        let cells = std::sync::Arc::make_mut(&mut self.cells);
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                cells.entry((x, y)).or_default().push(index);
            }
        }
        std::sync::Arc::make_mut(&mut self.items).push(object);
    }

    pub fn clear_dynamic(&mut self) {
        std::sync::Arc::make_mut(&mut self.dynamic_items).clear();
        std::sync::Arc::make_mut(&mut self.dynamic_cells).clear();
    }

    pub fn push_dynamic(&mut self, object: T) {
        let index = self.dynamic_items.len();
        let bounds = object.bounds();
        let (min_x, max_x) = Self::cell_range(bounds.left, bounds.right);
        let (min_y, max_y) = Self::cell_range(bounds.bottom, bounds.top);
        let cells = std::sync::Arc::make_mut(&mut self.dynamic_cells);
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                cells.entry((x, y)).or_default().push(index);
            }
        }
        std::sync::Arc::make_mut(&mut self.dynamic_items).push(object);
    }

    pub fn copy_dynamic_from(&mut self, source: &Self) {
        self.dynamic_items = std::sync::Arc::clone(&source.dynamic_items);
        self.dynamic_cells = std::sync::Arc::clone(&source.dynamic_cells);
    }

    pub fn dynamic_len(&self) -> usize {
        self.dynamic_items.len()
    }

    pub fn overlapping(&self, area: SolidBox) -> Vec<T> {
        let (min_x, max_x) = Self::cell_range(area.left, area.right);
        let (min_y, max_y) = Self::cell_range(area.bottom, area.top);
        let mut indices = Vec::new();
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                if let Some(cell) = self.cells.get(&(x, y)) {
                    indices.extend(cell.iter().copied());
                }
            }
        }
        if indices.len() > 1 {
            indices.sort_unstable();
            indices.dedup();
        }
        // Dynamic collision objects exist only when move/rotate triggers reshaped the
        // level — almost never in the official classic levels. The empty scan used to
        // cost as much as the whole static pass on every query.
        let mut dynamic_indices = Vec::new();
        if !self.dynamic_items.is_empty() {
            for x in min_x..=max_x {
                for y in min_y..=max_y {
                    if let Some(cell) = self.dynamic_cells.get(&(x, y)) {
                        dynamic_indices.extend(cell.iter().copied());
                    }
                }
            }
            if dynamic_indices.len() > 1 {
                dynamic_indices.sort_unstable();
                dynamic_indices.dedup();
            }
        }
        indices
            .into_iter()
            .map(|index| self.items[index])
            .chain(
                dynamic_indices
                    .into_iter()
                    .map(|index| self.dynamic_items[index]),
            )
            .filter(|object| boxes_overlap(object.bounds(), area))
            .collect()
    }
}

impl CollisionList<SolidBox> {
    pub fn remove_object(&mut self, object: SolidBox) -> bool {
        let removed = if let Some(index) = self.items.iter().position(|item| *item == object) {
            std::sync::Arc::make_mut(&mut self.items).remove(index);
            true
        } else {
            false
        };
        let mut removed_dynamic = false;
        if self.dynamic_items.contains(&object) {
            let dynamic_items: Vec<SolidBox> = self
                .dynamic_items
                .iter()
                .copied()
                .filter(|item| *item != object)
                .collect();
            self.dynamic_items = std::sync::Arc::new(Vec::new());
            self.dynamic_cells = std::sync::Arc::new(std::collections::HashMap::new());
            for item in dynamic_items {
                self.push_dynamic(item);
            }
            removed_dynamic = true;
        }
        if removed {
            let items = std::mem::take(std::sync::Arc::make_mut(&mut self.items));
            std::sync::Arc::make_mut(&mut self.cells).clear();
            for item in items {
                self.push(item);
            }
        }
        removed || removed_dynamic
    }
}

impl<'a, T> IntoIterator for &'a CollisionList<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T> std::ops::Deref for CollisionList<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        self.items.as_slice()
    }
}

pub fn boxes_overlap(a: SolidBox, b: SolidBox) -> bool {
    a.overlaps(b)
}

/// CCRect::intersectsRect treats exact edge contact as intersection. Ring activation
/// relies on that boundary-inclusive behavior at scaled contact extremes.
pub fn ring_boxes_overlap(a: SolidBox, b: SolidBox) -> bool {
    a.left <= b.right && a.right >= b.left && a.bottom <= b.top && a.top >= b.bottom
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadKind {
    Yellow,
    Pink,
    Gravity,
    Red,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrientedCollisionObject {
    pub collision: SolidBox,
    pub facing_down: bool,
}

impl CollisionBounds for OrientedCollisionObject {
    fn bounds(&self) -> SolidBox {
        self.collision
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JumpPad {
    pub kind: PadKind,
    pub collision: SolidBox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingKind {
    Yellow,
    Pink,
    Gravity,
    Green,
    Black,
    Red,
    Dash,
    GravityDash,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashRingProperties {
    /// Editor key 586. Platformer dash velocity multiplier.
    pub speed: f64,
    /// Editor key 588. Force applied when a platformer dash ends.
    pub end_boost: f64,
    /// Editor key 590. Automatic platformer dash timeout in seconds.
    pub max_duration: f64,
    /// Editor key 587. Collision does not stop the dash.
    pub allow_collide: bool,
    /// Editor key 589. Clear residual force when the dash ends.
    pub stop_slide: bool,
}

impl Default for DashRingProperties {
    fn default() -> Self {
        Self {
            speed: 1.0,
            end_boost: 1.0,
            max_duration: 0.0,
            allow_collide: false,
            stop_slide: false,
        }
    }
}

/// Positive jump-ring impulse magnitude derived from `PlayerObject::ringJump`.
///
/// `base_jump_velocity` is the speed-dependent player jump velocity in 60 Hz units.
/// The original encodes these impulses at thousandth precision; mode multipliers for
/// ball (0.7) and swing (0.6) are part of the effective factor table.
/// `PlayerObject::setYVelocity` thousandth encoding. The original splits the
/// integer and fractional parts, rounds fractional milliseconds, and stores the
/// recombined value. Later ball/swing post-multipliers bypass this until the next
/// ordinary velocity addition re-encodes the total.
pub fn encoded_y_velocity(value: f64) -> f64 {
    let integer = value.trunc();
    if value == integer {
        value
    } else {
        integer + ((value - integer) * 1000.0).round() / 1000.0
    }
}

fn ring_pre_encoded_impulse(base_jump_velocity: f64, type_factor: f64, mini_factor: f64) -> f64 {
    // `ringJump` first rounds the type/flip product to float precision, then
    // applies the mini factor in float precision before `setYVelocity` encoding.
    let typed = (base_jump_velocity * type_factor) as f32;
    (typed * mini_factor as f32) as f64
}

pub fn ring_jump_magnitude(
    kind: RingKind,
    mode: crate::GameMode,
    scale: f64,
    base_jump_velocity: f64,
) -> f64 {
    use crate::GameMode;
    if kind == RingKind::Black {
        let flying = matches!(
            mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
        );
        return if flying {
            if mode == GameMode::Ufo {
                11.2
            } else {
                14.0
            }
        } else if mode == GameMode::Spider {
            16.5
        } else {
            15.0
        };
    }
    if matches!(kind, RingKind::Dash | RingKind::GravityDash) {
        return 0.0;
    }
    let mini = scale != 1.0;
    // Thousandth-scale normal-speed impulses validated by the x64 activation traces.
    // `ringJump` multiplies these coefficients by the speed-dependent base jump
    // velocity, so preserve the validated normal values and scale that ratio.
    let normal_magnitude = match kind {
        RingKind::Yellow => {
            if matches!(mode, GameMode::Ball | GameMode::Spider) {
                if mini {
                    6.26
                } else {
                    7.826
                }
            } else if mode == GameMode::Robot {
                if mini {
                    8.05
                } else {
                    10.062
                }
            } else if mode == GameMode::Swing {
                if mini {
                    5.366
                } else {
                    6.708
                }
            } else if mini {
                8.944
            } else {
                11.18
            }
        }
        RingKind::Pink => match mode {
            GameMode::Ball => {
                if mini {
                    4.821
                } else {
                    6.026
                }
            }
            GameMode::Spider => {
                if mini {
                    4.508
                } else {
                    5.635
                }
            }
            GameMode::Ship => {
                if mini {
                    3.309
                } else {
                    4.137
                }
            }
            GameMode::Ufo => {
                if mini {
                    3.756
                } else {
                    4.696
                }
            }
            GameMode::Swing => {
                if mini {
                    3.864
                } else {
                    4.83
                }
            }
            _ => {
                if mini {
                    6.44
                } else {
                    8.05
                }
            }
        },
        RingKind::Gravity => {
            if matches!(mode, GameMode::Ball | GameMode::Spider) {
                if mini {
                    2.505
                } else {
                    3.131
                }
            } else if mode == GameMode::Swing {
                if mini {
                    2.147
                } else {
                    2.683
                }
            } else if mini {
                if mode == GameMode::Cube {
                    3.577
                } else {
                    3.578
                }
            } else {
                4.472
            }
        }
        RingKind::Green => {
            if matches!(mode, GameMode::Ball | GameMode::Spider) {
                if mini {
                    6.26
                } else {
                    7.826
                }
            } else if mode == GameMode::Ship {
                if mini {
                    6.261
                } else {
                    7.826
                }
            } else if mode == GameMode::Swing {
                if mini {
                    5.366
                } else {
                    6.708
                }
            } else if mini {
                8.944
            } else {
                11.18
            }
        }
        RingKind::Red => match mode {
            GameMode::Ball | GameMode::Spider => {
                if mini {
                    8.389
                } else {
                    10.486
                }
            }
            GameMode::Ship => {
                if mini {
                    12.522
                } else {
                    11.18
                }
            }
            GameMode::Ufo => {
                if mini {
                    12.164
                } else {
                    11.404
                }
            }
            GameMode::Swing => {
                if mini {
                    7.405
                } else {
                    9.257
                }
            }
            GameMode::Robot => {
                if mini {
                    11.448
                } else {
                    14.31
                }
            }
            _ => {
                if mini {
                    12.343
                } else {
                    15.428
                }
            }
        },
        RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
    };
    if mode == GameMode::Ball {
        // Ball impulses expose the original two-stage encoding exactly in
        // activation-memory probes: the type/mini impulse is float-rounded,
        // thousandth-encoded by `setYVelocity`, and only then multiplied by the
        // ball-family post factor without another encoding pass.
        let type_factor = match kind {
            RingKind::Yellow | RingKind::Green => 1.0,
            RingKind::Pink => 0.77,
            RingKind::Gravity => 0.4,
            RingKind::Red => 1.34,
            RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
        };
        let mini_factor = if mini { 0.8 } else { 1.0 };
        let pre_encoded = ring_pre_encoded_impulse(base_jump_velocity, type_factor, mini_factor);
        return encoded_y_velocity(pre_encoded) * 0.699_999_988_079_071;
    }
    if mode == GameMode::Spider {
        // Spider shares the ball post-encoding multiplier, but its pink-ring
        // type coefficient is lower in the executable.
        let type_factor = match kind {
            RingKind::Yellow | RingKind::Green => 1.0,
            RingKind::Pink => 0.72,
            RingKind::Gravity => 0.4,
            RingKind::Red => 1.34,
            RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
        };
        let mini_factor = if mini { 0.8 } else { 1.0 };
        let pre_encoded = ring_pre_encoded_impulse(base_jump_velocity, type_factor, mini_factor);
        return encoded_y_velocity(pre_encoded) * 0.699_999_988_079_071;
    }
    if mode == GameMode::Swing {
        // Swing shares the two-stage fixed-point encoding path, then applies
        // its own post factor and mode-specific type coefficients.
        let type_factor = match kind {
            RingKind::Yellow | RingKind::Green => 1.0,
            RingKind::Pink => 0.72,
            RingKind::Gravity => 0.4,
            RingKind::Red => 1.38,
            RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
        };
        let mini_factor = if mini { 0.8 } else { 1.0 };
        let pre_encoded = ring_pre_encoded_impulse(base_jump_velocity, type_factor, mini_factor);
        return encoded_y_velocity(pre_encoded) * 0.600_000_023_841_857_9;
    }
    if matches!(mode, GameMode::Ship | GameMode::Ufo) {
        let type_factor = match kind {
            RingKind::Yellow => 1.0,
            RingKind::Green => {
                if mode == GameMode::Ship { 0.7 } else { 1.0 }
            }
            RingKind::Pink => {
                if mode == GameMode::Ship { 0.37 } else { 0.42 }
            }
            RingKind::Gravity => 0.4,
            RingKind::Red => {
                if mode == GameMode::Ship {
                    if mini { 1.4 } else { 1.0 }
                } else if mini {
                    1.36
                } else {
                    1.02
                }
            }
            RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
        };
        let mini_factor = if mini { 0.8 } else { 1.0 };
        let pre_encoded = ring_pre_encoded_impulse(base_jump_velocity, type_factor, mini_factor);
        return encoded_y_velocity(pre_encoded);
    }
    if mode == GameMode::Wave {
        let type_factor = match kind {
            RingKind::Yellow | RingKind::Green => 1.0,
            RingKind::Pink => 0.72,
            RingKind::Gravity => 0.4,
            RingKind::Red => 1.38,
            RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
        };
        let mini_factor = if mini { 0.8 } else { 1.0 };
        return encoded_y_velocity(ring_pre_encoded_impulse(
            base_jump_velocity,
            type_factor,
            mini_factor,
        ));
    }
    if matches!(mode, GameMode::Cube | GameMode::Robot) && !mini {
        // The normal-size cube exposes the unmodified type multiplier in the
        // speed-scaled oracle traces. Those impulses are rounded to thousandths.
        let type_factor = match kind {
            RingKind::Yellow => {
                if mode == GameMode::Robot {
                    0.9
                } else {
                    1.0
                }
            }
            RingKind::Green => 1.0,
            RingKind::Pink => 0.72,
            RingKind::Gravity => 0.4,
            RingKind::Red => {
                if mode == GameMode::Robot {
                    1.28
                } else {
                    1.38
                }
            }
            RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
        };
        return ((base_jump_velocity * type_factor) * 1000.0).round() / 1000.0;
    }
    if mode == GameMode::Cube && mini {
        // Mini scaling is applied inside the type impulse before thousandth
        // velocity encoding. A few fixed-point boundary values can still differ
        // by one thousandth in activation-memory probes.
        let type_factor = match kind {
            RingKind::Yellow | RingKind::Green => 1.0,
            RingKind::Pink => 0.72,
            RingKind::Gravity => 0.4,
            RingKind::Red => 1.38,
            RingKind::Black | RingKind::Dash | RingKind::GravityDash => unreachable!(),
        };
        if kind != RingKind::Gravity {
            return encoded_y_velocity(ring_pre_encoded_impulse(
                base_jump_velocity,
                type_factor,
                0.8,
            ));
        }
    }
    normal_magnitude * base_jump_velocity / 11.18
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JumpRing {
    pub kind: RingKind,
    pub collision: SolidBox,
    pub rotation_degrees: f64,
    pub dash: DashRingProperties,
}

impl Default for JumpRing {
    fn default() -> Self {
        Self {
            kind: RingKind::Yellow,
            collision: SolidBox::from_internal_center(0.0, 0.0, 0.0, 0.0),
            rotation_degrees: 0.0,
            dash: DashRingProperties::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ForceObject {
    pub collision: SolidBox,
    /// Circular force objects use this radius instead of rectangular overlap.
    pub radius: f64,
    pub rotation_degrees: f64,
    pub force: f64,
    pub min_force: f64,
    pub max_force: f64,
    /// Geometry Dash's Relative option: direction follows the object/player center angle.
    pub relative: bool,
    /// Geometry Dash's Range option: interpolate between minimum and maximum force.
    pub use_range: bool,
    /// Blocks with the same nonzero Force ID do not stack within one physics update.
    pub force_id: i32,
    /// Vertically flipped force objects use the opposite direction in the original.
    pub flipped_vertical: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GravityPortal {
    pub inverse: bool,
    /// 2.2's green gravity modulator toggles gravity on every overlapping physics tick.
    pub toggle: bool,
    pub collision: SolidBox,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SizePortal {
    pub mini: bool,
    pub collision: SolidBox,
}
