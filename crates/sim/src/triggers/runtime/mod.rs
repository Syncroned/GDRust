use std::collections::{HashMap, HashSet};

use super::easing::ease;
use crate::CameraState;
use super::color::{transform_color, HsvAdjust};
use super::scene::{
    AreaPayload, AreaSpec, AreaTrigger, ColorChannelState, TriggerKind, TriggerObject,
    TriggerScene,
};

#[derive(Debug, Clone, PartialEq)]
enum TweenKind {
    Move { delta: [f64; 2] },
    TargetMove {
        target_group: i32,
        center_group: i32,
        target_player: bool,
        direction: bool,
        distance: f64,
        axis: i32,
    },
    Rotate { degrees: f64 },
    Scale { scale: [f64; 2] },
    Alpha { group: i32, from: f64, to: f64 },
    Color {
        channel: i32,
        from: [f64; 4],
        to: [f64; 4],
    },
    Lock { mask: u8, mods: [f64; 2] },
    Follow { target_group: i32, mods: [f64; 2] },
    FollowPlayerY { factor: f64, delay: f64 },
}

#[derive(Debug, Clone, PartialEq)]
struct TweenTarget {
    index: usize,
    last_progress: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Tween {
    owner_groups: Vec<i32>,
    paused: bool,
    elapsed: f64,
    auxiliary: [f64; 2],
    duration: f64,
    easing: i32,
    easing_rate: f64,
    targets: Vec<TweenTarget>,
    kind: TweenKind,
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaEffect {
    pub spec: AreaSpec,
    pub payload: AreaPayload,
}

impl From<AreaTrigger> for AreaEffect {
    fn from(value: AreaTrigger) -> Self {
        Self {
            spec: value.spec,
            payload: value.payload,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraTransform {
    pub zoom: f64,
    pub offset: [f64; 2],
    pub rotation_degrees: f64,
}

impl Default for CameraTransform {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            offset: [0.0, 0.0],
            rotation_degrees: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum CameraTweenKind {
    Zoom,
    Offset,
    Rotate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct CameraTween {
    elapsed: f64,
    duration: f64,
    easing: i32,
    easing_rate: f64,
    from: [f64; 2],
    to: [f64; 2],
    kind: CameraTweenKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PulseEffect {
    pub target: i32,
    pub is_group: bool,
    pub rgb: [f64; 3],
    pub hsv: Option<HsvAdjust>,
    pub hsv_scaled: bool,
    pub main_only: bool,
    pub detail_only: bool,
    pub elapsed: f64,
    pub fade_in: f64,
    pub hold: f64,
    pub fade_out: f64,
}

impl PulseEffect {
    pub fn progress(&self) -> f64 {
        if self.elapsed < self.fade_in {
            if self.fade_in > 0.0 {
                self.elapsed / self.fade_in
            } else {
                1.0
            }
        } else if self.elapsed < self.fade_in + self.hold {
            1.0
        } else {
            (1.0 - (self.elapsed - self.fade_in - self.hold) / self.fade_out.max(0.0001))
                .max(0.0)
        }
    }

    pub fn alive(&self) -> bool {
        self.elapsed < self.fade_in + self.hold + self.fade_out
    }
}

pub(crate) fn scaled_hsv_adjust(adjust: HsvAdjust, progress: f64) -> HsvAdjust {
    HsvAdjust {
        h: adjust.h * progress,
        s: if adjust.s_abs {
            adjust.s * progress
        } else {
            1.0 + (adjust.s - 1.0) * progress
        },
        v: if adjust.v_abs {
            adjust.v * progress
        } else {
            1.0 + (adjust.v - 1.0) * progress
        },
        s_abs: adjust.s_abs,
        v_abs: adjust.v_abs,
    }
}

/// Trigger execution state for a static level scene.
///
/// This is the initial execution foundation, not yet the complete 2.2 trigger system:
/// crossing, touch, spawn delay, group disabling, move/rotate/scale/alpha/color tweens,
/// pulse envelopes and GD's easing table are represented, while camera/screen-anchor references, tint application and gameplay-coupled
/// triggers remain separate work.
#[derive(Debug, Clone, PartialEq)]
pub struct TimerState {
    pub base: f64,
    pub started_at: f64,
    pub modifier: f64,
    pub running: bool,
    pub stop: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
struct TimerEvent {
    at: f64,
    group: i32,
}

#[derive(Debug, Clone, PartialEq)]
struct CountWatcher {
    item: i32,
    target: i32,
    group: i32,
    activate_group: bool,
    multi: bool,
    done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TeleportEvent {
    pub source_x: f64,
    pub source_y: f64,
    pub target_x: Option<f64>,
    pub target_y: Option<f64>,
    pub preserve_entry_offset: bool,
    pub keep_x: bool,
    pub keep_y: bool,
    pub gravity_mode: u8,
    pub smooth_camera_ease: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct StaticCamera {
    target_ordinal: usize,
    target_position: [f64; 2],
    from: [f64; 2],
    elapsed: f64,
    duration: f64,
    easing: i32,
    easing_rate: f64,
    control_x: bool,
    control_y: bool,
    follow_object: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct CameraShake {
    elapsed: f64,
    duration: f64,
    strength: f64,
    interval: f64,
    since_noise: f64,
    noise_index: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerControlEvent {
    pub release_jump: bool,
    pub release_platformer: bool,
    pub stop_rotation: bool,
    pub player_command: bool,
    pub affect_primary: bool,
    pub affect_secondary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GravityEvent {
    pub multiplier: f64,
    pub affect_primary: bool,
    pub affect_secondary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndEvent {
    pub x: f64,
    pub y: f64,
    pub target_group: i32,
    pub spawn_group: i32,
    pub instant: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TriggerRuntime {
    pub scene: TriggerScene,
    pub group_opacity: HashMap<i32, f64>,
    fired: Vec<bool>,
    touch_toggle_state: Vec<bool>,
    touch_input_held: bool,
    collision_inside: Vec<bool>,
    disabled_groups: HashSet<i32>,
    spawn_queue: Vec<(f64, i32, HashMap<i32, i32>, bool)>,
    tweens: Vec<Tween>,
    camera_tweens: Vec<CameraTween>,
    shake: Option<CameraShake>,
    static_camera: Option<StaticCamera>,
    camera_edge_groups: [i32; 4],
    camera_rotation_target: f64,
    pub camera_transform: CameraTransform,
    pub camera_shake_offset: [f64; 2],
    pub static_camera_center: Option<[f64; 2]>,
    pub camera_free_mode: bool,
    pub camera_disable_gridsnap: bool,
    pub camera_mode_easing: f64,
    pub camera_mode_padding: f64,
    pub background_id: i32,
    pub ground_id: i32,
    pub middleground_id: i32,
    pub player_visible: bool,
    death_actions: Vec<(i32, bool, Vec<i32>)>,
    pub gravity_events: Vec<GravityEvent>,
    pub end_events: Vec<EndEvent>,
    pub reset_events: Vec<i32>,
    pub time_warp_events: Vec<f64>,
    pub player_control_events: Vec<PlayerControlEvent>,
    pub teleport_events: Vec<TeleportEvent>,
    pub pulses: Vec<PulseEffect>,
    pub areas: Vec<AreaEffect>,
    pub items: HashMap<i32, i64>,
    pub timers: HashMap<i32, TimerState>,
    count_watchers: Vec<CountWatcher>,
    timer_events: Vec<TimerEvent>,
    random_state: u64,
    teleport_rand_state: u32,
    sequence_positions: HashMap<usize, (usize, f64)>,
    next_crossing: usize,
    pub time: f64,
    pub player_x: f64,
    pub player_y: f64,
    camera_x: f64,
    camera_y: f64,
    camera_half_width: f64,
    camera_half_height: f64,
    viewport_width: f64,
    viewport_height: f64,
    previous_camera_x: f64,
    previous_camera_y: f64,
    scene_dirty: bool,
    collision_candidates: HashSet<usize>,
    effect_candidate_ordinals: Vec<usize>,
    effect_candidate_lookup: Vec<bool>,
    collision_relevant_lookup: Vec<bool>,
    effect_candidates_dirty: bool,
    collision_candidate_scratch: Vec<usize>,
    area_state_applied: bool,
    area_affected_indices: Vec<usize>,
}

impl TriggerRuntime {
    pub fn new(scene: TriggerScene) -> Self {
        let fired = vec![false; scene.triggers.len()];
        let touch_toggle_state = vec![true; scene.triggers.len()];
        let collision_inside = vec![false; scene.triggers.len()];
        Self {
            scene,
            group_opacity: HashMap::new(),
            fired,
            touch_toggle_state,
            touch_input_held: false,
            collision_inside,
            disabled_groups: HashSet::new(),
            spawn_queue: Vec::new(),
            tweens: Vec::new(),
            camera_tweens: Vec::new(),
            shake: None,
            static_camera: None,
            camera_edge_groups: [0; 4],
            camera_rotation_target: 0.0,
            camera_transform: CameraTransform::default(),
            camera_shake_offset: [0.0, 0.0],
            static_camera_center: None,
            camera_free_mode: false,
            camera_disable_gridsnap: false,
            camera_mode_easing: 10.0,
            camera_mode_padding: 0.5,
            background_id: 0,
            ground_id: 0,
            middleground_id: 0,
            player_visible: true,
            death_actions: Vec::new(),
            gravity_events: Vec::new(),
            end_events: Vec::new(),
            reset_events: Vec::new(),
            time_warp_events: Vec::new(),
            player_control_events: Vec::new(),
            teleport_events: Vec::new(),
            pulses: Vec::new(),
            areas: Vec::new(),
            items: HashMap::new(),
            timers: HashMap::new(),
            count_watchers: Vec::new(),
            timer_events: Vec::new(),
            random_state: 0x2e22_4744_5255_5354,
            teleport_rand_state: crate::teleport_rand::initial_teleport_rand_state(),
            sequence_positions: HashMap::new(),
            next_crossing: 0,
            time: 0.0,
            player_x: 0.0,
            player_y: 0.0,
            camera_x: 0.0,
            camera_y: 0.0,
            camera_half_width: 284.8,
            camera_half_height: 160.0,
            viewport_width: 569.6,
            viewport_height: 320.0,
            previous_camera_x: 0.0,
            previous_camera_y: 0.0,
            scene_dirty: false,
            collision_candidates: HashSet::new(),
            effect_candidate_ordinals: Vec::new(),
            effect_candidate_lookup: Vec::new(),
            collision_relevant_lookup: Vec::new(),
            effect_candidates_dirty: true,
            collision_candidate_scratch: Vec::new(),
            area_state_applied: false,
            area_affected_indices: Vec::new(),
        }
    }

    pub fn set_camera(&mut self, center_x: f64, center_y: f64, half_width: f64, half_height: f64) {
        self.camera_x = center_x;
        self.camera_y = center_y;
        self.camera_half_width = half_width;
        self.camera_half_height = half_height;
    }

    /// Configure the logical gameplay viewport. The default preserves the machine-oracle
    /// harness's legacy 569.6x320 reference; real renderers should install the original
    /// aspect-derived dimensions (360 units high).
    pub fn set_viewport(&mut self, width: f64, height: f64) {
        self.viewport_width = width.max(1.0);
        self.viewport_height = height.max(1.0);
    }

    pub fn viewport(&self) -> (f64, f64) {
        (self.viewport_width, self.viewport_height)
    }

    pub fn active_tween_count(&self) -> usize {
        self.tweens.len()
    }

    pub fn active_tween_target_count(&self) -> usize {
        self.tweens.iter().map(|tween| tween.targets.len()).sum()
    }

    pub fn scene_dirty(&self) -> bool {
        self.scene_dirty || !self.tweens.is_empty() || !self.areas.is_empty()
    }

    /// Object ordinals whose collision transforms may have changed this tick.
    /// `None` means the set is unknown and all dynamic bindings must be refreshed.
    pub fn collision_candidate_ordinals(&mut self) -> Option<Vec<usize>> {
        self.take_collision_candidate_ordinals()
    }

    /// Takes a reusable scratch vector containing collision candidate ordinals.
    /// Hot callers should return it with `return_collision_candidate_scratch`.
    pub fn take_collision_candidate_ordinals(&mut self) -> Option<Vec<usize>> {
        let mut out = std::mem::take(&mut self.collision_candidate_scratch);
        self.fill_collision_candidate_ordinals(&mut out);
        Some(out)
    }

    /// Restricts collision-candidate output to object ordinals that have dynamic
    /// gameplay collision bindings. An empty lookup means unrestricted.
    pub fn set_collision_relevant_ordinals(&mut self, ordinals: impl IntoIterator<Item = usize>) {
        self.collision_relevant_lookup.clear();
        for ordinal in ordinals {
            if self.collision_relevant_lookup.len() <= ordinal {
                self.collision_relevant_lookup.resize(ordinal + 1, false);
            }
            self.collision_relevant_lookup[ordinal] = true;
        }
    }

    fn collision_relevant(&self, ordinal: usize) -> bool {
        self.collision_relevant_lookup.is_empty()
            || self
                .collision_relevant_lookup
                .get(ordinal)
                .copied()
                .unwrap_or(false)
    }

    pub fn return_collision_candidate_scratch(&mut self, mut out: Vec<usize>) {
        out.clear();
        self.collision_candidate_scratch = out;
    }

    fn fill_collision_candidate_ordinals(&mut self, out: &mut Vec<usize>) {
        let len = self
            .scene
            .objects
            .iter()
            .map(|object| object.ordinal + 1)
            .max()
            .unwrap_or(0);
        self.effect_candidate_lookup.resize(len, false);
        if self.effect_candidates_dirty {
            self.effect_candidate_ordinals.clear();
            self.effect_candidate_lookup.fill(false);
            for tween in &self.tweens {
                for ordinal in tween.targets.iter().filter_map(|target| {
                    self.scene.objects.get(target.index).map(|object| object.ordinal)
                }) {
                    if !self.collision_relevant(ordinal) {
                        continue;
                    }
                    if ordinal < len && !self.effect_candidate_lookup[ordinal] {
                        self.effect_candidate_lookup[ordinal] = true;
                        self.effect_candidate_ordinals.push(ordinal);
                    }
                }
            }
            for effect in &self.areas {
                if let Some(indices) = self.scene.group_objects.get(&effect.spec.group) {
                    for ordinal in indices.iter().filter_map(|index| {
                        self.scene.objects.get(*index).map(|object| object.ordinal)
                    }) {
                        if !self.collision_relevant(ordinal) {
                            continue;
                        }
                        if ordinal < len && !self.effect_candidate_lookup[ordinal] {
                            self.effect_candidate_lookup[ordinal] = true;
                            self.effect_candidate_ordinals.push(ordinal);
                        }
                    }
                }
            }
            self.effect_candidates_dirty = false;
        }
        out.clear();
        out.reserve(self.effect_candidate_ordinals.len() + self.collision_candidates.len());
        out.extend_from_slice(&self.effect_candidate_ordinals);
        for ordinal in self.collision_candidates.iter().copied() {
            if !self.collision_relevant(ordinal) {
                continue;
            }
            if ordinal < len && !self.effect_candidate_lookup[ordinal] {
                out.push(ordinal);
            }
        }
    }

    pub fn color_channel(&self, channel: i32) -> ColorChannelState {
        self.resolve_color_channel(channel, 0)
    }

    fn resolve_color_channel(&self, channel: i32, depth: usize) -> ColorChannelState {
        if channel == 1010 {
            return ColorChannelState {
                rgb: [0.0, 0.0, 0.0],
                ..ColorChannelState::default()
            };
        }
        if channel == 1007 {
            // Light-background channel: the original recomputes it every frame in
            // GJEffectManager::calculateLightBGColor as the bg color (1000) with
            // saturation ×0.8 and value ×1.2 (the decompiled transformColor call
            // passes deltas -0.2/+0.2 to multiplicative adjustments). When the bg
            // brightness sum is below 150 the result is additionally mixed toward
            // the player-color channel 1005 proportionally to brightness/150.
            let bg = self.resolve_color_channel(1000, depth + 1);
            let transformed = crate::triggers::color::transform_color(
                [bg.rgb[0] as f64, bg.rgb[1] as f64, bg.rgb[2] as f64],
                crate::triggers::color::HsvAdjust {
                    h: 0.0,
                    s: 0.8,
                    v: 1.2,
                    s_abs: false,
                    v_abs: false,
                },
            );
            let mut rgb = [transformed[0], transformed[1], transformed[2]];
            // NOTE: the decompiled dark-bg mixing toward channel 1005 was validated
            // against real 2.2091 reference frames and REJECTED — every mixing
            // direction/target variant produces hues inconsistent with the observed
            // hue-preserving lighter-red ring nodes in fingerdash's lava zone.
            return ColorChannelState {
                rgb,
                blend: true,
                ..ColorChannelState::default()
            };
        }
        let state = self
            .scene
            .color_channels
            .get(&channel)
            .copied()
            .unwrap_or_default();
        if state.copy_id == 0 || depth >= 16 {
            return ColorChannelState {
                rgb: state
                    .hsv
                    .map_or(state.rgb, |adjust| transform_color(state.rgb, adjust)),
                blend: state.blend || (1005..=1007).contains(&channel),
                ..state
            };
        }
        let source = self.resolve_color_channel(state.copy_id, depth + 1);
        let rgb = state
            .copy_hsv
            .map_or(source.rgb, |adjust| transform_color(source.rgb, adjust));
        ColorChannelState {
            rgb,
            opacity: if state.copy_opacity {
                source.opacity
            } else {
                state.opacity
            },
            blend: state.blend || (1005..=1007).contains(&channel),
            copy_id: state.copy_id,
            copy_opacity: state.copy_opacity,
            copy_hsv: state.copy_hsv,
            hsv: state.hsv,
        }
    }

    pub fn advance(&mut self, player_x: f64, dt_seconds: f64) {
        self.advance_with_player(player_x, 0.0, dt_seconds);
    }

    pub fn advance_with_player(&mut self, player_x: f64, player_y: f64, dt_seconds: f64) {
        self.advance_with_player_input(player_x, player_y, dt_seconds, false, false);
    }

    /// Advance while exposing the rising edge of the primary jump input.
    ///
    /// Touch-triggered ordinary triggers are activated by a click/press after the player
    /// has crossed their x position. Holding the input from before the crossing does not
    /// activate them, matching the reconstructed runtime ordering.
    pub fn advance_with_player_input(
        &mut self,
        player_x: f64,
        player_y: f64,
        dt_seconds: f64,
        jump_pressed: bool,
        jump_held: bool,
    ) {
        self.gravity_events.clear();
        self.end_events.clear();
        self.reset_events.clear();
        self.time_warp_events.clear();
        self.player_control_events.clear();
        self.teleport_events.clear();
        self.scene_dirty = false;
        self.collision_candidates.clear();
        let jump_released = self.touch_input_held && !jump_held;
        self.time += dt_seconds;
        let player_delta = [player_x - self.player_x, player_y - self.player_y];
        let camera_delta = [
            self.camera_x - self.previous_camera_x,
            self.camera_y - self.previous_camera_y,
        ];
        self.previous_camera_x = self.camera_x;
        self.previous_camera_y = self.camera_y;
        self.player_x = player_x;
        self.player_y = player_y;
        let mut due_timer_groups = Vec::new();
        self.timer_events.retain(|event| {
            if event.at <= self.time {
                due_timer_groups.push(event.group);
                false
            } else {
                true
            }
        });
        for group in due_timer_groups {
            self.spawn_group(group);
        }
        self.fire_due_spawns();
        self.fire_crossed_triggers();
        if jump_pressed {
            self.fire_touch_triggers();
        }
        if jump_pressed || jump_released {
            self.update_touch_toggles(jump_pressed, jump_held);
        }
        self.step_collision_triggers();
        self.touch_input_held = jump_held;
        self.advance_tweens(dt_seconds, player_delta, camera_delta);
        self.advance_camera_tweens(dt_seconds);
        self.advance_camera_shake(dt_seconds);
        self.advance_static_camera(dt_seconds);
        for pulse in &mut self.pulses {
            pulse.elapsed += dt_seconds;
        }
        self.pulses.retain(PulseEffect::alive);
        self.step_area_effects();
    }

    fn center_of_group(&self, group: i32) -> Option<[f64; 2]> {
        self.scene
            .objects
            .iter()
            .filter(|object| object.groups.contains(&group))
            .max_by_key(|object| object.group_parent)
            .map(|object| object.transformed_position())
    }

    fn area_reference(&self, spec: &AreaSpec) -> [f64; 2] {
        if spec.special < 0 {
            if (-11..=-3).contains(&spec.special) {
                let (ox, oy) = match spec.special {
                    -4 => (-1.0, -1.0),
                    -5 => (-1.0, 0.0),
                    -6 => (-1.0, 1.0),
                    -7 => (0.0, -1.0),
                    -8 => (0.0, 1.0),
                    -9 => (1.0, -1.0),
                    -10 => (1.0, 0.0),
                    -11 => (1.0, 1.0),
                    _ => (0.0, 0.0),
                };
                return [
                    self.camera_x + ox * self.camera_half_width,
                    self.camera_y + oy * self.camera_half_height,
                ];
            }
            return [self.player_x, self.player_y];
        }
        let group = if spec.special != 0 {
            spec.special
        } else {
            spec.center_group
        };
        if group > 0
            && let Some(center) = self.center_of_group(group)
        {
            return center;
        }
        [0.0, 0.0]
    }

    fn area_progress(
        &self,
        effect: &AreaEffect,
        object_position: [f64; 2],
        reference: [f64; 2],
    ) -> (f64, f64) {
        let spec = &effect.spec;
        let length = spec.length.max(0.0001);
        let mut inside = true;
        let raw = match spec.direction {
            2 => {
                let dx = object_position[0] - (reference[0] + spec.offset[0]);
                let dy = object_position[1] - (reference[1] + spec.offset[1]);
                (dx * dx + dy * dy).sqrt() / length
            }
            axis => {
                let relative = if axis == 0 {
                    object_position[0] - reference[0] + spec.offset[0]
                } else {
                    object_position[1] - reference[1] + spec.offset[1]
                };
                inside = spec.double_arrow || relative >= 0.0;
                (if spec.double_arrow {
                    relative.abs()
                } else {
                    relative
                } * if inside { spec.mod_front } else { spec.mod_back })
                    / length
            }
        };
        let deadzone = spec.deadzone.clamp(0.0, 0.99);
        let mut progress = if deadzone > 0.0 {
            (raw - deadzone) / (1.0 - deadzone)
        } else {
            raw
        };
        if spec.inwards {
            progress = 1.0 - progress;
        }
        let progress = progress.clamp(0.0, 1.0);
        let (easing, rate) = if spec.ease_outside && !inside {
            (spec.easing_outside, spec.rate_outside)
        } else {
            (spec.easing, spec.rate)
        };
        (progress, ease(progress, easing, rate))
    }

    fn step_area_effects(&mut self) {
        if self.areas.is_empty() {
            if !self.area_state_applied {
                return;
            }
            self.area_state_applied = false;
        } else {
            self.area_state_applied = true;
            let mut affected = HashSet::new();
            for effect in &self.areas {
                if let Some(indices) = self.scene.group_objects.get(&effect.spec.group) {
                    affected.extend(indices.iter().copied());
                }
            }
            self.area_affected_indices = affected.into_iter().collect();
        }
        for object_index in self.area_affected_indices.clone() {
            let object = &mut self.scene.objects[object_index];
            object.area_move = [0.0, 0.0];
            object.area_rotation = 0.0;
            object.area_scale = [1.0, 1.0];
            object.area_opacity = 1.0;
            object.area_tints.clear();
        }
        if self.areas.is_empty() {
            self.area_affected_indices.clear();
            return;
        }
        for effect_index in 0..self.areas.len() {
            let effect = self.areas[effect_index];
            let reference = self.area_reference(&effect.spec);
            let object_indices = self
                .scene
                .group_objects
                .get(&effect.spec.group)
                .cloned()
                .unwrap_or_default();
            for object_index in object_indices {
                let position = self.scene.objects[object_index].transformed_position();
                let (raw, eased) = self.area_progress(&effect, position, reference);
                let factor = 1.0 - eased;
                let object = &mut self.scene.objects[object_index];
                match effect.payload {
                    AreaPayload::Move(delta) => {
                        object.area_move[0] += delta[0] * factor;
                        object.area_move[1] += delta[1] * factor;
                    }
                    AreaPayload::Rotate(degrees) => {
                        object.area_rotation += degrees * factor;
                    }
                    AreaPayload::Scale(scale) => {
                        object.area_scale[0] *= 1.0 + (scale[0] - 1.0) * factor;
                        object.area_scale[1] *= 1.0 + (scale[1] - 1.0) * factor;
                    }
                    AreaPayload::Fade { from, to } => {
                        object.area_opacity *= to + (from - to) * raw;
                    }
                    AreaPayload::Tint {
                        channel,
                        amount,
                        hsv,
                        main_only,
                        detail_only,
                    } => {
                        let progress_strength = 1.0 - raw;
                        let value = if let Some(adjust) = hsv {
                            Some(crate::triggers::scene::AreaTintValue::Hsv(
                                crate::triggers::runtime::scaled_hsv_adjust(adjust, progress_strength),
                            ))
                        } else if channel != 0 && amount * progress_strength > 0.0 {
                            Some(crate::triggers::scene::AreaTintValue::Rgb {
                                channel,
                                strength: amount * progress_strength,
                            })
                        } else {
                            None
                        };
                        if let Some(value) = value {
                            object.area_tints.push(crate::triggers::scene::AreaTintState {
                                value,
                                main_only,
                                detail_only,
                            });
                        }
                    }
                }
            }
        }
    }

    fn fire_due_spawns(&mut self) {
        let mut index = 0;
        while index < self.spawn_queue.len() {
            if self.spawn_queue[index].0 <= self.time {
                let (_, group, remap, ordered) = self.spawn_queue.remove(index);
                self.spawn_group_ordered_with_remap(group, &remap, ordered);
            } else {
                index += 1;
            }
        }
    }

    fn fire_crossed_triggers(&mut self) {
        while self.next_crossing < self.scene.triggers.len()
            && self.scene.triggers[self.next_crossing].x <= self.player_x
        {
            let index = self.next_crossing;
            self.next_crossing += 1;
            let trigger = &self.scene.triggers[index];
            if trigger.spawn_only
                || trigger.touch
                || matches!(
                    trigger.kind,
                    TriggerKind::TouchToggle
                        | TriggerKind::Collision
                        | TriggerKind::InstantCollision
                        | TriggerKind::PlayerTouchToggle
                )
                || self.trigger_disabled(trigger)
            {
                continue;
            }
            if trigger.multi || !self.fired[index] {
                self.fired[index] = true;
                self.activate(index);
            }
        }
    }

    fn fire_touch_triggers(&mut self) {
        for index in self.scene.touch_trigger_indices.clone() {
            let trigger = &self.scene.triggers[index];
            if !trigger.touch
                || trigger.x > self.player_x
                || self.trigger_disabled(trigger)
                || (!trigger.multi && self.fired[index])
            {
                continue;
            }
            self.fired[index] = true;
            self.activate(index);
        }
    }

    fn trigger_disabled(&self, trigger: &TriggerObject) -> bool {
        trigger
            .groups
            .iter()
            .any(|group| self.disabled_groups.contains(group))
    }

    fn target_indices(&self, group: i32) -> Vec<usize> {
        self.scene
            .group_objects
            .get(&group)
            .cloned()
            .unwrap_or_default()
    }

    fn center_of(&self, group: i32) -> Option<[f64; 2]> {
        let ids = self.target_indices(group);
        let index = match ids
            .iter()
            .copied()
            .find(|&index| self.scene.objects[index].group_parent)
        {
            Some(index) => index,
            None if ids.len() == 1 => ids[0],
            None => return None,
        };
        Some(self.scene.objects[index].transformed_position())
    }

    pub fn spawn_group(&mut self, group: i32) {
        self.spawn_group_with_remap(group, &HashMap::new());
    }

    fn spawn_group_with_remap(&mut self, group: i32, remap: &HashMap<i32, i32>) {
        self.spawn_group_ordered_with_remap(group, remap, false);
    }

    fn spawn_group_ordered_with_remap(
        &mut self,
        group: i32,
        remap: &HashMap<i32, i32>,
        ordered: bool,
    ) {
        let mut indices: Vec<usize> = self
            .scene
            .spawn_group_triggers
            .get(&group)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|index| !self.trigger_disabled(&self.scene.triggers[*index]))
            .collect();
        if ordered {
            indices.sort_by(|a, b| {
                let left = &self.scene.triggers[*a];
                let right = &self.scene.triggers[*b];
                left.spawn_order
                    .partial_cmp(&right.spawn_order)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| left.x.partial_cmp(&right.x).unwrap_or(std::cmp::Ordering::Equal))
            });
        }
        for index in indices {
            if self.scene.triggers[index].multi || !self.fired[index] {
                self.fired[index] = true;
                self.activate_with_remap(index, remap);
            }
        }
    }

    pub fn add_item(&mut self, item: i32, count: i64) {
        let value = self.item_value(item) + count;
        self.set_item(item, value as f64);
    }

    pub(crate) fn teleport_rand_state(&self) -> u32 {
        self.teleport_rand_state
    }

    pub(crate) fn set_teleport_rand_state(&mut self, state: u32) {
        self.teleport_rand_state = state;
    }

    pub fn apply_toggle_orb(&mut self, group: i32, active: bool) {
        if group != 0 {
            self.set_group_active(group, active);
        }
    }

    fn set_group_active(&mut self, group: i32, active: bool) {
        if active {
            self.disabled_groups.remove(&group);
        } else {
            self.disabled_groups.insert(group);
        }
        for index in self.target_indices(group) {
            self.scene.objects[index].active = active;
        }
    }

    fn update_touch_toggles(&mut self, jump_pressed: bool, jump_held: bool) {
        for index in 0..self.scene.triggers.len() {
            let trigger = &self.scene.triggers[index];
            if !matches!(trigger.kind, TriggerKind::TouchToggle)
                || trigger.x > self.player_x
                || trigger.touch_player == 2
                || self.trigger_disabled(trigger)
            {
                continue;
            }
            let active = if trigger.touch_hold {
                if jump_held {
                    trigger.touch_toggle_mode != 2
                } else {
                    trigger.touch_toggle_mode == 2
                }
            } else {
                if !jump_pressed {
                    continue;
                }
                match trigger.touch_toggle_mode {
                    1 => true,
                    2 => false,
                    _ => !self.touch_toggle_state[index],
                }
            };
            self.touch_toggle_state[index] = active;
            let group = trigger.target_group;
            self.set_group_active(group, active);
        }
    }

    fn runtime_rect(&self, object_index: usize) -> [f64; 4] {
        let object = &self.scene.objects[object_index];
        let [x, y] = object.transformed_position();
        let half_width = 15.0 * object.base_scale[0].abs();
        let half_height = 15.0 * object.base_scale[1].abs();
        [
            x - half_width,
            y - half_height,
            x + half_width,
            y + half_height,
        ]
    }

    fn player_rect(&self) -> [f64; 4] {
        [
            self.player_x - 15.0,
            self.player_y - 15.0,
            self.player_x + 15.0,
            self.player_y + 15.0,
        ]
    }

    fn rects_overlap(a: [f64; 4], b: [f64; 4]) -> bool {
        a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]
    }

    fn collision_block_indices(&self, block_id: i32) -> Vec<usize> {
        self.scene
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.collision_block_id == block_id)
            .map(|(index, _)| index)
            .collect()
    }

    fn collision_hit(
        &self,
        trigger: &TriggerObject,
        player: [f64; 4],
        player_collision: bool,
    ) -> bool {
        let blocks_a = self.collision_block_indices(trigger.collision_block_a);
        if player_collision {
            return blocks_a.into_iter().any(|index| {
                Self::rects_overlap(self.runtime_rect(index), player)
            });
        }
        let blocks_b = self.collision_block_indices(trigger.collision_block_b);
        blocks_a.into_iter().any(|a| {
            let rect_a = self.runtime_rect(a);
            blocks_b.iter().copied().any(|b| {
                Self::rects_overlap(rect_a, self.runtime_rect(b))
            })
        })
    }

    fn step_collision_triggers(&mut self) {
        let player = self.player_rect();
        for index in self.scene.collision_trigger_indices.clone() {
            let trigger = self.scene.triggers[index].clone();
            if self.trigger_disabled(&trigger) {
                continue;
            }
            match trigger.kind {
                TriggerKind::Collision => {
                    if trigger.x > self.player_x {
                        continue;
                    }
                    let hit = self.collision_hit(
                        &trigger,
                        player,
                        trigger.collision_player || trigger.collision_player_continuous,
                    );
                    let was_inside = std::mem::replace(&mut self.collision_inside[index], hit);
                    if hit != was_inside && hit != trigger.collision_exit {
                        self.set_group_active(trigger.target_group, trigger.activate_group);
                    }
                }
                TriggerKind::InstantCollision => {
                    if trigger.x > self.player_x || self.fired[index] {
                        continue;
                    }
                    self.fired[index] = true;
                    let hit = self.collision_hit(&trigger, player, trigger.collision_player);
                    let group = if hit {
                        trigger.target_group
                    } else {
                        trigger.collision_false_group
                    };
                    self.set_group_active(group, true);
                }
                TriggerKind::PlayerTouchToggle => {
                    let object_index = self
                        .scene
                        .objects
                        .iter()
                        .position(|object| object.ordinal == trigger.ordinal);
                    let Some(object_index) = object_index else {
                        continue;
                    };
                    let hit = Self::rects_overlap(self.runtime_rect(object_index), player);
                    let was_inside = std::mem::replace(&mut self.collision_inside[index], hit);
                    if hit && !was_inside {
                        self.set_group_active(trigger.target_group, trigger.activate_group);
                    }
                }
                _ => {}
            }
        }
    }

    fn item_value(&self, item: i32) -> i64 {
        self.items.get(&item).copied().unwrap_or(0)
    }

    fn timer_value(&self, id: i32) -> f64 {
        let Some(timer) = self.timers.get(&id) else {
            return 0.0;
        };
        let value = if timer.running {
            timer.base + (self.time - timer.started_at) * timer.modifier
        } else {
            timer.base
        };
        if timer.stop.is_some_and(|stop| value >= stop) {
            timer.stop.unwrap_or(value)
        } else {
            value
        }
    }

    fn typed_item_value(&self, value_type: i32, id: i32) -> f64 {
        match value_type {
            1 => self.item_value(id) as f64,
            2 => self.timer_value(id),
            3 => 0.0,
            4 => self.time,
            5 => 1.0,
            _ => self.item_value(id) as f64,
        }
    }

    fn arithmetic(operator: i32, a: f64, b: f64) -> f64 {
        match operator {
            1 => a + b,
            2 => a - b,
            3 => a * b,
            4 if b != 0.0 => a / b,
            4 => 0.0,
            _ => b,
        }
    }

    fn abs_negative(value: f64, mode: i32) -> f64 {
        match mode {
            1 => value.abs(),
            2 => -value,
            _ => value,
        }
    }

    fn rounded(value: f64, mode: i32) -> f64 {
        match mode {
            1 => value.round(),
            2 => value.floor(),
            3 => value.ceil(),
            _ => value.trunc(),
        }
    }

    fn set_item(&mut self, item: i32, value: f64) {
        let value = value.trunc() as i64;
        if self.item_value(item) == value && self.items.contains_key(&item) {
            return;
        }
        self.items.insert(item, value);
        for index in 0..self.count_watchers.len() {
            let watcher = self.count_watchers[index].clone();
            if watcher.item != item || value != watcher.target as i64 || (watcher.done && !watcher.multi) {
                continue;
            }
            self.count_watchers[index].done = true;
            self.set_group_active(watcher.group, watcher.activate_group);
            if watcher.activate_group {
                self.spawn_group(watcher.group);
            }
        }
    }

    pub fn run_registered_death_actions(&mut self) {
        let actions = self.death_actions.clone();
        for (group, activate, _) in actions {
            self.activate_or_disable_group(group, activate);
        }
    }

    fn activate_or_disable_group(&mut self, group: i32, activate: bool) {
        self.set_group_active(group, activate);
        if activate {
            self.spawn_group(group);
        }
    }

    fn next_random_unit(&mut self) -> f64 {
        self.random_state = self
            .random_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.random_state >> 11) as f64) / 9007199254740992.0
    }

    fn activate(&mut self, trigger_index: usize) {
        self.activate_with_remap(trigger_index, &HashMap::new());
    }

    fn remap_group(group: i32, remap: &HashMap<i32, i32>) -> i32 {
        remap.get(&group).copied().unwrap_or(group)
    }

    fn activate_with_remap(&mut self, trigger_index: usize, remap: &HashMap<i32, i32>) {
        self.scene_dirty = true;
        self.effect_candidates_dirty = true;
        let mut trigger = self.scene.triggers[trigger_index].clone();
        trigger.target_group = Self::remap_group(trigger.target_group, remap);
        for index in self.target_indices(trigger.target_group) {
            if let Some(object) = self.scene.objects.get(index) {
                self.collision_candidates.insert(object.ordinal);
            }
        }
        trigger.move_target_group = Self::remap_group(trigger.move_target_group, remap);
        trigger.move_center_group = Self::remap_group(trigger.move_center_group, remap);
        trigger.collision_false_group = Self::remap_group(trigger.collision_false_group, remap);
        match trigger.kind {
            TriggerKind::Move => {
                if trigger.lock_mask != 0 && trigger.duration > 0.0 {
                    let targets = self
                        .target_indices(trigger.target_group)
                        .into_iter()
                        .map(|index| TweenTarget {
                            index,
                            last_progress: 0.0,
                        })
                        .collect();
                    self.tweens.push(Tween {
                        owner_groups: trigger.groups.clone(),
                        paused: false,
                        elapsed: 0.0,
                        auxiliary: [0.0, 0.0],
                        duration: trigger.duration,
                        easing: trigger.easing,
                        easing_rate: trigger.easing_rate,
                        targets,
                        kind: TweenKind::Lock {
                            mask: trigger.lock_mask,
                            mods: trigger.lock_mods,
                        },
                    });
                }
                let move_kind = if trigger.move_target_mode || trigger.move_direction_mode {
                    TweenKind::TargetMove {
                        target_group: trigger.move_target_group,
                        center_group: if trigger.move_center_group != 0 {
                            trigger.move_center_group
                        } else {
                            trigger.target_group
                        },
                        target_player: trigger.move_target_player,
                        direction: trigger.move_direction_mode,
                        distance: trigger.move_target_distance,
                        axis: trigger.move_target_axis,
                    }
                } else {
                    TweenKind::Move {
                        delta: trigger.move_delta,
                    }
                };
                if trigger.lock_mask == 0 || trigger.move_delta != [0.0, 0.0] {
                    self.start_object_tween(&trigger, move_kind);
                }
            }
            TriggerKind::Rotate => {
                let center = if trigger.rotate_center_group != 0 {
                    self.center_of(trigger.rotate_center_group)
                } else {
                    None
                };
                if let Some(center) = center {
                    for index in self.target_indices(trigger.target_group) {
                        self.scene.objects[index].rotation_center = center;
                    }
                }
                for index in self.target_indices(trigger.target_group) {
                    self.scene.objects[index].rotation_locked = trigger.rotate_lock;
                }
                self.start_object_tween(
                    &trigger,
                    TweenKind::Rotate {
                        degrees: trigger.rotate_degrees,
                    },
                );
            }
            TriggerKind::Scale => {
                let center = if trigger.scale_center_group != 0 {
                    self.center_of(trigger.scale_center_group)
                } else {
                    None
                };
                for index in self.target_indices(trigger.target_group) {
                    self.scene.objects[index].scale_center =
                        center.unwrap_or([self.scene.objects[index].x, self.scene.objects[index].y]);
                }
                self.start_object_tween(
                    &trigger,
                    TweenKind::Scale {
                        scale: trigger.scale,
                    },
                );
            }
            TriggerKind::Alpha => {
                let from = self
                    .group_opacity
                    .get(&trigger.target_group)
                    .copied()
                    .unwrap_or(1.0);
                if trigger.duration <= 0.0 {
                    self.group_opacity.insert(trigger.target_group, trigger.opacity);
                } else {
                    self.tweens.push(Tween {
                        owner_groups: trigger.groups.clone(),
                        paused: false,
                        elapsed: 0.0,
                        auxiliary: [0.0, 0.0],
                        duration: trigger.duration,
                        easing: trigger.easing,
                        easing_rate: trigger.easing_rate,
                        targets: Vec::new(),
                        kind: TweenKind::Alpha {
                            group: trigger.target_group,
                            from,
                            to: trigger.opacity,
                        },
                    });
                }
            }
            TriggerKind::Color => {
                let mut target = self
                    .scene
                    .color_channels
                    .get(&trigger.color_channel)
                    .copied()
                    .unwrap_or_default();
                target.blend = trigger.color_blend;
                self.scene
                    .color_channels
                    .insert(trigger.color_channel, target);
                self.tweens.retain(|tween| {
                    !matches!(&tween.kind, TweenKind::Color { channel, .. } if *channel == trigger.color_channel)
                });
                let from_state = self.color_channel(trigger.color_channel);
                let mut to = [
                    trigger.color_rgb[0],
                    trigger.color_rgb[1],
                    trigger.color_rgb[2],
                    trigger.color_opacity,
                ];
                if trigger.player_color != 0 {
                    let channel = 1004 + trigger.player_color;
                    let fallback = if trigger.player_color == 1 {
                        [175.0 / 255.0, 1.0, 0.0]
                    } else {
                        [0.0, 1.0, 1.0]
                    };
                    to[..3].copy_from_slice(
                        &self
                            .scene
                            .color_channels
                            .get(&channel)
                            .map_or(fallback, |state| state.rgb),
                    );
                }
                if trigger.duration <= 0.0 {
                    self.scene.color_channels.insert(
                        trigger.color_channel,
                        ColorChannelState {
                            rgb: [to[0], to[1], to[2]],
                            opacity: to[3],
                            blend: trigger.color_blend,
                            copy_id: trigger.color_copy_id,
                            copy_opacity: trigger.color_copy_opacity,
                            copy_hsv: None,
                            hsv: trigger.color_hsv,
                        },
                    );
                } else {
                    self.scene.color_channels.insert(
                        trigger.color_channel,
                        ColorChannelState {
                            rgb: from_state.rgb,
                            opacity: from_state.opacity,
                            blend: trigger.color_blend,
                            copy_id: trigger.color_copy_id,
                            copy_opacity: trigger.color_copy_opacity,
                            copy_hsv: None,
                            hsv: trigger.color_hsv,
                        },
                    );
                    self.tweens.push(Tween {
                        owner_groups: trigger.groups.clone(),
                        paused: false,
                        elapsed: 0.0,
                        auxiliary: [0.0, 0.0],
                        duration: trigger.duration,
                        easing: trigger.easing,
                        easing_rate: trigger.easing_rate,
                        targets: Vec::new(),
                        kind: TweenKind::Color {
                            channel: trigger.color_channel,
                            from: [
                                from_state.rgb[0],
                                from_state.rgb[1],
                                from_state.rgb[2],
                                from_state.opacity,
                            ],
                            to,
                        },
                    });
                }
            }
            TriggerKind::Pulse => {
                if trigger.pulse_exclusive {
                    self.pulses.retain(|pulse| {
                        pulse.target != trigger.target_group || pulse.is_group != trigger.pulse_is_group
                    });
                }
                self.pulses.push(PulseEffect {
                    target: trigger.target_group,
                    is_group: trigger.pulse_is_group,
                    rgb: trigger.color_rgb,
                    hsv: trigger.pulse_hsv,
                    hsv_scaled: trigger.pulse_hsv_scaled,
                    main_only: trigger.pulse_main_only,
                    detail_only: trigger.pulse_detail_only,
                    elapsed: 0.0,
                    fade_in: trigger.pulse_fade_in.max(0.0),
                    hold: trigger.pulse_hold.max(0.0),
                    fade_out: trigger.pulse_fade_out.max(0.0),
                });
            }
            TriggerKind::AreaMove
            | TriggerKind::AreaRotate
            | TriggerKind::AreaScale
            | TriggerKind::AreaFade
            | TriggerKind::AreaTint => {
                if let Some(area) = trigger.area {
                    self.areas.push(area.into());
                }
            }
            TriggerKind::StopArea => {
                self.areas
                    .retain(|area| area.spec.effect_id != trigger.area_stop_effect_id);
            }
            TriggerKind::CameraZoom => {
                self.start_camera_tween(
                    CameraTweenKind::Zoom,
                    [trigger.camera_zoom, 0.0],
                    trigger.duration,
                    trigger.easing,
                    trigger.easing_rate,
                );
            }
            TriggerKind::CameraOffset => {
                self.start_camera_tween(
                    CameraTweenKind::Offset,
                    trigger.camera_offset,
                    trigger.duration,
                    trigger.easing,
                    trigger.easing_rate,
                );
            }
            TriggerKind::Gravity => {
                self.gravity_events.push(GravityEvent {
                    multiplier: trigger.gravity_multiplier,
                    affect_primary: trigger.gravity_single_player_key || !trigger.gravity_player1_key,
                    affect_secondary: !trigger.gravity_single_player_key && !trigger.gravity_player2_key,
                });
            }
            TriggerKind::End => {
                self.end_events.push(EndEvent {
                    x: trigger.x,
                    y: trigger.y,
                    target_group: trigger.end_target_group,
                    spawn_group: trigger.target_group,
                    instant: trigger.end_instant,
                });
            }
            TriggerKind::Reset => {
                self.reset_events.push(trigger.target_group);
            }
            TriggerKind::TimeWarp => {
                self.time_warp_events.push(trigger.time_mod);
            }
            TriggerKind::Background => {
                self.background_id = trigger.environment_id;
            }
            TriggerKind::Ground => {
                self.ground_id = trigger.environment_id;
            }
            TriggerKind::MiddleGround => {
                self.middleground_id = trigger.environment_id;
            }
            TriggerKind::OnDeath => {
                self.death_actions.push((
                    trigger.target_group,
                    trigger.activate_group,
                    trigger.groups.clone(),
                ));
            }
            TriggerKind::HidePlayer => {
                self.player_visible = false;
            }
            TriggerKind::ShowPlayer => {
                self.player_visible = true;
            }
            TriggerKind::PlayerControl => {
                self.player_control_events.push(PlayerControlEvent {
                    release_jump: trigger.release_jump,
                    release_platformer: trigger.release_platformer,
                    stop_rotation: trigger.stop_rotation,
                    player_command: trigger.player_command,
                    affect_primary: !trigger.control_player2_key || trigger.control_player1_key,
                    affect_secondary: !trigger.control_player1_key || trigger.control_player2_key,
                });
            }
            TriggerKind::Teleport => {
                let targets: Vec<[f64; 2]> = self
                    .scene
                    .objects
                    .iter()
                    .filter(|object| {
                        object.ordinal != trigger.ordinal && object.groups.contains(&trigger.target_group)
                    })
                    .map(|object| object.transformed_position())
                    .collect();
                let target = if targets.is_empty() {
                    None
                } else {
                    let count = targets.len();
                    let index = if count == 1 {
                        0
                    } else {
                        let value = crate::teleport_rand::advance_teleport_rand(
                            &mut self.teleport_rand_state,
                        );
                        if value == 32767 {
                            0
                        } else {
                            count * value as usize / 32767
                        }
                    };
                    Some(targets[index])
                };
                self.teleport_events.push(TeleportEvent {
                    source_x: trigger.x,
                    source_y: trigger.y + 90.0,
                    target_x: target.map(|position| position[0]),
                    target_y: target.map(|position| position[1] + 90.0),
                    preserve_entry_offset: trigger.teleport_preserve_entry_offset,
                    keep_x: trigger.teleport_keep_x,
                    keep_y: trigger.teleport_keep_y,
                    gravity_mode: trigger.teleport_gravity_mode,
                    smooth_camera_ease: trigger.teleport_smooth_camera_ease,
                });
            }
            TriggerKind::CameraRotate => {
                let target = if trigger.camera_rotate_additive {
                    self.camera_rotation_target + trigger.camera_rotate_degrees
                } else {
                    trigger.camera_rotate_degrees
                };
                self.camera_rotation_target = target;
                self.start_camera_tween(
                    CameraTweenKind::Rotate,
                    [target, 0.0],
                    trigger.duration,
                    trigger.easing,
                    trigger.easing_rate,
                );
            }
            TriggerKind::CameraShake => {
                if trigger.duration > 0.0 && trigger.shake_strength > 0.0 {
                    self.shake = Some(CameraShake {
                        elapsed: 0.0,
                        duration: trigger.duration,
                        strength: trigger.shake_strength.min(100.0),
                        interval: trigger.shake_interval,
                        since_noise: f64::INFINITY,
                        noise_index: 0,
                    });
                }
            }
            TriggerKind::EdgeCamera => {
                if (1..=4).contains(&trigger.edge_direction) {
                    self.camera_edge_groups[(trigger.edge_direction - 1) as usize] = trigger.target_group;
                }
            }
            TriggerKind::StaticCamera => {
                if trigger.static_exit {
                    self.static_camera = None;
                    self.static_camera_center = None;
                } else {
                    let target = self
                        .scene
                        .objects
                        .iter()
                        .filter(|object| object.groups.contains(&trigger.static_center_group))
                        .find(|object| object.group_parent)
                        .or_else(|| {
                            self.scene
                                .objects
                                .iter()
                                .find(|object| object.groups.contains(&trigger.static_center_group))
                        });
                    if let Some(target) = target {
                        let position = target.transformed_position();
                        self.static_camera = Some(StaticCamera {
                            target_ordinal: target.ordinal,
                            target_position: [position[0], position[1] + 90.0],
                            from: [self.camera_x, self.camera_y],
                            elapsed: 0.0,
                            duration: trigger.duration,
                            easing: trigger.easing,
                            easing_rate: trigger.easing_rate,
                            control_x: trigger.static_axis_mode != 2,
                            control_y: trigger.static_axis_mode != 1,
                            follow_object: trigger.static_follow_object,
                        });
                    }
                }
            }
            TriggerKind::ModeCamera => {
                self.camera_free_mode = trigger.camera_free_mode;
                self.camera_disable_gridsnap = trigger.camera_disable_gridsnap;
                if trigger.camera_edit_settings {
                    self.camera_mode_easing = trigger.camera_mode_easing.clamp(1.0, 40.0);
                    self.camera_mode_padding = trigger.camera_padding.clamp(0.0, 1.0);
                }
            }
            TriggerKind::Toggle => {
                self.set_group_active(trigger.target_group, trigger.activate_group);
            }
            TriggerKind::Follow => {
                let targets = self
                    .target_indices(trigger.target_group)
                    .into_iter()
                    .map(|index| TweenTarget {
                        index,
                        last_progress: 0.0,
                    })
                    .collect();
                if let Some(center) = self.center_of(trigger.move_target_group) {
                    self.tweens.push(Tween {
                        owner_groups: trigger.groups.clone(),
                        paused: false,
                        elapsed: 0.0,
                        auxiliary: center,
                        duration: trigger.duration,
                        easing: 0,
                        easing_rate: 1.0,
                        targets,
                        kind: TweenKind::Follow {
                            target_group: trigger.move_target_group,
                            mods: trigger.follow_mods,
                        },
                    });
                }
            }
            TriggerKind::FollowPlayerY => {
                let max_speed = trigger.follow_player_max_speed;
                let speed = trigger.follow_player_speed;
                let factor = if max_speed > 0.0 {
                    speed.min(max_speed / (max_speed + 1.0))
                } else {
                    speed
                };
                self.tweens.push(Tween {
                    owner_groups: trigger.groups.clone(),
                    paused: false,
                    elapsed: 0.0,
                    auxiliary: [0.0, 0.0],
                    duration: trigger.duration + trigger.follow_player_delay,
                    easing: 0,
                    easing_rate: 1.0,
                    targets: self
                        .target_indices(trigger.target_group)
                        .into_iter()
                        .map(|index| TweenTarget {
                            index,
                            last_progress: 0.0,
                        })
                        .collect(),
                    kind: TweenKind::FollowPlayerY {
                        factor,
                        delay: trigger.follow_player_delay,
                    },
                });
            }
            TriggerKind::Stop => {
                let target_group = trigger.target_group;
                match trigger.stop_mode {
                    1 => {
                        for tween in &mut self.tweens {
                            if tween.owner_groups.contains(&target_group) {
                                tween.paused = true;
                            }
                        }
                    }
                    2 => {
                        for tween in &mut self.tweens {
                            if tween.owner_groups.contains(&target_group) {
                                tween.paused = false;
                            }
                        }
                    }
                    _ => {
                        self.tweens
                            .retain(|tween| !tween.owner_groups.contains(&target_group));
                        self.death_actions
                            .retain(|(_, _, owner_groups)| !owner_groups.contains(&target_group));
                    }
                }
            }
            TriggerKind::Pickup => {
                let current = self.item_value(trigger.item_id) as f64;
                let value = if trigger.pickup_override {
                    trigger.item_count as f64
                } else {
                    match trigger.pickup_method {
                        1 => current * trigger.pickup_modifier,
                        2 if trigger.pickup_modifier != 0.0 => current / trigger.pickup_modifier,
                        2 => current,
                        _ => current + trigger.item_count as f64,
                    }
                };
                self.set_item(trigger.item_id, value);
            }
            TriggerKind::Count => {
                let watcher = CountWatcher {
                    item: trigger.item_id,
                    target: trigger.item_count,
                    group: trigger.target_group,
                    activate_group: trigger.activate_group,
                    multi: trigger.multi,
                    done: false,
                };
                self.count_watchers.push(watcher);
                if self.item_value(trigger.item_id) == trigger.item_count as i64 {
                    let index = self.count_watchers.len() - 1;
                    self.count_watchers[index].done = true;
                    self.activate_or_disable_group(trigger.target_group, trigger.activate_group);
                }
            }
            TriggerKind::InstantCount => {
                let value = self.item_value(trigger.item_id);
                let target = trigger.item_count as i64;
                let matches = match trigger.compare_mode {
                    1 => value > target,
                    2 => value < target,
                    _ => value == target,
                };
                if matches {
                    self.activate_or_disable_group(trigger.target_group, trigger.activate_group);
                }
            }
            TriggerKind::Random => {
                let group = if self.next_random_unit() * 100.0 < trigger.duration {
                    trigger.target_group
                } else {
                    trigger.collision_false_group
                };
                if group != 0 {
                    let group = Self::remap_group(group, remap);
                    if trigger.spawn_delay > 0.0 {
                        self.spawn_queue.push((self.time + trigger.spawn_delay, group, remap.clone(), false));
                    } else {
                        self.spawn_group_with_remap(group, remap);
                    }
                }
            }
            TriggerKind::AdvancedRandom => {
                let total: f64 = trigger.random_pairs.iter().map(|(_, weight)| weight.max(0.0)).sum();
                if total > 0.0 {
                    let mut roll = self.next_random_unit() * total;
                    let mut selected = trigger.random_pairs.last().map(|(group, _)| *group).unwrap_or(0);
                    for (group, weight) in &trigger.random_pairs {
                        roll -= weight.max(0.0);
                        if roll <= 0.0 {
                            selected = *group;
                            break;
                        }
                    }
                    if selected != 0 {
                        self.spawn_group(selected);
                    }
                }
            }
            TriggerKind::Sequence => {
                let mut flat = Vec::new();
                for (group, count) in &trigger.sequence_pairs {
                    for _ in 0..(*count as usize).max(1) {
                        flat.push(*group);
                    }
                }
                if !flat.is_empty() {
                    let state = self
                        .sequence_positions
                        .entry(trigger_index)
                        .or_insert((0, f64::NEG_INFINITY));
                    if self.time - state.1 >= trigger.sequence_min_interval {
                        if trigger.sequence_reset_interval > 0.0
                            && self.time - state.1 > trigger.sequence_reset_interval
                        {
                            state.0 = 0;
                        }
                        let mut index = state.0;
                        if index >= flat.len() {
                            match trigger.sequence_mode {
                                1 => index %= flat.len(),
                                2 => index = flat.len() - 1,
                                _ => {
                                    *state = (state.0, self.time);
                                    return;
                                }
                            }
                        }
                        state.0 += 1;
                        state.1 = self.time;
                        let group = flat[index];
                        if group != 0 {
                            let group = Self::remap_group(group, remap);
                            self.spawn_group_with_remap(group, remap);
                        }
                    }
                }
            }
            TriggerKind::Time => {
                let id = trigger.item_id;
                let existing = self.timer_value(id);
                let already_active = self
                    .timers
                    .get(&id)
                    .is_some_and(|timer| timer.running && existing != 0.0);
                if trigger.timer_dont_override && already_active {
                    return;
                }
                let stop = if trigger.timer_stop_enabled && trigger.timer_stop > trigger.timer_start {
                    Some(trigger.timer_stop)
                } else {
                    None
                };
                let running = !trigger.timer_start_paused;
                self.timers.insert(
                    id,
                    TimerState {
                        base: trigger.timer_start,
                        started_at: self.time,
                        modifier: if trigger.timer_mod == 0.0 { 1.0 } else { trigger.timer_mod },
                        running,
                        stop,
                    },
                );
                if running && let Some(stop) = stop && trigger.target_group != 0 {
                    self.timer_events.push(TimerEvent {
                        at: self.time
                            + (stop - trigger.timer_start)
                                / if trigger.timer_mod == 0.0 { 1.0 } else { trigger.timer_mod },
                        group: trigger.target_group,
                    });
                }
            }
            TriggerKind::TimeEvent => {
                let id = trigger.item_id;
                if self
                    .timers
                    .get(&id)
                    .is_some_and(|timer| timer.running)
                    && trigger.target_group != 0
                {
                    let current = self.timer_value(id);
                    let target_time = trigger.timer_stop;
                    if target_time >= current {
                        let modifier = self.timers[&id].modifier;
                        self.timer_events.push(TimerEvent {
                            at: self.time + (target_time - current) / modifier,
                            group: trigger.target_group,
                        });
                    }
                }
            }
            TriggerKind::TimeControl => {
                let id = trigger.item_id;
                let current = self.timer_value(id);
                if let Some(timer) = self.timers.get_mut(&id) {
                    if trigger.timer_control_start {
                        if !timer.running {
                            timer.running = true;
                            timer.base = current;
                            timer.started_at = self.time;
                        }
                    } else {
                        timer.base = current;
                        timer.running = false;
                    }
                }
            }
            TriggerKind::ItemEdit => {
                let first = Self::abs_negative(
                    self.typed_item_value(trigger.item_type1, trigger.item_id),
                    trigger.item_abs1,
                );
                let has_second = trigger.item_id2 != 0
                    || matches!(trigger.item_type2, 3..=5);
                let mut result = if has_second {
                    Self::arithmetic(
                        trigger.item_operator,
                        first,
                        Self::abs_negative(
                            self.typed_item_value(trigger.item_type2, trigger.item_id2),
                            trigger.item_abs2,
                        ),
                    )
                } else {
                    first
                };
                if trigger.item_mod_value != 1.0 {
                    result = Self::arithmetic(
                        trigger.item_mod_operator,
                        result,
                        trigger.item_mod_value,
                    );
                }
                result = Self::rounded(result, trigger.item_round1);
                let target = trigger.target_group;
                let current = self.typed_item_value(trigger.item_target_type, target);
                let output = if trigger.assign_operator == 0 {
                    result
                } else {
                    Self::arithmetic(trigger.assign_operator, current, result)
                };
                let output = Self::rounded(output, trigger.item_round2);
                if trigger.item_target_type == 2 {
                    let timer = self.timers.entry(target).or_insert(TimerState {
                        base: 0.0,
                        started_at: self.time,
                        modifier: 1.0,
                        running: false,
                        stop: None,
                    });
                    timer.base = output;
                    timer.started_at = self.time;
                } else {
                    self.set_item(target, output);
                }
            }
            TriggerKind::ItemCompare => {
                let first = Self::rounded(
                    Self::arithmetic(
                        trigger.assign_operator,
                        Self::abs_negative(
                            self.typed_item_value(trigger.item_type1, trigger.item_id),
                            trigger.item_abs1,
                        ),
                        trigger.item_mod_value,
                    ),
                    trigger.item_round1,
                );
                let second = Self::rounded(
                    Self::arithmetic(
                        trigger.item_operator,
                        Self::abs_negative(
                            self.typed_item_value(trigger.item_type2, trigger.item_id2),
                            trigger.item_abs2,
                        ),
                        trigger.item_second_mod_value,
                    ),
                    trigger.item_round2,
                );
                let matches = match trigger.item_mod_operator {
                    1 => first > second,
                    2 => first >= second,
                    3 => first < second,
                    4 => first <= second,
                    _ => (first - second).abs() <= trigger.compare_tolerance,
                };
                let group = if matches {
                    trigger.target_group
                } else {
                    trigger.collision_false_group
                };
                if group != 0 {
                    self.spawn_group(group);
                }
            }
            TriggerKind::TouchToggle
            | TriggerKind::Collision
            | TriggerKind::InstantCollision
            | TriggerKind::PlayerTouchToggle => {}
            TriggerKind::Spawn => {
                let mut next_remap = if trigger.spawn_reset_remap {
                    HashMap::new()
                } else {
                    remap.clone()
                };
                for (from, to) in &trigger.spawn_remaps {
                    next_remap.insert(
                        Self::remap_group(*from, remap),
                        Self::remap_group(*to as i32, remap),
                    );
                }
                if trigger.spawn_delay > 0.0 {
                    self.spawn_queue
                        .push((self.time + trigger.spawn_delay, trigger.target_group, next_remap, trigger.spawn_ordered));
                } else {
                    self.spawn_group_ordered_with_remap(trigger.target_group, &next_remap, trigger.spawn_ordered);
                }
            }
        }
    }

    fn start_camera_tween(
        &mut self,
        kind: CameraTweenKind,
        target: [f64; 2],
        duration: f64,
        easing: i32,
        easing_rate: f64,
    ) {
        self.camera_tweens.retain(|tween| tween.kind != kind);
        let from = match kind {
            CameraTweenKind::Zoom => [self.camera_transform.zoom, 0.0],
            CameraTweenKind::Offset => self.camera_transform.offset,
            CameraTweenKind::Rotate => [self.camera_transform.rotation_degrees, 0.0],
        };
        if duration <= 0.0 {
            match kind {
                CameraTweenKind::Zoom => self.camera_transform.zoom = target[0].max(0.05),
                CameraTweenKind::Offset => self.camera_transform.offset = target,
                CameraTweenKind::Rotate => self.camera_transform.rotation_degrees = target[0],
            }
            return;
        }
        self.camera_tweens.push(CameraTween {
            elapsed: 0.0,
            duration,
            easing,
            easing_rate,
            from,
            to: target,
            kind,
        });
    }




    pub fn camera_edge_position(&self, direction: usize) -> Option<[f64; 2]> {
        let group = *self.camera_edge_groups.get(direction.wrapping_sub(1))?;
        if group <= 0 {
            return None;
        }
        let object = self
            .scene
            .objects
            .iter()
            .filter(|object| object.groups.contains(&group))
            .find(|object| object.group_parent)
            .or_else(|| {
                self.scene
                    .objects
                    .iter()
                    .find(|object| object.groups.contains(&group))
            })?;
        let position = object.transformed_position();
        Some([position[0], position[1] + 90.0])
    }


    /// Apply static-camera positioning and directional edge clamps to a bottom-left camera state.
    /// `zoom` is the already-clamped positive camera zoom for the configured logical viewport.
    pub fn apply_camera_constraints(&self, camera: &mut CameraState, zoom: f64) {
        let zoom = zoom.max(0.05);
        if let Some(center) = self.static_camera_center {
            camera.x = (center[0] - self.viewport_width / (2.0 * zoom)) as f32;
            camera.y = (center[1] - self.viewport_height / (2.0 * zoom)) as f32;
        }
        let view_width = self.viewport_width / zoom;
        let view_height = self.viewport_height / zoom;
        if let Some(position) = self.camera_edge_position(1) {
            camera.x = camera.x.max(position[0] as f32);
        }
        if let Some(position) = self.camera_edge_position(2) {
            camera.x = camera.x.min((position[0] - view_width) as f32);
        }
        if let Some(position) = self.camera_edge_position(3) {
            camera.y = camera.y.min((position[1] - view_height) as f32);
        }
        if let Some(position) = self.camera_edge_position(4) {
            camera.y = camera.y.max(position[1] as f32);
        }
    }

    fn advance_static_camera(&mut self, dt_seconds: f64) {
        let Some(static_camera) = &mut self.static_camera else {
            self.static_camera_center = None;
            return;
        };
        static_camera.elapsed += dt_seconds;
        if static_camera.follow_object
            && let Some(target) = self
                .scene
                .objects
                .iter()
                .find(|object| object.ordinal == static_camera.target_ordinal)
        {
            let position = target.transformed_position();
            static_camera.target_position = [position[0], position[1] + 90.0];
        }
        let progress = if static_camera.duration <= 0.0 {
            1.0
        } else {
            ease(
                (static_camera.elapsed / static_camera.duration).clamp(0.0, 1.0),
                static_camera.easing,
                static_camera.easing_rate,
            )
        };
        let target = static_camera.target_position;
        let from = static_camera.from;
        let x = from[0] + (target[0] - from[0]) * progress;
        let y = from[1] + (target[1] - from[1]) * progress;
        self.static_camera_center = Some([
            if static_camera.control_x { x } else { self.camera_x },
            if static_camera.control_y { y } else { self.camera_y },
        ]);
    }

    fn advance_camera_shake(&mut self, dt_seconds: f64) {
        let Some(shake) = &mut self.shake else {
            self.camera_shake_offset = [0.0, 0.0];
            return;
        };
        shake.elapsed += dt_seconds;
        if shake.elapsed >= shake.duration {
            self.shake = None;
            self.camera_shake_offset = [0.0, 0.0];
            return;
        }
        shake.since_noise += dt_seconds;
        if shake.interval <= 0.0 || shake.since_noise >= shake.interval {
            shake.since_noise = 0.0;
            shake.noise_index = shake.noise_index.wrapping_add(1);
            let mut seed = self
                .random_state
                .wrapping_add(shake.noise_index.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            seed ^= seed >> 30;
            seed = seed.wrapping_mul(0xbf58_476d_1ce4_e5b9);
            seed ^= seed >> 27;
            seed = seed.wrapping_mul(0x94d0_49bb_1331_11eb);
            seed ^= seed >> 31;
            let x01 = ((seed & 0xffff_ffff) as f64) / 4_294_967_295.0;
            let y01 = (((seed >> 32) & 0xffff_ffff) as f64) / 4_294_967_295.0;
            self.camera_shake_offset = [
                (x01 * 2.0 - 1.0) * shake.strength,
                (y01 * 2.0 - 1.0) * shake.strength,
            ];
        }
    }

    fn advance_camera_tweens(&mut self, dt_seconds: f64) {
        let mut index = 0;
        while index < self.camera_tweens.len() {
            let tween = self.camera_tweens[index];
            self.camera_tweens[index].elapsed += dt_seconds;
            let linear = (self.camera_tweens[index].elapsed / tween.duration).clamp(0.0, 1.0);
            let progress = ease(linear, tween.easing, tween.easing_rate);
            let value = [
                tween.from[0] + (tween.to[0] - tween.from[0]) * progress,
                tween.from[1] + (tween.to[1] - tween.from[1]) * progress,
            ];
            match tween.kind {
                CameraTweenKind::Zoom => self.camera_transform.zoom = value[0].max(0.05),
                CameraTweenKind::Offset => self.camera_transform.offset = value,
                CameraTweenKind::Rotate => self.camera_transform.rotation_degrees = value[0],
            }
            if linear >= 1.0 {
                self.camera_tweens.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn start_object_tween(&mut self, trigger: &TriggerObject, kind: TweenKind) {
        let target_indices = self.target_indices(trigger.target_group);
        if target_indices.is_empty() {
            return;
        }
        let mut kind = kind;
        if trigger.duration <= 0.0
            && let TweenKind::TargetMove {
                target_group,
                center_group,
                target_player,
                direction,
                distance,
                axis,
            } = &kind
        {
            let target_position = if *target_player {
                Some([self.player_x, self.player_y])
            } else {
                self.center_of(*target_group)
            };
            let Some(center_position) = self.center_of(*center_group) else {
                return;
            };
            let Some(target_position) = target_position else {
                return;
            };
            let mut vector = [
                target_position[0] - center_position[0],
                target_position[1] - center_position[1],
            ];
            if *direction {
                let length = (vector[0] * vector[0] + vector[1] * vector[1]).sqrt();
                if length <= 0.0 {
                    return;
                }
                vector[0] *= *distance / length;
                vector[1] *= *distance / length;
            } else {
                match axis {
                    1 => vector[1] = 0.0,
                    2 => vector[0] = 0.0,
                    _ => {}
                }
            }
            kind = TweenKind::Move { delta: vector };
        }
        if trigger.duration <= 0.0 {
            let mut targets: Vec<TweenTarget> = target_indices
                .into_iter()
                .map(|index| TweenTarget {
                    index,
                    last_progress: 0.0,
                })
                .collect();
            self.apply_object_tween_step(&mut targets, &kind, 1.0);
            return;
        }
        self.tweens.push(Tween {
            owner_groups: trigger.groups.clone(),
            paused: false,
            elapsed: 0.0,
            auxiliary: [0.0, 0.0],
            duration: trigger.duration,
            easing: trigger.easing,
            easing_rate: trigger.easing_rate,
            targets: target_indices
                .into_iter()
                .map(|index| TweenTarget {
                    index,
                    last_progress: 0.0,
                })
                .collect(),
            kind,
        });
    }

    fn advance_tweens(&mut self, dt_seconds: f64, player_delta: [f64; 2], camera_delta: [f64; 2]) {
        let mut index = 0;
        while index < self.tweens.len() {
            if self.tweens[index].paused {
                index += 1;
                continue;
            }
            let tween = &mut self.tweens[index];
            tween.elapsed += dt_seconds;
            let linear_progress = (tween.elapsed / tween.duration).clamp(0.0, 1.0);
            let progress = ease(
                linear_progress,
                tween.easing,
                tween.easing_rate,
            );
            let mut targets = std::mem::take(&mut tween.targets);
            let kind = tween.kind.clone();
            match &kind {
                TweenKind::Alpha { group, from, to } => {
                    self.group_opacity
                        .insert(*group, from + (to - from) * progress);
                }
                TweenKind::Color { channel, from, to } => {
                    let current = self
                        .scene
                        .color_channels
                        .get(channel)
                        .copied()
                        .unwrap_or_default();
                    let live_to = if current.copy_id != 0 {
                        let source = self.color_channel(current.copy_id);
                        [
                            source.rgb[0],
                            source.rgb[1],
                            source.rgb[2],
                            if current.copy_opacity { source.opacity } else { to[3] },
                        ]
                    } else {
                        *to
                    };
                    self.scene.color_channels.insert(
                        *channel,
                        ColorChannelState {
                            rgb: [
                                from[0] + (live_to[0] - from[0]) * linear_progress,
                                from[1] + (live_to[1] - from[1]) * linear_progress,
                                from[2] + (live_to[2] - from[2]) * linear_progress,
                            ],
                            opacity: from[3] + (live_to[3] - from[3]) * linear_progress,
                            ..current
                        },
                    );
                }
                TweenKind::Lock { mask, mods } => {
                    if tween.elapsed <= tween.duration {
                        let dx = (if mask & 1 != 0 { player_delta[0] } else { 0.0 })
                            + (if mask & 4 != 0 { camera_delta[0] } else { 0.0 });
                        let dy = (if mask & 2 != 0 { player_delta[1] } else { 0.0 })
                            + (if mask & 8 != 0 { camera_delta[1] } else { 0.0 });
                        let movement = [dx * mods[0], dy * mods[1]];
                        if movement != [0.0, 0.0] {
                            for target in &targets {
                                let object = &mut self.scene.objects[target.index];
                                object.move_offset[0] += movement[0];
                                object.move_offset[1] += movement[1];
                            }
                        }
                    }
                }
                TweenKind::FollowPlayerY { factor, delay } => {
                    if tween.elapsed > *delay && tween.elapsed <= tween.duration {
                        let movement = player_delta[1] * factor;
                        if movement != 0.0 {
                            for target in &targets {
                                self.scene.objects[target.index].move_offset[1] += movement;
                            }
                        }
                    }
                }
                TweenKind::Follow { target_group, mods } => {
                    let target_indices: Vec<usize> = self
                        .scene
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(_, object)| object.groups.contains(target_group))
                        .map(|(index, _)| index)
                        .collect();
                    let center_index = target_indices
                        .iter()
                        .copied()
                        .find(|&index| self.scene.objects[index].group_parent)
                        .or(if target_indices.len() == 1 {
                            target_indices.first().copied()
                        } else {
                            None
                        });
                    if let Some(center_index) = center_index {
                        let center = self.scene.objects[center_index].transformed_position();
                        let movement = [
                            (center[0] - tween.auxiliary[0]) * mods[0],
                            (center[1] - tween.auxiliary[1]) * mods[1],
                        ];
                        for target in &mut targets {
                            let object = &mut self.scene.objects[target.index];
                            object.move_offset[0] += movement[0];
                            object.move_offset[1] += movement[1];
                        }
                        tween.auxiliary = center;
                    }
                }
                TweenKind::TargetMove {
                    target_group,
                    center_group,
                    target_player,
                    direction,
                    distance,
                    axis,
                } => {
                    let target_position = if *target_player {
                        Some([self.player_x, self.player_y])
                    } else {
                        self.center_of(*target_group)
                    };
                    if let (Some(target_position), Some(center_position)) =
                        (target_position, self.center_of(*center_group))
                    {
                        let last_progress = targets
                            .first()
                            .map_or(0.0, |target| target.last_progress);
                        let mut vector = [
                            target_position[0] - center_position[0],
                            target_position[1] - center_position[1],
                        ];
                        let step = if *direction {
                            let length = (vector[0] * vector[0] + vector[1] * vector[1]).sqrt();
                            if length <= 0.0 {
                                [0.0, 0.0]
                            } else {
                                vector[0] *= *distance / length;
                                vector[1] *= *distance / length;
                                let factor = progress - last_progress;
                                [vector[0] * factor, vector[1] * factor]
                            }
                        } else {
                            match axis {
                                1 => vector[1] = 0.0,
                                2 => vector[0] = 0.0,
                                _ => {}
                            }
                            let factor = if last_progress >= 1.0 {
                                0.0
                            } else {
                                (progress - last_progress) / (1.0 - last_progress)
                            };
                            [vector[0] * factor, vector[1] * factor]
                        };
                        for target in &mut targets {
                            let object = &mut self.scene.objects[target.index];
                            object.move_offset[0] += step[0];
                            object.move_offset[1] += step[1];
                            target.last_progress = progress;
                        }
                    }
                }
                _ => self.apply_object_tween_step(&mut targets, &kind, progress),
            }
            let finished = linear_progress >= 1.0;
            let tween = &mut self.tweens[index];
            tween.targets = targets;
            if finished {
                self.tweens.remove(index);
                self.effect_candidates_dirty = true;
            } else {
                index += 1;
            }
        }
    }

    fn apply_object_tween_step(
        &mut self,
        targets: &mut [TweenTarget],
        kind: &TweenKind,
        progress: f64,
    ) {
        for target in targets {
            let object = &mut self.scene.objects[target.index];
            match kind {
                TweenKind::Move { delta } => {
                    let delta_progress = progress - target.last_progress;
                    object.move_offset[0] += delta[0] * delta_progress;
                    object.move_offset[1] += delta[1] * delta_progress;
                    target.last_progress = progress;
                }
                TweenKind::Rotate { degrees } => {
                    let delta_progress = progress - target.last_progress;
                    object.rotation_offset += degrees * delta_progress;
                    target.last_progress = progress;
                }
                TweenKind::Scale { scale } => {
                    let numerator = [
                        1.0 + (scale[0] - 1.0) * progress,
                        1.0 + (scale[1] - 1.0) * progress,
                    ];
                    let denominator = [
                        1.0 + (scale[0] - 1.0) * target.last_progress,
                        1.0 + (scale[1] - 1.0) * target.last_progress,
                    ];
                    if numerator[0].abs() < 0.01 || numerator[1].abs() < 0.01 {
                        continue;
                    }
                    target.last_progress = progress;
                    for axis in 0..2 {
                        let denominator = if denominator[axis].abs() < 0.01 {
                            if denominator[axis] < 0.0 { -0.01 } else { 0.01 }
                        } else {
                            denominator[axis]
                        };
                        object.scale_multiplier[axis] *= numerator[axis] / denominator;
                    }
                }
                TweenKind::Alpha { .. }
                | TweenKind::Color { .. }
                | TweenKind::Lock { .. }
                | TweenKind::TargetMove { .. }
                | TweenKind::Follow { .. }
                | TweenKind::FollowPlayerY { .. } => {}
            }
        }
    }
}

#[cfg(test)]
mod tests;
