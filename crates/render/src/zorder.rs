use std::collections::HashMap;
use std::sync::OnceLock;

/// Geometry Dash's object-layer player depth. Batch depths lower than this draw behind the
/// player and higher depths draw in front of it.
pub const PLAYER_DEPTH: i32 = 59;

fn offz() -> &'static HashMap<String, i32> {
    static MAP: OnceLock<HashMap<String, i32>> = OnceLock::new();
    MAP.get_or_init(|| {
        serde_json::from_str(include_str!("../data/zb_offz.json"))
            .expect("valid z batch offset table")
    })
}

fn exe_kind() -> &'static HashMap<String, i32> {
    static MAP: OnceLock<HashMap<String, i32>> = OnceLock::new();
    MAP.get_or_init(|| {
        serde_json::from_str(include_str!("../data/exe_sprite_kind.json"))
            .expect("valid executable sprite-kind table")
    })
}

pub fn sprite_kind(object_id: u32) -> i32 {
    exe_kind().get(&object_id.to_string()).copied().unwrap_or(0)
}

type Row = &'static [(RowLimit, i32)];

#[derive(Clone, Copy)]
enum RowLimit {
    LessThan(i32),
    Negative,
}

use RowLimit::{LessThan as Lt, Negative as Neg};

const ROW_5: Row = &[(Lt(-4), 0xd58), (Lt(-2), 0xce8), (Neg, 0xc78), (Lt(2), 0xc08), (Lt(5), 0xb98), (Lt(6), 0xaf8), (Lt(8), 0xa88), (Lt(10), 0xa18), (Lt(1_000_000_000), 0x9a8)];
const ROW_4: Row = &[(Lt(-4), 0xd60), (Lt(-2), 0xcf0), (Neg, 0xc80), (Lt(2), 0xc10), (Lt(4), 0xba0), (Lt(6), 0xb00), (Lt(8), 0xa90), (Lt(10), 0xa20), (Lt(1_000_000_000), 0x9b0)];
const ROW_1_0: Row = &[(Lt(-4), 0xda8), (Lt(-2), 0xd38), (Neg, 0xcc8), (Lt(2), 0xc58), (Lt(4), 0xbe8), (Lt(5), 0xb58), (Lt(6), 0xb48), (Lt(8), 0xad8), (Lt(10), 0xa68), (Lt(1_000_000_000), 0x9f8)];
const ROW_1_1: Row = &[(Lt(-4), 0xdb0), (Lt(-2), 0xd40), (Neg, 0xcd0), (Lt(2), 0xc60), (Lt(4), 0xbf0), (Lt(5), 0xb80), (Lt(6), 0xb50), (Lt(8), 0xae0), (Lt(10), 0xa70), (Lt(12), 0xa00), (Lt(1_000_000_000), 0x990)];
const ROW_2_0: Row = &[(Lt(-4), 0xd68), (Lt(-2), 0xcf8), (Neg, 0xc88), (Lt(2), 0xc18), (Lt(4), 0xba8), (Lt(6), 0xb08), (Lt(8), 0xa98), (Lt(10), 0xa28), (Lt(1_000_000_000), 0x9b8)];
const ROW_2_1: Row = &[(Lt(-4), 0xd70), (Lt(-2), 0xd00), (Neg, 0xc90), (Lt(2), 0xc20), (Lt(4), 0xbb0), (Lt(6), 0xb10), (Lt(8), 0xaa0), (Lt(10), 0xa30), (Lt(1_000_000_000), 0x9c0)];
const ROW_3_0: Row = &[(Lt(-4), 0xd78), (Lt(-2), 0xd08), (Neg, 0xc98), (Lt(2), 0xc28), (Lt(4), 0xbb8), (Lt(6), 0xb18), (Lt(8), 0xaa8), (Lt(10), 0xa38), (Lt(1_000_000_000), 0x9c8)];
const ROW_3_1: Row = &[(Lt(-4), 0xd80), (Lt(-2), 0xd10), (Neg, 0xca0), (Lt(2), 0xc30), (Lt(4), 0xbc0), (Lt(5), 0xb68), (Lt(6), 0xb20), (Lt(8), 0xab0), (Lt(10), 0xa40), (Lt(12), 0x9d0), (Lt(1_000_000_000), 0x978)];
const ROW_6_0: Row = &[(Lt(-4), 0xd88), (Lt(-2), 0xd18), (Neg, 0xca8), (Lt(2), 0xc38), (Lt(4), 0xbc8), (Lt(6), 0xb28), (Lt(8), 0xab8), (Lt(10), 0xa48), (Lt(1_000_000_000), 0x9d8)];
const ROW_6_1: Row = &[(Lt(-4), 0xd90), (Lt(-2), 0xd20), (Neg, 0xcb0), (Lt(2), 0xc40), (Lt(4), 0xbd0), (Lt(5), 0xb70), (Lt(6), 0xb30), (Lt(8), 0xac0), (Lt(10), 0xa50), (Lt(12), 0x9e0), (Lt(1_000_000_000), 0x980)];
const ROW_8_0: Row = &[(Lt(-4), 0xd98), (Lt(-2), 0xd28), (Neg, 0xcb8), (Lt(2), 0xc48), (Lt(4), 0xbd8), (Lt(6), 0xb38), (Lt(8), 0xac8), (Lt(10), 0xa58), (Lt(1_000_000_000), 0x9e8)];
const ROW_8_1: Row = &[(Lt(-4), 0xda0), (Lt(-2), 0xd30), (Neg, 0xcc0), (Lt(2), 0xc50), (Lt(4), 0xbe0), (Lt(5), 0xb78), (Lt(6), 0xb40), (Lt(8), 0xad0), (Lt(10), 0xa60), (Lt(12), 0x9f0), (Lt(1_000_000_000), 0x988)];
const ROW_0_0: Row = &[(Lt(-4), 0xd48), (Lt(-2), 0xcd8), (Neg, 0xc68), (Lt(2), 0xbf8), (Lt(4), 0xb88), (Lt(6), 0xae8), (Lt(8), 0xa78), (Lt(10), 0xa08), (Lt(1_000_000_000), 0x998)];
const ROW_0_1: Row = &[(Lt(-4), 0xd50), (Lt(-2), 0xce0), (Neg, 0xc70), (Lt(2), 0xc00), (Lt(4), 0xb90), (Lt(5), 0xb60), (Lt(6), 0xaf0), (Lt(8), 0xa80), (Lt(10), 0xa10), (Lt(12), 0x9a0), (Lt(1_000_000_000), 0x970)];

fn row_for(kind: i32, blend: bool) -> Row {
    if kind == 4 {
        return ROW_4;
    }
    if kind == 5 {
        return ROW_5;
    }
    match (kind, blend) {
        (1, false) => ROW_1_0,
        (1, true) => ROW_1_1,
        (2, false) => ROW_2_0,
        (2, true) => ROW_2_1,
        (3, false) => ROW_3_0,
        (3, true) => ROW_3_1,
        (6, false) => ROW_6_0,
        (6, true) => ROW_6_1,
        (8, false) => ROW_8_0,
        (8, true) => ROW_8_1,
        (_, false) => ROW_0_0,
        (_, true) => ROW_0_1,
    }
}

/// Port of the executable batch-depth table reconstructed in `gd-level-viewer`.
pub fn batch_depth(kind: i32, blend: bool, z_layer: i32) -> i32 {
    for (limit, offset_key) in row_for(kind, blend) {
        let matches = match limit {
            Lt(threshold) => z_layer < *threshold,
            Neg => z_layer < 0,
        };
        if matches {
            return offz().get(&offset_key.to_string()).copied().unwrap_or_else(|| {
                if kind == 0 {
                    0
                } else {
                    batch_depth(0, blend, z_layer)
                }
            });
        }
    }
    batch_depth(0, blend, z_layer)
}

/// Main/detail batch depths for one object. Blending the primary channel moves the main sprite
/// up one z layer when an unblended detail sprite exists, matching the executable reconstruction.
pub fn object_depths(
    object_id: u32,
    z_layer: i32,
    primary_blend: bool,
    has_detail: bool,
    detail_blend: bool,
) -> (i32, Option<i32>) {
    let kind = sprite_kind(object_id);
    let main_layer = z_layer + i32::from(primary_blend && has_detail && !detail_blend);
    (
        batch_depth(kind, primary_blend, main_layer),
        has_detail.then(|| batch_depth(kind, detail_blend, z_layer)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_block_and_pad_depths_match_batch_table() {
        assert_eq!(batch_depth(0, false, 5), 360);
        assert_eq!(batch_depth(0, false, 3), -20);
    }

    #[test]
    fn blended_primary_moves_main_above_unblended_detail() {
        let (main, detail) = object_depths(1, 3, true, true, false);
        assert_eq!(main, batch_depth(0, true, 4));
        assert_eq!(detail, Some(batch_depth(0, false, 3)));
    }
}
