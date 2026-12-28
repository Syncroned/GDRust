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
