use super::color::HsvAdjust;

use std::collections::HashMap;

use gd_level::{LevelData, LevelObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerKind {
    Move,
    Rotate,
    Scale,
    Alpha,
    Color,
    Pulse,
    AreaMove,
    AreaRotate,
    AreaScale,
    AreaFade,
    AreaTint,
    StopArea,
    CameraZoom,
    CameraOffset,
    CameraRotate,
    CameraShake,
    StaticCamera,
    EdgeCamera,
    ModeCamera,
    Gravity,
    End,
    Reset,
    TimeWarp,
    PlayerControl,
    Teleport,
    Background,
    Ground,
    MiddleGround,
    HidePlayer,
    ShowPlayer,
    OnDeath,
    Toggle,
    Spawn,
    Follow,
    FollowPlayerY,
    Stop,
    Pickup,
    Count,
    InstantCount,
    ItemEdit,
    ItemCompare,
    Time,
    TimeEvent,
    TimeControl,
    Random,
    AdvancedRandom,
    Sequence,
    TouchToggle,
    Collision,
    InstantCollision,
    PlayerTouchToggle,
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorChannelState {
    pub rgb: [f64; 3],
    pub opacity: f64,
    pub blend: bool,
    pub copy_id: i32,
    pub copy_opacity: bool,
    pub copy_hsv: Option<HsvAdjust>,
    pub hsv: Option<HsvAdjust>,
}

impl Default for ColorChannelState {
    fn default() -> Self {
        Self {
            rgb: [1.0, 1.0, 1.0],
            opacity: 1.0,
            blend: false,
            copy_id: 0,
            copy_opacity: false,
            copy_hsv: None,
            hsv: None,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaSpec {
    pub group: i32,
    pub center_group: i32,
    pub special: i32,
    pub effect_id: i32,
    pub length: f64,
    pub offset: [f64; 2],
    pub mod_front: f64,
    pub mod_back: f64,
    pub deadzone: f64,
    pub easing: i32,
    pub rate: f64,
    pub ease_outside: bool,
    pub easing_outside: i32,
    pub rate_outside: f64,
    /// 0 horizontal, 1 vertical, 2 radial.
    pub direction: i32,
    pub inwards: bool,
    pub double_arrow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AreaPayload {
    Move([f64; 2]),
    Rotate(f64),
    Scale([f64; 2]),
    Fade { from: f64, to: f64 },
    Tint {
        channel: i32,
        amount: f64,
        hsv: Option<HsvAdjust>,
        main_only: bool,
        detail_only: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaTrigger {
    pub spec: AreaSpec,
    pub payload: AreaPayload,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TriggerObject {
    pub ordinal: usize,
    pub kind: TriggerKind,
    pub x: f64,
    pub y: f64,
    pub target_group: i32,
    pub duration: f64,
    pub easing: i32,
    pub easing_rate: f64,
    pub spawn_only: bool,
    pub touch: bool,
    pub multi: bool,
    pub groups: Vec<i32>,
    pub move_delta: [f64; 2],
    pub lock_mask: u8,
    pub lock_mods: [f64; 2],
    pub move_target_mode: bool,
    pub move_direction_mode: bool,
    pub move_target_group: i32,
    pub move_center_group: i32,
    pub move_target_axis: i32,
    pub move_target_distance: f64,
    pub move_target_player: bool,
    pub follow_mods: [f64; 2],
    pub follow_player_speed: f64,
    pub follow_player_delay: f64,
    pub follow_player_max_speed: f64,
    pub rotate_degrees: f64,
    pub rotate_center_group: i32,
    pub rotate_lock: bool,
    pub scale: [f64; 2],
    pub scale_center_group: i32,
    pub opacity: f64,
    pub color_channel: i32,
    pub color_rgb: [f64; 3],
    pub color_opacity: f64,
    pub color_blend: bool,
    pub color_copy_id: i32,
    pub color_copy_opacity: bool,
    pub color_hsv: Option<HsvAdjust>,
    pub player_color: i32,
    pub pulse_is_group: bool,
    pub pulse_fade_in: f64,
    pub pulse_hold: f64,
    pub pulse_fade_out: f64,
    pub pulse_exclusive: bool,
    pub pulse_hsv: Option<HsvAdjust>,
    pub pulse_hsv_scaled: bool,
    pub pulse_main_only: bool,
    pub pulse_detail_only: bool,
    pub area: Option<AreaTrigger>,
    pub area_stop_effect_id: i32,
    pub camera_zoom: f64,
    pub camera_offset: [f64; 2],
    pub camera_rotate_degrees: f64,
    pub camera_rotate_additive: bool,
    pub shake_strength: f64,
    pub shake_interval: f64,
    pub static_center_group: i32,
    pub static_axis_mode: i32,
    pub static_exit: bool,
    pub static_follow_object: bool,
    pub static_follow_easing: f64,
    pub static_smooth_velocity: bool,
    pub static_velocity_modifier: f64,
    pub static_exit_instant: bool,
    pub edge_direction: i32,
    pub camera_free_mode: bool,
    pub camera_edit_settings: bool,
    pub camera_mode_easing: f64,
    pub camera_padding: f64,
    pub camera_disable_gridsnap: bool,
    pub gravity_multiplier: f64,
    pub end_target_group: i32,
    pub end_instant: bool,
    pub gravity_player1_key: bool,
    pub gravity_player2_key: bool,
    pub gravity_single_player_key: bool,
    pub time_mod: f64,
    pub release_jump: bool,
    pub release_platformer: bool,
    pub stop_rotation: bool,
    pub player_command: bool,
    pub control_player1_key: bool,
    pub control_player2_key: bool,
    pub teleport_preserve_entry_offset: bool,
    pub teleport_smooth_camera_ease: bool,
    pub teleport_keep_x: bool,
    pub teleport_keep_y: bool,
    pub teleport_gravity_mode: u8,
    pub environment_id: i32,
    pub activate_group: bool,
    pub spawn_delay: f64,
    pub spawn_ordered: bool,
    pub spawn_reset_remap: bool,
    pub spawn_remaps: Vec<(i32, f64)>,
    pub spawn_order: f64,
    pub stop_mode: i32,
    pub radius: f64,
    pub touch_hold: bool,
    pub touch_toggle_mode: i32,
    pub touch_player: i32,
    pub collision_block_a: i32,
    pub collision_block_b: i32,
    pub collision_exit: bool,
    pub collision_player: bool,
    pub collision_player_continuous: bool,
    pub collision_false_group: i32,
    pub item_id: i32,
    pub item_count: i32,
    pub item_target_group: i32,
    pub pickup_override: bool,
    pub pickup_method: i32,
    pub pickup_modifier: f64,
    pub compare_mode: i32,
    pub item_type1: i32,
    pub item_type2: i32,
    pub item_target_type: i32,
    pub item_id2: i32,
    pub assign_operator: i32,
    pub item_operator: i32,
    pub item_mod_operator: i32,
    pub item_mod_value: f64,
    pub item_second_mod_value: f64,
    pub item_round1: i32,
    pub item_round2: i32,
    pub item_abs1: i32,
    pub item_abs2: i32,
    pub compare_tolerance: f64,
    pub timer_start: f64,
    pub timer_stop: f64,
    pub timer_stop_enabled: bool,
    pub timer_mod: f64,
    pub timer_start_paused: bool,
    pub timer_dont_override: bool,
    pub timer_control_start: bool,
    pub random_pairs: Vec<(i32, f64)>,
    pub sequence_pairs: Vec<(i32, f64)>,
    pub sequence_mode: i32,
    pub sequence_min_interval: f64,
    pub sequence_reset_interval: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AreaTintValue {
    Rgb { channel: i32, strength: f64 },
    Hsv(HsvAdjust),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaTintState {
    pub value: AreaTintValue,
    pub main_only: bool,
    pub detail_only: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneObject {
    pub ordinal: usize,
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub groups: Vec<i32>,
    pub group_parent: bool,
    pub move_offset: [f64; 2],
    pub rotation_offset: f64,
    pub rotation_center: [f64; 2],
    pub rotation_locked: bool,
    pub scale_multiplier: [f64; 2],
    pub scale_center: [f64; 2],
    pub opacity: f64,
    pub active: bool,
    pub area_move: [f64; 2],
    pub area_rotation: f64,
    pub area_scale: [f64; 2],
    pub area_opacity: f64,
    pub area_tints: Vec<AreaTintState>,
    pub base_scale: [f64; 2],
    pub collision_block_id: i32,
}

impl SceneObject {
    /// Dynamic center position after move, scale and rotate triggers.
    ///
    /// Scale and rotate triggers orbit object centers around their configured center object.
    /// Positive Geometry Dash rotation is clockwise in the y-up playfield.
    pub fn transformed_position(&self) -> [f64; 2] {
        let mut x = self.x + self.move_offset[0] + self.area_move[0];
        let mut y = self.y + self.move_offset[1] + self.area_move[1];
        let scale = [
            self.scale_multiplier[0] * self.area_scale[0],
            self.scale_multiplier[1] * self.area_scale[1],
        ];
        if scale != [1.0, 1.0] {
            x = self.scale_center[0] + (x - self.scale_center[0]) * scale[0];
            y = self.scale_center[1] + (y - self.scale_center[1]) * scale[1];
        }
        let rotation = self.rotation_offset + self.area_rotation;
        if rotation != 0.0 {
            let angle = -rotation.to_radians();
            let (sin, cos) = angle.sin_cos();
            let dx = x - self.rotation_center[0];
            let dy = y - self.rotation_center[1];
            x = self.rotation_center[0] + dx * cos - dy * sin;
            y = self.rotation_center[1] + dx * sin + dy * cos;
        }
        [x, y]
    }

    pub fn visual_rotation_offset(&self) -> f64 {
        if self.rotation_locked {
            0.0
        } else {
            self.rotation_offset + self.area_rotation
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TriggerScene {
    pub objects: Vec<SceneObject>,
    pub triggers: Vec<TriggerObject>,
    pub color_channels: HashMap<i32, ColorChannelState>,
    pub group_objects: HashMap<i32, Vec<usize>>,
    pub collision_trigger_indices: Vec<usize>,
    pub touch_trigger_indices: Vec<usize>,
    pub spawn_group_triggers: HashMap<i32, Vec<usize>>,
}

pub fn numeric_property(object: &LevelObject, key: &str) -> Option<f64> {
    object.get(key).and_then(|value| value.parse().ok())
}

pub fn bool_property(object: &LevelObject, key: &str) -> bool {
    object.get(key) == Some("1")
}

pub fn groups(object: &LevelObject) -> Vec<i32> {
    let mut out = Vec::new();
    for key in ["57", "64", "67"] {
        if let Some(value) = object.get(key) {
            out.extend(value.split('.').filter_map(|part| part.trim().parse::<i32>().ok()));
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn parse_number_pairs(raw: Option<&str>) -> Vec<(i32, f64)> {
    let values: Vec<f64> = raw
        .unwrap_or("")
        .split('.')
        .filter_map(|part| part.parse::<f64>().ok())
        .collect();
    let mut out = Vec::with_capacity(values.len() / 2);
    for index in (0..values.len().saturating_sub(1)).step_by(2) {
        out.push((values[index] as i32, values[index + 1]));
    }
    out
}

fn trigger_kind(id: i32) -> Option<TriggerKind> {
    match id {
        901 => Some(TriggerKind::Move),
        1346 => Some(TriggerKind::Rotate),
        2067 => Some(TriggerKind::Scale),
        1007 => Some(TriggerKind::Alpha),
        899 => Some(TriggerKind::Color),
        29 | 30 | 31 | 32 => Some(TriggerKind::Color),
        1006 => Some(TriggerKind::Pulse),
        3006 => Some(TriggerKind::AreaMove),
        3007 => Some(TriggerKind::AreaRotate),
        3008 => Some(TriggerKind::AreaScale),
        3009 => Some(TriggerKind::AreaFade),
        3010 => Some(TriggerKind::AreaTint),
        3024 => Some(TriggerKind::StopArea),
        1913 => Some(TriggerKind::CameraZoom),
        1916 => Some(TriggerKind::CameraOffset),
        2015 => Some(TriggerKind::CameraRotate),
        1520 => Some(TriggerKind::CameraShake),
        1914 => Some(TriggerKind::StaticCamera),
        2062 => Some(TriggerKind::EdgeCamera),
        2925 => Some(TriggerKind::ModeCamera),
        2066 => Some(TriggerKind::Gravity),
        3600 => Some(TriggerKind::End),
        3618 => Some(TriggerKind::Reset),
        1935 => Some(TriggerKind::TimeWarp),
        1932 => Some(TriggerKind::PlayerControl),
        3022 => Some(TriggerKind::Teleport),
        3029 => Some(TriggerKind::Background),
        3030 => Some(TriggerKind::Ground),
        3031 => Some(TriggerKind::MiddleGround),
        1612 => Some(TriggerKind::HidePlayer),
        1613 => Some(TriggerKind::ShowPlayer),
        1812 => Some(TriggerKind::OnDeath),
        1049 => Some(TriggerKind::Toggle),
        1347 => Some(TriggerKind::Follow),
        1814 => Some(TriggerKind::FollowPlayerY),
        1817 => Some(TriggerKind::Pickup),
        1611 => Some(TriggerKind::Count),
        1616 => Some(TriggerKind::Stop),
        1811 => Some(TriggerKind::InstantCount),
        3619 => Some(TriggerKind::ItemEdit),
        3620 => Some(TriggerKind::ItemCompare),
        3614 => Some(TriggerKind::Time),
        3615 => Some(TriggerKind::TimeEvent),
        3616 | 3617 => Some(TriggerKind::TimeControl),
        1912 => Some(TriggerKind::Random),
        2068 => Some(TriggerKind::AdvancedRandom),
        3607 => Some(TriggerKind::Sequence),
        1268 => Some(TriggerKind::Spawn),
        1595 => Some(TriggerKind::TouchToggle),
        1815 => Some(TriggerKind::Collision),
        3609 => Some(TriggerKind::InstantCollision),
        3643 => Some(TriggerKind::PlayerTouchToggle),
        _ => None,
    }
}

fn area_spec(object: &LevelObject) -> AreaSpec {
    AreaSpec {
        group: numeric_property(object, "51").unwrap_or(0.0) as i32,
        center_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
        special: numeric_property(object, "538").unwrap_or(0.0) as i32,
        effect_id: numeric_property(object, "225").unwrap_or(0.0) as i32,
        length: numeric_property(object, "222").unwrap_or(0.0),
        offset: [
            numeric_property(object, "220").unwrap_or(0.0),
            numeric_property(object, "252").unwrap_or(0.0),
        ],
        mod_front: numeric_property(object, "263").unwrap_or(1.0),
        mod_back: numeric_property(object, "264").unwrap_or(1.0),
        deadzone: numeric_property(object, "282").unwrap_or(0.0),
        easing: numeric_property(object, "242").unwrap_or(0.0) as i32,
        rate: numeric_property(object, "243").unwrap_or(0.0),
        ease_outside: bool_property(object, "261"),
        easing_outside: numeric_property(object, "248").unwrap_or(0.0) as i32,
        rate_outside: numeric_property(object, "249").unwrap_or(0.0),
        direction: match numeric_property(object, "262").unwrap_or(0.0) as i32 {
            1 => 0,
            2 => 1,
            _ => 2,
        },
        inwards: bool_property(object, "276"),
        double_arrow: bool_property(object, "283"),
    }
}

fn area_trigger(object: &LevelObject) -> Option<AreaTrigger> {
    let spec = area_spec(object);
    let payload = match object.id()? {
        3006 => {
            let delta = if bool_property(object, "241") {
                [
                    numeric_property(object, "237").unwrap_or(0.0),
                    numeric_property(object, "239").unwrap_or(0.0),
                ]
            } else {
                let angle = numeric_property(object, "231").unwrap_or(0.0).to_radians();
                let distance = numeric_property(object, "218").unwrap_or(0.0);
                [distance * angle.sin(), distance * angle.cos()]
            };
            AreaPayload::Move(delta)
        }
        3007 => AreaPayload::Rotate(numeric_property(object, "270").unwrap_or(0.0)),
        3008 => AreaPayload::Scale([
            numeric_property(object, "233").unwrap_or(1.0),
            numeric_property(object, "235").unwrap_or(1.0),
        ]),
        3009 => AreaPayload::Fade {
            from: numeric_property(object, "286").unwrap_or(1.0),
            to: numeric_property(object, "275").unwrap_or(1.0),
        },
        3010 => AreaPayload::Tint {
            channel: numeric_property(object, "260").unwrap_or(0.0) as i32,
            amount: numeric_property(object, "265").unwrap_or(1.0),
            hsv: if bool_property(object, "278") {
                object.get("49").and_then(HsvAdjust::parse)
            } else {
                None
            },
            main_only: bool_property(object, "65"),
            detail_only: bool_property(object, "66"),
        },
        _ => return None,
    };
    Some(AreaTrigger { spec, payload })
}

impl TriggerScene {
    pub fn from_level(level: &LevelData) -> Self {
        let mut color_channels = HashMap::new();
        if let Some(encoded) = level
            .header
            .fields
            .iter()
            .find(|field| field.key == "kS38")
            .map(|field| field.value.as_str())
        {
            for entry in encoded.split('|').filter(|entry| !entry.is_empty()) {
                let mut state = ColorChannelState::default();
                let mut channel = None;
                let parts: Vec<&str> = entry.split('_').collect();
                for [key, value] in parts.as_chunks::<2>().0 {
                    match *key {
                        "1" => state.rgb[0] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "2" => state.rgb[1] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "3" => state.rgb[2] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "5" => state.blend = *value == "1",
                        "6" => channel = value.parse::<i32>().ok(),
                        "7" => state.opacity = value.parse().unwrap_or(1.0),
                        "9" => state.copy_id = value.parse().unwrap_or(0),
                        "10" => state.copy_hsv = HsvAdjust::parse(value),
                        "17" => state.copy_opacity = *value == "1",
                        _ => {}
                    }
                }
                if let Some(channel) = channel {
                    color_channels.insert(channel, state);
                }
            }
        }
        // Legacy pre-2.0 headers carry colors as individual kS29..kS38 entries
        // rather than the packed kS38 color-channel string. The mapping follows
        // the original loading code: bg, ground, line, object channels 1/2/3,
        // then player colors and misc channels.
        if color_channels.is_empty() {
            // Decompilation-exact mapping (LevelSettingsObject::objectFromDict):
            // kS29-kS31 -> 1000-1002, kS32 -> 1004 (object channel, NOT 1),
            // kS33-kS36 -> 1-4, kS37 -> 1003. The line channel 1002 has blending
            // forced on after parsing.
            const LEGACY_COLOR_KEYS: &[(&str, i32)] = &[
                ("kS29", 1000),
                ("kS30", 1001),
                ("kS31", 1002),
                ("kS32", 1004),
                ("kS33", 1),
                ("kS34", 2),
                ("kS35", 3),
                ("kS36", 4),
                ("kS37", 1003),
            ];
            for (key, channel) in LEGACY_COLOR_KEYS {
                let Some(field) = level.header.fields.iter().find(|field| field.key == *key)
                else {
                    continue;
                };
                let mut state = ColorChannelState::default();
                let parts: Vec<&str> = field.value.split('_').collect();
                for [part_key, value] in parts.as_chunks::<2>().0 {
                    match *part_key {
                        "1" => state.rgb[0] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "2" => state.rgb[1] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "3" => state.rgb[2] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "5" => state.blend = *value == "1",
                        "7" => state.opacity = value.parse().unwrap_or(1.0),
                        _ => {}
                    }
                }
                if *channel == 1002 {
                    state.blend = true;
                }
                color_channels.insert(*channel, state);
            }
        }
        let mut objects = Vec::with_capacity(level.objects.len());
        let mut triggers = Vec::new();
        for object in &level.objects {
            let id = object.id().unwrap_or(-1);
            let x = numeric_property(object, "2").unwrap_or(0.0);
            let y = numeric_property(object, "3").unwrap_or(0.0);
            let object_groups = groups(object);
            objects.push(SceneObject {
                ordinal: object.ordinal,
                id,
                x,
                y,
                groups: object_groups.clone(),
                group_parent: bool_property(object, "34"),
                move_offset: [0.0, 0.0],
                rotation_offset: 0.0,
                rotation_center: [x, y],
                rotation_locked: false,
                scale_multiplier: [1.0, 1.0],
                scale_center: [x, y],
                opacity: 1.0,
                active: true,
                area_move: [0.0, 0.0],
                area_rotation: 0.0,
                area_scale: [1.0, 1.0],
                area_opacity: 1.0,
                area_tints: Vec::new(),
                base_scale: [
                    numeric_property(object, "128").unwrap_or(1.0)
                        * numeric_property(object, "32").unwrap_or(1.0),
                    numeric_property(object, "129").unwrap_or(1.0)
                        * numeric_property(object, "32").unwrap_or(1.0),
                ],
                collision_block_id: if id == 1816 {
                    numeric_property(object, "80").unwrap_or(0.0) as i32
                } else {
                    0
                },
            });
            if let Some(kind) = trigger_kind(id) {
                triggers.push(TriggerObject {
                    ordinal: object.ordinal,
                    kind,
                    x,
                    y,
                    target_group: numeric_property(object, "51").unwrap_or(0.0) as i32,
                    duration: numeric_property(object, "10").unwrap_or(0.0),
                    easing: numeric_property(object, "30").unwrap_or(0.0) as i32,
                    easing_rate: numeric_property(object, "85").unwrap_or(0.0),
                    spawn_only: bool_property(object, "62"),
                    touch: bool_property(object, "11"),
                    multi: bool_property(object, "87") || bool_property(object, "104"),
                    groups: object_groups,
                    move_delta: [
                        numeric_property(object, "28").unwrap_or(0.0),
                        numeric_property(object, "29").unwrap_or(0.0),
                    ],
                    lock_mask: (u8::from(bool_property(object, "58")))
                        | (u8::from(bool_property(object, "59")) << 1)
                        | (u8::from(bool_property(object, "141")) << 2)
                        | (u8::from(bool_property(object, "142")) << 3),
                    lock_mods: [
                        match numeric_property(object, "143").unwrap_or(0.0) {
                            0.0 => 1.0,
                            value => value,
                        },
                        match numeric_property(object, "144").unwrap_or(0.0) {
                            0.0 => 1.0,
                            value => value,
                        },
                    ],
                    move_target_mode: bool_property(object, "100"),
                    move_direction_mode: bool_property(object, "394"),
                    move_target_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
                    move_center_group: numeric_property(object, "395").unwrap_or(0.0) as i32,
                    move_target_axis: numeric_property(object, "101").unwrap_or(0.0) as i32,
                    move_target_distance: numeric_property(object, "396").unwrap_or(0.0),
                    move_target_player: bool_property(object, "138") || bool_property(object, "200"),
                    follow_mods: [
                        numeric_property(object, "72").unwrap_or(1.0),
                        numeric_property(object, "73").unwrap_or(1.0),
                    ],
                    follow_player_speed: numeric_property(object, "90").unwrap_or(1.0),
                    follow_player_delay: numeric_property(object, "91").unwrap_or(0.0),
                    follow_player_max_speed: numeric_property(object, "105").unwrap_or(0.0),
                    rotate_degrees: numeric_property(object, "68").unwrap_or(0.0)
                        + numeric_property(object, "69").unwrap_or(0.0) * 360.0,
                    rotate_center_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
                    rotate_lock: bool_property(object, "70"),
                    scale: [
                        numeric_property(object, "150")
                            .map(|value| {
                                if bool_property(object, "153") && value != 0.0 {
                                    1.0 / value
                                } else {
                                    value
                                }
                            })
                            .unwrap_or(1.0),
                        numeric_property(object, "151")
                            .map(|value| {
                                if bool_property(object, "154") && value != 0.0 {
                                    1.0 / value
                                } else {
                                    value
                                }
                            })
                            .unwrap_or(1.0),
                    ],
                    scale_center_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
                    opacity: numeric_property(object, "35").unwrap_or(1.0),
                    color_channel: match id {
                        // Legacy color triggers (ids 29-32) target fixed channels
                        // instead of carrying a channel property: background,
                        // ground, line and object color respectively.
                        29 => 1000,
                        30 => 1001,
                        31 => 1002,
                        32 => 1004,
                        _ => numeric_property(object, "23")
                            .unwrap_or(1.0)
                            .max(1.0) as i32,
                    },
                    color_rgb: [
                        numeric_property(object, "7").unwrap_or(255.0) / 255.0,
                        numeric_property(object, "8").unwrap_or(255.0) / 255.0,
                        numeric_property(object, "9").unwrap_or(255.0) / 255.0,
                    ],
                    color_opacity: if numeric_property(object, "36").unwrap_or(0.0) > 0.0 {
                        numeric_property(object, "35").unwrap_or(0.0)
                    } else {
                        1.0
                    },
                    color_blend: bool_property(object, "17")
                        || (matches!(id, 29 | 30 | 31 | 32) && bool_property(object, "11")),
                    color_copy_id: numeric_property(object, "50").unwrap_or(0.0) as i32,
                    color_copy_opacity: bool_property(object, "60"),
                    color_hsv: object.get("49").and_then(HsvAdjust::parse),
                    player_color: if bool_property(object, "15") {
                        1
                    } else if bool_property(object, "16") {
                        2
                    } else {
                        0
                    },
                    pulse_is_group: bool_property(object, "52"),
                    pulse_fade_in: numeric_property(object, "45").unwrap_or(0.0),
                    pulse_hold: numeric_property(object, "46").unwrap_or(0.0),
                    pulse_fade_out: numeric_property(object, "47").unwrap_or(0.0),
                    pulse_exclusive: bool_property(object, "86"),
                    pulse_hsv: if bool_property(object, "48") {
                        object.get("49").and_then(HsvAdjust::parse)
                    } else {
                        None
                    },
                    pulse_hsv_scaled: numeric_property(object, "210")
                        .map(|value| value != 0.0)
                        .unwrap_or(true),
                    pulse_main_only: bool_property(object, "65"),
                    pulse_detail_only: bool_property(object, "66"),
                    area: area_trigger(object),
                    area_stop_effect_id: numeric_property(object, "225").unwrap_or(0.0) as i32,
                    camera_zoom: numeric_property(object, "371")
                        .map(|zoom| if zoom <= 0.0 { 1.0 } else { zoom.clamp(0.4, 3.0) })
                        .unwrap_or(1.0),
                    camera_offset: [
                        numeric_property(object, "28").unwrap_or(0.0),
                        numeric_property(object, "29").unwrap_or(0.0),
                    ],
                    camera_rotate_degrees: numeric_property(object, "68").unwrap_or(0.0),
                    camera_rotate_additive: bool_property(object, "70"),
                    shake_strength: numeric_property(object, "75").unwrap_or(0.0),
                    shake_interval: numeric_property(object, "84").unwrap_or(0.0),
            static_center_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
            static_axis_mode: numeric_property(object, "101").unwrap_or(0.0) as i32,
            static_exit: bool_property(object, "110"),
            static_follow_object: bool_property(object, "212"),
            static_follow_easing: numeric_property(object, "213").unwrap_or(0.0),
            static_smooth_velocity: bool_property(object, "453"),
            static_velocity_modifier: numeric_property(object, "454").unwrap_or(0.0),
            static_exit_instant: bool_property(object, "465"),
            edge_direction: numeric_property(object, "164").unwrap_or(0.0) as i32,
            camera_free_mode: bool_property(object, "111"),
            camera_edit_settings: bool_property(object, "112"),
            camera_mode_easing: numeric_property(object, "113").unwrap_or(10.0),
            camera_padding: numeric_property(object, "114").unwrap_or(0.5),
            camera_disable_gridsnap: bool_property(object, "370"),
                    end_target_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
            end_instant: bool_property(object, "487"),
            gravity_multiplier: numeric_property(object, "148")
                        .filter(|value| *value > 0.1)
                        .unwrap_or(0.1)
                        .min(2.0),
                    gravity_player1_key: bool_property(object, "138"),
                    gravity_player2_key: bool_property(object, "200"),
                    gravity_single_player_key: bool_property(object, "201"),
            time_mod: numeric_property(object, "120").unwrap_or(1.0),
            release_jump: numeric_property(object, "540").unwrap_or(0.0) != 0.0,
            release_platformer: numeric_property(object, "541").unwrap_or(0.0) != 0.0,
            stop_rotation: numeric_property(object, "542").unwrap_or(0.0) != 0.0,
            player_command: numeric_property(object, "543").unwrap_or(0.0) != 0.0,
            control_player1_key: bool_property(object, "138"),
            control_player2_key: bool_property(object, "200"),
            teleport_preserve_entry_offset: bool_property(object, "351"),
            teleport_smooth_camera_ease: bool_property(object, "55"),
            teleport_keep_x: bool_property(object, "352"),
            teleport_keep_y: bool_property(object, "353"),
            teleport_gravity_mode: numeric_property(object, "354").unwrap_or(0.0) as u8,
            environment_id: numeric_property(object, "533").unwrap_or(0.0) as i32,
                    activate_group: bool_property(object, "56"),
                    spawn_delay: numeric_property(object, "63").unwrap_or(0.0),
                    spawn_ordered: bool_property(object, "441"),
                    spawn_reset_remap: bool_property(object, "581"),
                    spawn_remaps: parse_number_pairs(object.get("442")),
                    spawn_order: numeric_property(object, "115").unwrap_or(0.0),
                    stop_mode: numeric_property(object, "580").unwrap_or(0.0) as i32,
                    radius: 15.0
                        * numeric_property(object, "32").unwrap_or(1.0).abs()
                            .max(numeric_property(object, "128").unwrap_or(1.0).abs())
                            .max(numeric_property(object, "129").unwrap_or(1.0).abs())
                            .max(0.01),
                    touch_hold: bool_property(object, "81"),
                    touch_toggle_mode: numeric_property(object, "82").unwrap_or(0.0) as i32,
                    touch_player: numeric_property(object, "198").unwrap_or(0.0) as i32,
                    collision_block_a: numeric_property(object, "80").unwrap_or(0.0) as i32,
                    collision_block_b: numeric_property(object, "95").unwrap_or(0.0) as i32,
                    collision_exit: bool_property(object, "93"),
                    collision_player: bool_property(object, "138")
                        || bool_property(object, "200"),
                    collision_player_continuous: bool_property(object, "201"),
                    collision_false_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
                    item_id: numeric_property(object, "80").unwrap_or(0.0) as i32,
                    item_count: numeric_property(object, "77").unwrap_or(0.0) as i32,
                    item_target_group: numeric_property(object, "51").unwrap_or(0.0) as i32,
                    pickup_override: bool_property(object, "139"),
                    pickup_method: numeric_property(object, "88").unwrap_or(0.0) as i32,
                    pickup_modifier: numeric_property(object, "449").unwrap_or(1.0),
                    compare_mode: numeric_property(object, "88").unwrap_or(0.0) as i32,
                    item_type1: numeric_property(object, "476").unwrap_or(1.0) as i32,
                    item_type2: numeric_property(object, "477").unwrap_or(1.0) as i32,
                    item_target_type: numeric_property(object, "478").unwrap_or(1.0) as i32,
                    item_id2: numeric_property(object, "95").unwrap_or(0.0) as i32,
                    assign_operator: numeric_property(object, "480")
                        .unwrap_or(if object.id() == Some(3620) { 3.0 } else { 0.0 })
                        as i32,
                    item_operator: numeric_property(object, "481").unwrap_or(1.0) as i32,
                    item_mod_operator: numeric_property(object, "482")
                        .unwrap_or(if object.id() == Some(3620) { 0.0 } else { 3.0 })
                        as i32,
                    item_mod_value: numeric_property(object, "479").unwrap_or(1.0),
                    item_second_mod_value: numeric_property(object, "483").unwrap_or(1.0),
                    item_round1: numeric_property(object, "485").unwrap_or(0.0) as i32,
                    item_round2: numeric_property(object, "486").unwrap_or(0.0) as i32,
                    item_abs1: numeric_property(object, "578").unwrap_or(0.0) as i32,
                    item_abs2: numeric_property(object, "579").unwrap_or(0.0) as i32,
                    compare_tolerance: numeric_property(object, "484").unwrap_or(0.0),
                    timer_start: numeric_property(object, "467").unwrap_or(0.0),
                    timer_stop: numeric_property(object, "473").unwrap_or(0.0),
                    timer_stop_enabled: bool_property(object, "474"),
                    timer_mod: numeric_property(object, "470").unwrap_or(1.0),
                    timer_start_paused: bool_property(object, "471"),
                    timer_dont_override: bool_property(object, "468"),
                    timer_control_start: bool_property(object, "472"),
                    random_pairs: parse_number_pairs(object.get("152")),
                    sequence_pairs: parse_number_pairs(object.get("435")),
                    sequence_mode: numeric_property(object, "436").unwrap_or(0.0) as i32,
                    sequence_min_interval: numeric_property(object, "437").unwrap_or(0.0),
                    sequence_reset_interval: numeric_property(object, "438").unwrap_or(0.0),
                });
            }
        }
        triggers.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.ordinal.cmp(&b.ordinal)));
        let mut group_objects: HashMap<i32, Vec<usize>> = HashMap::new();
        for (index, object) in objects.iter().enumerate() {
            for group in &object.groups {
                group_objects.entry(*group).or_default().push(index);
            }
        }
        let mut collision_trigger_indices = Vec::new();
        let mut touch_trigger_indices = Vec::new();
        let mut spawn_group_triggers: HashMap<i32, Vec<usize>> = HashMap::new();
        for (index, trigger) in triggers.iter().enumerate() {
            if matches!(
                trigger.kind,
                TriggerKind::Collision | TriggerKind::InstantCollision | TriggerKind::PlayerTouchToggle
            ) {
                collision_trigger_indices.push(index);
            }
            if trigger.touch {
                touch_trigger_indices.push(index);
            }
            if trigger.spawn_only {
                for group in &trigger.groups {
                    spawn_group_triggers.entry(*group).or_default().push(index);
                }
            }
        }
        Self {
            objects,
            triggers,
            color_channels,
            group_objects,
            collision_trigger_indices,
            touch_trigger_indices,
            spawn_group_triggers,
        }
    }
}
