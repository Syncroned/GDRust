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
}

impl SolidBox {
    pub fn from_internal_center(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            left: x - width * 0.5,
            right: x + width * 0.5,
            bottom: y - height * 0.5,
            top: y + height * 0.5,
        }
    }

    pub fn from_level_center(x: f64, level_y: f64, width: f64, height: f64) -> Self {
        Self::from_internal_center(x, level_y + 90.0, width, height)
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

pub fn player_outer_box_scaled(x: f64, y: f64, scale: f64) -> SolidBox {
    SolidBox::from_internal_center(x, y, 30.0 * scale, 30.0 * scale)
}

pub fn player_inner_box(x: f64, y: f64) -> SolidBox {
    player_inner_box_scaled(x, y, 1.0)
}

pub fn player_inner_box_scaled(x: f64, y: f64, scale: f64) -> SolidBox {
    SolidBox::from_internal_center(x, y, 9.0 * scale, 9.0 * scale)
}

/// Broad-phase indexed static object list.
///
/// Objects are inserted into every overlapping 100x100 engine-space cell. Queries return objects in
/// original insertion order so
/// narrow-phase behavior remains deterministic and equivalent to scanning the unindexed list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollisionList {
    items: Vec<SolidBox>,
    cells: std::collections::HashMap<(i32, i32), Vec<usize>>,
}

impl CollisionList {
    const CELL_SIZE: f64 = 100.0;

    fn cell_range(minimum: f64, maximum: f64) -> (i32, i32) {
        (
            (minimum / Self::CELL_SIZE).floor() as i32,
            (maximum / Self::CELL_SIZE).floor() as i32,
        )
    }

    pub fn push(&mut self, object: SolidBox) {
        let index = self.items.len();
        let (min_x, max_x) = Self::cell_range(object.left, object.right);
        let (min_y, max_y) = Self::cell_range(object.bottom, object.top);
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                self.cells.entry((x, y)).or_default().push(index);
            }
        }
        self.items.push(object);
    }

    pub fn overlapping(&self, area: SolidBox) -> Vec<SolidBox> {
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
        indices.sort_unstable();
        indices.dedup();
        indices
            .into_iter()
            .map(|index| self.items[index])
            .filter(|object| boxes_overlap(*object, area))
            .collect()
    }
}

impl<'a> IntoIterator for &'a CollisionList {
    type Item = &'a SolidBox;
    type IntoIter = std::slice::Iter<'a, SolidBox>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl std::ops::Deref for CollisionList {
    type Target = [SolidBox];

    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

pub fn boxes_overlap(a: SolidBox, b: SolidBox) -> bool {
    a.overlaps(b)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadKind {
    Yellow,
    Pink,
    Gravity,
    Red,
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
pub struct JumpRing {
    pub kind: RingKind,
    pub collision: SolidBox,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GravityPortal {
    pub inverse: bool,
    pub collision: SolidBox,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SizePortal {
    pub mini: bool,
    pub collision: SolidBox,
}
