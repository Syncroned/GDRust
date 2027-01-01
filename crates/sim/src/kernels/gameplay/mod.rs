use crate::level::{
    DualPortal, DynamicCollisionBinding, DynamicCollisionShape, MirrorPortal, ModePortal,
    SpeedPortal, TeleportPortal, ToggleOrb, Collectible,
};
use crate::world::{
    SolidBox,
    CollisionList, ForceObject, GravityPortal, PadKind, SizePortal, boxes_overlap, player_mode_outer_box_scaled,
};
use crate::{
    BallKernel, CubeKernel, GameMode, InputState, PhysicsKernel, PlatformerMotion, PlayerSpeed, PlayerState,
    RobotKernel, ShipKernel, SpiderKernel, SwingKernel, UfoKernel, WaveKernel,
};

fn ring_boxes_overlap(a: SolidBox, b: SolidBox) -> bool {
    // CCRect::intersectsRect treats exact edge contact as intersection. Ring activation
    // relies on that boundary-inclusive behavior at scaled contact extremes.
    a.left <= b.right && a.right >= b.left && a.bottom <= b.top && a.top >= b.bottom
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DynamicInteractionBaseline {
    mode_portals: usize,
    speed_portals: usize,
    gravity_portals: usize,
    size_portals: usize,
    teleport_portals: usize,
    toggle_orbs: usize,
    collectibles: usize,
    dual_portals: usize,
    mirror_portals: usize,
    force_objects: usize,
    pads: usize,
    rings: usize,
}

/// Dispatching kernel for mode-specific player movement and mode-portal transitions.
///
/// Static rectangular object collision is currently oracle-validated only for cube gameplay.
/// The dispatcher still exposes all modes so open-level mode transitions can be tested without
/// silently discarding portal objects.
#[derive(Debug, Clone, PartialEq)]
pub struct GameplayKernel {
    pub cube: CubeKernel,
    pub ship: ShipKernel,
    pub ball: BallKernel,
    pub ufo: UfoKernel,
    pub wave: WaveKernel,
    pub robot: RobotKernel,
    pub spider: SpiderKernel,
    pub swing: SwingKernel,
    platformer_motion: PlatformerMotion,
    secondary_platformer_motion: PlatformerMotion,
    ring_base_velocity_per_frame: f64,
    pub mode_portals: Vec<ModePortal>,
    pub speed_portals: Vec<SpeedPortal>,
    pub gravity_portals: Vec<GravityPortal>,
    pub size_portals: Vec<SizePortal>,
    pub dash_stops: CollisionList,
    pub teleport_portals: Vec<TeleportPortal>,
    pub toggle_orbs: Vec<ToggleOrb>,
    pub toggle_orb_activations: Vec<(i32, bool)>,
    pub collectibles: Vec<Collectible>,
    pub collectible_activations: Vec<(usize, i32)>,
    pub checkpoints: Vec<crate::world::SolidBox>,
    checkpoint_activated: Vec<bool>,
    /// Index of a checkpoint object first overlapped during the latest step, drained by the
    /// level runtime to place a practice checkpoint.
    pub newly_activated_checkpoint: Option<usize>,
    pub teleport_camera_ease: bool,
    pub dual_portals: Vec<DualPortal>,
    pub mirror_portals: Vec<MirrorPortal>,
    pub force_objects: Vec<ForceObject>,
    pub dynamic_bindings: Vec<DynamicCollisionBinding>,
    pub mirrored: bool,
    /// Independent movement kernels for the companion player. Gameplay-level object interaction
    /// remains primary-player-only until dual object collision is reverse-engineered further.
    pub secondary_cube: CubeKernel,
    pub secondary_ship: ShipKernel,
    pub secondary_ball: BallKernel,
    pub secondary_ufo: UfoKernel,
    pub secondary_wave: WaveKernel,
    pub secondary_robot: RobotKernel,
    pub secondary_spider: SpiderKernel,
    pub secondary_swing: SwingKernel,
    teleport_latches: Vec<bool>,
    teleport_touched: Vec<bool>,
    teleport_input_consumed: bool,
    teleport_rand_state: u32,
    secondary_teleport_latches: Vec<bool>,
    secondary_teleport_touched: Vec<bool>,
    secondary_teleport_input_consumed: bool,
    toggle_orb_latches: Vec<bool>,
    collectible_collected: Vec<bool>,
    toggle_orb_input_consumed: bool,
    dual_latches: Vec<bool>,
    active_mode: GameMode,
    secondary_active_mode: GameMode,
    noncube_pad_latches: Vec<bool>,
    dynamic_interaction_baseline: Option<DynamicInteractionBaseline>,
    dynamic_transform_cache: crate::dynamic_collision::DynamicTransformCache,
    dynamic_candidate_marks: Vec<u32>,
    dynamic_candidate_generation: u32,
    noncube_ring_input_consumed: bool,
    platformer_vehicle_ground_latch: bool,
    noncube_platformer_dash_input_consumed: bool,
    noncube_touched_rings: Vec<bool>,
    noncube_on_slope: bool,
    noncube_last_slope_target: f64,
    noncube_slope_cap_cooldown: u8,
    noncube_slope_ascending: bool,
    noncube_slope_contact_ticks: u32,
    noncube_slope_grace_ticks: u32,
    flying_touched_rings: Vec<bool>,
    previous_jump_held: bool,
    previous_player2_jump_held: bool,
    pre_mode_upside_down: bool,
    force_pending: [f64; 2],
    force_ids_this_tick: std::collections::HashSet<i32>,
}

impl Default for GameplayKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

struct TeleportCollisionContext<'a> {
    latches: &'a mut Vec<bool>,
    touched: &'a mut Vec<bool>,
    input_consumed: &'a mut bool,
    input_held: bool,
    fresh_press: bool,
    pre_movement: bool,
    ordinary_action_available: bool,
    secondary_player: bool,
}

fn collide_teleport_portals_for_mode(
    state: &mut PlayerState,
    active_mode: GameMode,
    teleport_portals: &[crate::level::TeleportPortal],
    context: &mut TeleportCollisionContext<'_>,
    teleport_rand_state: &mut u32,
) -> (bool, bool, bool) {
    if context.latches.len() != teleport_portals.len() {
        context.latches.resize(teleport_portals.len(), false);
    }
    if context.touched.len() != teleport_portals.len() {
        context.touched.resize(teleport_portals.len(), false);
    }
    let mut activated = false;
    let mut activated_orb = false;
    let mut camera_ease = false;
    for index in 0..teleport_portals.len() {
        let portal = &teleport_portals[index];
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, active_mode);
        let overlapping = crate::world::ring_boxes_overlap(outer, portal.collision);
        if !overlapping {
            context.latches[index] = false;
            if !context.pre_movement {
                context.touched[index] = false;
            }
            continue;
        }
        if portal.orb {
            if active_mode == GameMode::Wave && !context.pre_movement {
                context.touched[index] = true;
                continue;
            }
            let can_activate = context.input_held && !*context.input_consumed;
            let ordering_matches = if context.pre_movement {
                context.fresh_press && context.touched[index]
            } else if context.fresh_press {
                if context.secondary_player {
                    context.touched[index]
                        && matches!(
                            active_mode,
                            GameMode::Cube | GameMode::Ball | GameMode::Robot | GameMode::Spider
                        )
                } else {
                    active_mode == GameMode::Spider
                        && !context.touched[index]
                        && !context.ordinary_action_available
                }
            } else {
                !context.touched[index]
                    && (!context.secondary_player
                        || matches!(
                            active_mode,
                            GameMode::Cube | GameMode::Ball | GameMode::Robot | GameMode::Spider
                        ))
            };
            if !can_activate || !ordering_matches {
                if !context.pre_movement {
                    context.touched[index] = true;
                }
                continue;
            }
        } else if context.pre_movement || context.latches[index] {
            continue;
        }
        let center_x = (portal.collision.left + portal.collision.right) * 0.5;
        let center_y = (portal.collision.bottom + portal.collision.top) * 0.5;
        let offset_x = if portal.preserve_entry_offset {
            state.x - center_x
        } else {
            0.0
        };
        let offset_y = if portal.preserve_entry_offset {
            state.y - center_y
        } else {
            0.0
        };
        let (target_x, target_y) = if portal.target_candidates.is_empty() {
            (portal.target_x, portal.target_y)
        } else {
            let count = portal.target_candidates.len();
            let index = if count == 1 {
                0
            } else {
                let value = crate::teleport_rand::advance_teleport_rand(teleport_rand_state);
                if value == 32767 {
                    0
                } else {
                    count * value as usize / 32767
                }
            };
            let candidate = portal.target_candidates[index];
            (Some(candidate[0]), Some(candidate[1]))
        };
        state.x = if portal.keep_x {
            state.x
        } else {
            target_x.map_or(state.x, |x| x + offset_x)
        };
        state.y = if portal.keep_y {
            state.y
        } else {
            target_y.map_or(state.y, |y| y + offset_y)
        };
        let target_gravity = match portal.gravity_mode {
            1 => Some(false),
            2 => Some(true),
            3 => Some(!state.upside_down),
            _ => None,
        };
        if let Some(target) = target_gravity
            && target != state.upside_down
        {
            state.upside_down = target;
            state.velocity_y *= 0.5;
            state.on_ground = false;
        }
        if active_mode != GameMode::Cube {
            state.on_ground = false;
        }
        if portal.orb {
            context.touched[index] = false;
            *context.input_consumed = true;
            activated_orb = true;
        } else {
            context.latches[index] = true;
        }
        activated = true;
        camera_ease |= portal.smooth_camera_ease;
    }
    (activated, camera_ease, activated_orb)
}

impl GameplayKernel {
    pub fn normal_speed() -> Self {
        Self {
            cube: CubeKernel::normal_speed(),
            ship: ShipKernel::normal_speed(),
            ball: BallKernel::normal_speed(),
            ufo: UfoKernel::normal_speed(),
            wave: WaveKernel::normal_speed(),
            robot: RobotKernel::normal_speed(),
            spider: SpiderKernel::normal_speed(),
            swing: SwingKernel::normal_speed(),
            platformer_motion: PlatformerMotion::default(),
            secondary_platformer_motion: PlatformerMotion::default(),
            ring_base_velocity_per_frame: PlayerSpeed::Normal.ring_jump_velocity(),
            mode_portals: Vec::new(),
            speed_portals: Vec::new(),
            gravity_portals: Vec::new(),
            size_portals: Vec::new(),
            dash_stops: CollisionList::default(),
            teleport_portals: Vec::new(),
            toggle_orbs: Vec::new(),
            toggle_orb_activations: Vec::new(),
            collectibles: Vec::new(),
            collectible_activations: Vec::new(),
            checkpoints: Vec::new(),
            checkpoint_activated: Vec::new(),
            newly_activated_checkpoint: None,
            teleport_camera_ease: false,
            dual_portals: Vec::new(),
            mirror_portals: Vec::new(),
            force_objects: Vec::new(),
            dynamic_bindings: Vec::new(),
            mirrored: false,
            secondary_cube: CubeKernel::normal_speed(),
            secondary_ship: ShipKernel::normal_speed(),
            secondary_ball: BallKernel::normal_speed(),
            secondary_ufo: UfoKernel::normal_speed(),
            secondary_wave: WaveKernel::normal_speed(),
            secondary_robot: RobotKernel::normal_speed(),
            secondary_spider: SpiderKernel::normal_speed(),
            secondary_swing: SwingKernel::normal_speed(),
            teleport_latches: Vec::new(),
            teleport_touched: Vec::new(),
            teleport_input_consumed: false,
            // The original layer constructor consumes 2000 values from the initially
            // zeroed MSVC-style global rand state before gameplay target selection.
            teleport_rand_state: crate::teleport_rand::initial_teleport_rand_state(),
            secondary_teleport_latches: Vec::new(),
            secondary_teleport_touched: Vec::new(),
            secondary_teleport_input_consumed: false,
            toggle_orb_latches: Vec::new(),
            collectible_collected: Vec::new(),
            toggle_orb_input_consumed: false,
            dual_latches: Vec::new(),
            active_mode: GameMode::Cube,
            secondary_active_mode: GameMode::Cube,
            noncube_pad_latches: Vec::new(),
            dynamic_interaction_baseline: None,
            dynamic_transform_cache: Vec::new(),
            dynamic_candidate_marks: Vec::new(),
            dynamic_candidate_generation: 0,
            noncube_ring_input_consumed: false,
            platformer_vehicle_ground_latch: false,
            noncube_platformer_dash_input_consumed: false,
            noncube_touched_rings: Vec::new(),
            noncube_on_slope: false,
            noncube_last_slope_target: 0.0,
            noncube_slope_cap_cooldown: 0,
            noncube_slope_ascending: false,
            noncube_slope_contact_ticks: 0,
            noncube_slope_grace_ticks: 0,
            flying_touched_rings: Vec::new(),
            previous_jump_held: false,
            previous_player2_jump_held: false,
            pre_mode_upside_down: false,
            force_pending: [0.0, 0.0],
            force_ids_this_tick: std::collections::HashSet::new(),
        }
    }

    pub fn set_platformer(&mut self, platformer: bool) {
        self.platformer_motion.set_enabled(platformer);
        self.secondary_platformer_motion.set_enabled(platformer);
        for kernel in [
            &mut self.cube,
            &mut self.secondary_cube,
        ] {
            kernel.set_platformer(platformer);
        }
        for kernel in [
            &mut self.ship,
            &mut self.secondary_ship,
        ] {
            kernel.set_platformer(platformer);
        }
        for kernel in [
            &mut self.ball,
            &mut self.secondary_ball,
        ] {
            kernel.set_platformer(platformer);
        }
        for kernel in [
            &mut self.ufo,
            &mut self.secondary_ufo,
        ] {
            kernel.set_platformer(platformer);
        }
        for kernel in [
            &mut self.wave,
            &mut self.secondary_wave,
        ] {
            kernel.set_platformer(platformer);
        }
        for kernel in [
            &mut self.robot,
            &mut self.secondary_robot,
        ] {
            kernel.set_platformer(platformer);
        }
        for kernel in [
            &mut self.spider,
            &mut self.secondary_spider,
        ] {
            kernel.set_platformer(platformer);
        }
        for kernel in [
            &mut self.swing,
            &mut self.secondary_swing,
        ] {
            kernel.set_platformer(platformer);
        }
    }

    pub fn release_platformer_directions(&mut self, primary: bool, secondary: bool) {
        if primary {
            self.platformer_motion.release_directions();
            self.cube.release_platformer_directions();
            self.ship.release_platformer_directions();
            self.ball.release_platformer_directions();
            self.ufo.release_platformer_directions();
            self.wave.release_platformer_directions();
            self.robot.release_platformer_directions();
            self.spider.release_platformer_directions();
            self.swing.release_platformer_directions();
        }
        if secondary {
            self.secondary_platformer_motion.release_directions();
            self.secondary_cube.release_platformer_directions();
            self.secondary_ship.release_platformer_directions();
            self.secondary_ball.release_platformer_directions();
            self.secondary_ufo.release_platformer_directions();
            self.secondary_wave.release_platformer_directions();
            self.secondary_robot.release_platformer_directions();
            self.secondary_spider.release_platformer_directions();
            self.secondary_swing.release_platformer_directions();
        }
    }

    /// Synchronize trigger-controlled solid and hazard geometry into every mode kernel.
    ///
    /// Static geometry remains in each kernel's broad-phase list; only grouped objects are
    /// rebuilt here. Rotated rectangles are still represented by their axis-aligned bases.
    pub fn sync_dynamic_collision(
        &mut self,
        scene: &crate::triggers::TriggerScene,
        player_x: f64,
        candidates: Option<&[usize]>,
    ) {
        if self.dynamic_bindings.is_empty() {
            return;
        }
        let baseline = self.dynamic_interaction_baseline.unwrap_or(DynamicInteractionBaseline {
            mode_portals: self.mode_portals.len(),
            speed_portals: self.speed_portals.len(),
            gravity_portals: self.gravity_portals.len(),
            size_portals: self.size_portals.len(),
            teleport_portals: self.teleport_portals.len(),
            toggle_orbs: self.toggle_orbs.len(),
            collectibles: self.collectibles.len(),
            dual_portals: self.dual_portals.len(),
            mirror_portals: self.mirror_portals.len(),
            force_objects: self.force_objects.len(),
            pads: self.cube.pads.len(),
            rings: self.cube.rings.len(),
        });
        self.dynamic_interaction_baseline = Some(baseline);
        self.mode_portals.truncate(baseline.mode_portals);
        self.speed_portals.truncate(baseline.speed_portals);
        self.gravity_portals.truncate(baseline.gravity_portals);
        self.size_portals.truncate(baseline.size_portals);
        self.teleport_portals.truncate(baseline.teleport_portals);
        self.toggle_orbs.truncate(baseline.toggle_orbs);
        self.collectibles.truncate(baseline.collectibles);
        self.collectible_collected.truncate(baseline.collectibles);
        self.dual_portals.truncate(baseline.dual_portals);
        self.mirror_portals.truncate(baseline.mirror_portals);
        self.force_objects.truncate(baseline.force_objects);
        self.cube.pads.truncate(baseline.pads);
        self.cube.rings.truncate(baseline.rings);
        self.dash_stops.clear_dynamic();
        self.cube.slopes.clear_dynamic();
        self.secondary_cube.slopes.clear_dynamic();
        self.spider.spider_pads.clear_dynamic();
        self.spider.spider_orbs.clear_dynamic();
        self.secondary_spider.spider_pads.clear_dynamic();
        self.secondary_spider.spider_orbs.clear_dynamic();
        let mut template_solids = CollisionList::default();
        let mut template_hazards = CollisionList::default();
        self.dynamic_candidate_generation = self.dynamic_candidate_generation.wrapping_add(1);
        let generation = self.dynamic_candidate_generation.max(1);
        if let Some(candidates) = candidates {
            let len = candidates
                .iter()
                .copied()
                .max()
                .unwrap_or(0)
                .max(self.dynamic_candidate_marks.len().saturating_sub(1))
                + 1;
            self.dynamic_candidate_marks.resize(len, 0);
            for ordinal in candidates {
                self.dynamic_candidate_marks[*ordinal] = generation;
            }
        }
        for binding in &self.dynamic_bindings {
            let binding_marked = |ordinal| {
                self.dynamic_candidate_marks
                    .get(ordinal)
                    .is_some_and(|mark| *mark == generation)
            };
            let refresh = candidates.is_none_or(|_| {
                binding_marked(binding.ordinal)
                    || match binding.shape {
                        DynamicCollisionShape::TeleportPortal { target_group, .. } if target_group != 0 => {
                            scene
                                .group_objects
                                .get(&target_group)
                                .into_iter()
                                .flatten()
                                .filter_map(|index| scene.objects.get(*index))
                                .any(|object| binding_marked(object.ordinal))
                        }
                        _ => false,
                    }
            });
            let Some(([x, level_y], [scale_x, scale_y], rotation)) =
                crate::dynamic_collision::cached_transformed_binding(
                    binding,
                    scene,
                    &mut self.dynamic_transform_cache,
                    refresh,
                )
            else {
                continue;
            };
            let collision = SolidBox::from_level_center(
                x,
                level_y,
                binding.width * scale_x.abs(),
                binding.height * scale_y.abs(),
            );
            let mut width = binding.width * scale_x.abs();
            let mut height = binding.height * scale_y.abs();
            let quarter_turns = (rotation / 90.0).round() as i64;
            let quarter_rotation = (rotation - quarter_turns as f64 * 90.0).abs() < 0.000_001;
            if quarter_rotation && quarter_turns.rem_euclid(2) == 1 {
                std::mem::swap(&mut width, &mut height);
            }
            if x + width * 0.5 < player_x - 1000.0 || x - width * 0.5 > player_x + 1000.0 {
                continue;
            }
            let center_x = (collision.left + collision.right) * 0.5;
            match binding.shape {
                DynamicCollisionShape::Solid { breakable, ice } => {
                    if scale_x >= 0.0 && scale_y >= 0.0 {
                        template_solids.push_dynamic(
                            SolidBox::from_level_center(x, level_y, width, height)
                                .with_breakable(breakable)
                                .with_ice(ice),
                        );
                    }
                }
                DynamicCollisionShape::HazardRect => {
                    template_hazards.push_dynamic(crate::world::HazardObject::Rect(
                        SolidBox::from_level_center(x, level_y, width, height),
                    ));
                }
                DynamicCollisionShape::HazardCircle { radius } => {
                    let dynamic_radius = radius * scale_x.max(scale_y);
                    if dynamic_radius > 0.0 {
                        template_hazards.push_dynamic(crate::world::HazardObject::Circle(
                            crate::world::CircularHazard::from_level_center(x, level_y, dynamic_radius),
                        ));
                    }
                }
                DynamicCollisionShape::ModePortal(mode) => {
                    self.mode_portals.push(ModePortal { collision, mode });
                }
                DynamicCollisionShape::SpeedPortal(speed) => {
                    self.speed_portals.push(SpeedPortal {
                        x: center_x,
                        collision,
                        speed,
                    });
                }
                DynamicCollisionShape::Pad(kind) => {
                    self.cube.pads.push(crate::world::JumpPad { kind, collision });
                }
                DynamicCollisionShape::Ring {
                    kind,
                    rotation_degrees,
                    dash,
                } => {
                    self.cube.rings.push(crate::world::JumpRing {
                        kind,
                        collision,
                        rotation_degrees,
                        dash,
                    });
                }
                DynamicCollisionShape::GravityPortal { inverse, toggle } => {
                    self.gravity_portals.push(GravityPortal {
                        inverse,
                        toggle,
                        collision,
                    });
                }
                DynamicCollisionShape::SizePortal { mini } => {
                    self.size_portals.push(SizePortal { mini, collision });
                }
                DynamicCollisionShape::SpiderPad { facing_down } => {
                    let object = crate::world::OrientedCollisionObject {
                        collision,
                        facing_down,
                    };
                    self.spider.spider_pads.push_dynamic(object);
                    self.secondary_spider.spider_pads.push_dynamic(object);
                }
                DynamicCollisionShape::SpiderOrb { facing_down } => {
                    let object = crate::world::OrientedCollisionObject {
                        collision,
                        facing_down,
                    };
                    self.spider.spider_orbs.push_dynamic(object);
                    self.secondary_spider.spider_orbs.push_dynamic(object);
                }
                DynamicCollisionShape::Slope => {
                    let slope = crate::world::SlopeObject { bounds: collision, direction: 0 };
                    self.cube.slopes.push_dynamic(slope);
                    self.secondary_cube.slopes.push_dynamic(slope);
                }
                DynamicCollisionShape::TeleportPortal {
                    target_x,
                    target_y,
                    target_group,
                    preserve_entry_offset,
                    keep_x,
                    keep_y,
                    gravity_mode,
                    smooth_camera_ease,
                    orb,
                } => {
                    let target_candidates = if target_group == 0 {
                        Vec::new()
                    } else {
                        scene
                            .group_objects
                            .get(&target_group)
                            .into_iter()
                            .flatten()
                            .filter_map(|index| scene.objects.get(*index))
                            .filter(|object| object.ordinal != binding.ordinal)
                            .map(|object| {
                                let [x, y] = object.transformed_position();
                                [x, y + 90.0]
                            })
                            .collect()
                    };
                    self.teleport_portals.push(TeleportPortal {
                        collision,
                        target_x,
                        target_y,
                        target_candidates,
                        preserve_entry_offset,
                        keep_x,
                        keep_y,
                        gravity_mode,
                        smooth_camera_ease,
                        orb,
                    });
                }
                DynamicCollisionShape::ToggleOrb {
                    target_group,
                    activate_group,
                } => self.toggle_orbs.push(ToggleOrb {
                    collision,
                    target_group,
                    activate_group,
                }),
                DynamicCollisionShape::ForceObject {
                    radius,
                    rotation_degrees,
                    force,
                    min_force,
                    max_force,
                    relative,
                    use_range,
                    force_id,
                    flipped_vertical,
                } => {
                    self.force_objects.push(ForceObject {
                        collision: SolidBox::from_level_center(x, level_y, width, height),
                        radius: radius * scale_x.abs().max(scale_y.abs()),
                        rotation_degrees: rotation_degrees + rotation,
                        force,
                        min_force,
                        max_force,
                        relative,
                        use_range,
                        force_id,
                        flipped_vertical,
                    });
                }
                DynamicCollisionShape::Collectible { item_id } => {
                    self.collectibles.push(Collectible {
                        collision,
                        ordinal: binding.ordinal,
                        item_id,
                    });
                    self.collectible_collected.push(false);
                }
                DynamicCollisionShape::DashStop => self.dash_stops.push_dynamic(collision),
                DynamicCollisionShape::DualPortal { exit } => {
                    self.dual_portals.push(DualPortal { collision, exit });
                }
                DynamicCollisionShape::MirrorPortal { mirrored } => {
                    self.mirror_portals.push(MirrorPortal { collision, mirrored });
                }
            }
        }
        macro_rules! sync_kernel {
            ($kernel:expr) => {
                $kernel.solids.copy_dynamic_from(&template_solids);
                $kernel.hazards.copy_dynamic_from(&template_hazards);
            };
        }
        sync_kernel!(self.cube);
        sync_kernel!(self.ship);
        sync_kernel!(self.ball);
        sync_kernel!(self.ufo);
        sync_kernel!(self.wave);
        sync_kernel!(self.robot);
        sync_kernel!(self.spider);
        sync_kernel!(self.swing);
        sync_kernel!(self.secondary_cube);
        sync_kernel!(self.secondary_ship);
        sync_kernel!(self.secondary_ball);
        sync_kernel!(self.secondary_ufo);
        sync_kernel!(self.secondary_wave);
        sync_kernel!(self.secondary_robot);
        sync_kernel!(self.secondary_spider);
        sync_kernel!(self.secondary_swing);
    }


    pub fn set_start_mode(&mut self, state: &mut PlayerState, mode: GameMode) {
        self.active_mode = mode;
        Self::enter_mode(state, mode);
    }

    pub fn set_speed(&mut self, speed: PlayerSpeed) {
        self.ring_base_velocity_per_frame = speed.ring_jump_velocity();
        self.cube.set_speed(speed);
        self.secondary_cube.set_speed(speed);
        let units = speed.units_per_second();
        self.ship.speed_units_per_second = units;
        self.secondary_ship.speed_units_per_second = units;
        self.ball.speed_units_per_second = units;
        self.secondary_ball.speed_units_per_second = units;
        self.ball.flip_velocity = speed.ball_flip_velocity();
        self.secondary_ball.flip_velocity = speed.ball_flip_velocity();
        self.ufo.speed_units_per_second = units;
        self.secondary_ufo.speed_units_per_second = units;
        self.wave.speed_units_per_second = units;
        self.secondary_wave.speed_units_per_second = units;
        self.wave.wave_frame_velocity = speed.wave_velocity();
        self.secondary_wave.wave_frame_velocity = speed.wave_velocity();
        self.robot.speed_units_per_second = units;
        self.secondary_robot.speed_units_per_second = units;
        self.robot.jump_velocity = speed.robot_jump_velocity();
        self.secondary_robot.jump_velocity = speed.robot_jump_velocity();
        self.robot.gravity_per_frame = speed.robot_gravity();
        self.secondary_robot.gravity_per_frame = speed.robot_gravity();
        self.spider.speed_units_per_second = units;
        self.secondary_spider.speed_units_per_second = units;
        self.swing.speed_units_per_second = units;
        self.secondary_swing.speed_units_per_second = units;
    }

    /// Mode-dependent `getBumpMod`/`propellPlayer` impulse scale reconstructed from 2.2
    /// decompilation and validated against the cross-mode pad oracle.
    fn pad_impulse(mode: GameMode, kind: PadKind, scale: f64, upside_down: bool) -> f64 {
        let coefficient = match kind {
            PadKind::Yellow => 1.0,
            PadKind::Pink => match mode {
                GameMode::Ship => 0.35,
                GameMode::Ufo => 0.4,
                GameMode::Ball | GameMode::Spider => 0.7,
                _ => 0.65,
            },
            PadKind::Gravity => 0.4,
            PadKind::Red => match mode {
                GameMode::Ship => 0.63,
                GameMode::Ufo => 0.6,
                _ => 1.25,
            },
        };
        let scale_modifier = if scale == 1.0 { 1.0 } else { 0.8 };
        let mode_modifier = if matches!(mode, GameMode::Ball | GameMode::Spider | GameMode::Swing) {
            0.6
        } else {
            1.0
        };
        let magnitude = coefficient * 16.0 * scale_modifier * mode_modifier;
        if upside_down { -magnitude } else { magnitude }
    }

    fn noncube_pad_overlap(&self, state: &PlayerState) -> bool {
        if matches!(self.active_mode, GameMode::Cube) || self.cube.pads.is_empty() {
            return false;
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        self.cube.pads.iter().any(|pad| {
            pad.kind == PadKind::Yellow
                && matches!(
                    self.active_mode,
                    GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
                )
                && boxes_overlap(outer, pad.collision)
        })
    }

    /// Non-gravity pads restore their impulse for the whole geometric overlap rather than
    /// for a fixed timer. Yellow pads additionally use the flying-mode boost-motion quirk
    /// documented in RESEARCH.md.
    fn collide_noncube_pads(&mut self, state: &mut PlayerState) {
        if matches!(self.active_mode, GameMode::Cube) || state.dead || self.cube.pads.is_empty() {
            state.pad_boosted = false;
            state.pad_gravity_suppressed = false;
            return;
        }
        if self.noncube_pad_latches.len() != self.cube.pads.len() {
            self.noncube_pad_latches.resize(self.cube.pads.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let mut boost_overlapping = false;
        for index in 0..self.cube.pads.len() {
            let pad = self.cube.pads[index];
            let overlapping = boxes_overlap(outer, pad.collision);
            if overlapping {
                state.on_ground = false;
            }
            boost_overlapping |= overlapping
                && pad.kind == PadKind::Yellow
                && matches!(
                    self.active_mode,
                    GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
                );
            if overlapping && !self.noncube_pad_latches[index] {
                if pad.kind == PadKind::Gravity {
                    state.upside_down = !state.upside_down;
                }
                state.velocity_y =
                    Self::pad_impulse(self.active_mode, pad.kind, state.scale, state.upside_down);
                if pad.kind == PadKind::Gravity {
                    state.velocity_y = -state.velocity_y;
                }
                state.on_ground = false;
                self.cube.activation_events.push((
                    (pad.collision.left + pad.collision.right) * 0.5,
                    (pad.collision.bottom + pad.collision.top) * 0.5,
                    1,
                ));
            } else if overlapping && pad.kind != PadKind::Gravity {
                state.velocity_y =
                    Self::pad_impulse(self.active_mode, pad.kind, state.scale, state.upside_down);
            }
            self.noncube_pad_latches[index] = overlapping;
        }
        if state.pad_boosted
            && !boost_overlapping
            && matches!(
                self.active_mode,
                GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
            )
        {
            state.velocity_y = state.velocity_y.clamp(-8.0, 8.0);
        }
        state.pad_boosted = boost_overlapping;
        state.pad_gravity_suppressed = boost_overlapping;
        if self.active_mode == GameMode::Wave
            && !boost_overlapping
            && state.velocity_y < 0.0
            && state.y <= self.wave.floor_center_y
        {
            state.on_ground = true;
        }
    }


    fn start_noncube_platformer_dash(state: &mut PlayerState, ring: crate::world::JumpRing) {
        let radians = -ring.rotation_degrees.to_radians();
        let magnitude = ring.dash.speed * 5.77;
        let mut force_x = radians.cos() * magnitude;
        let mut force_y = radians.sin() * magnitude;
        if state.upside_down {
            std::mem::swap(&mut force_x, &mut force_y);
        }
        state.dash_force_x_per_frame = force_x;
        state.dash_force_y_per_frame = force_y;
        state.dash_end_boost = ring.dash.end_boost;
        state.dash_max_duration = ring.dash.max_duration;
        state.dash_elapsed_seconds = 0.0;
        state.dash_stop_slide = ring.dash.stop_slide;
        state.dash_allow_collide = ring.dash.allow_collide;
        state.dash_slope = crate::world::nonplatformer_dash_slope(ring.rotation_degrees);
        state.dashing = true;
        state.velocity_y = force_y;
        state.on_ground = false;
    }

    fn stop_noncube_platformer_dash(&mut self, state: &mut PlayerState) {
        state.dashing = false;
        if state.dash_stop_slide {
            self.platformer_motion.stop_slide();
        }
        self.platformer_motion.x_velocity_per_frame *= state.dash_end_boost;
        state.velocity_y *= state.dash_end_boost;
        state.dash_force_x_per_frame *= state.dash_end_boost;
        state.dash_force_y_per_frame *= state.dash_end_boost;
    }

    /// Dash rings use the same pre-movement `pushButton` ordering as flying rings once
    /// contact has been registered on a prior update. Their immediate vertical pinning is
    /// observable on the activation tick, unlike ordinary impulse rings.
    fn activate_noncube_dash_rings(&mut self, state: &mut PlayerState, input: InputState) {
        if !matches!(
            self.active_mode,
            GameMode::Robot | GameMode::Ball | GameMode::Spider
        ) || state.dead
            || self.cube.rings.is_empty()
        {
            return;
        }
        if self.noncube_touched_rings.len() != self.cube.rings.len() {
            self.noncube_touched_rings
                .resize(self.cube.rings.len(), false);
        }
        if !input.jump_held || self.previous_jump_held || self.noncube_ring_input_consumed {
            return;
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let mut activated_index = None;
        for (index, ring) in self.cube.rings.iter().enumerate() {
            if matches!(ring.kind, crate::world::RingKind::Dash | crate::world::RingKind::GravityDash)
                && ring_boxes_overlap(outer, ring.collision)
                && self.noncube_touched_rings[index]
            {
                activated_index = Some(index);
                break;
            }
        }
        let Some(index) = activated_index else {
            return;
        };
        let ring = self.cube.rings[index];
        if self.platformer_motion.enabled {
            if ring.kind == crate::world::RingKind::GravityDash {
                state.upside_down = !state.upside_down;
                state.velocity_y *= 0.5;
            }
            Self::start_noncube_platformer_dash(state, ring);
            self.platformer_motion.reset_friction_timing();
            self.platformer_motion.start_slide();
        } else {
            match ring.kind {
                crate::world::RingKind::Dash => {
                    state.velocity_y = 0.0;
                    state.dash_slope = crate::world::nonplatformer_dash_slope(
                        ring.rotation_degrees,
                    );
                    state.dashing = true;
                }
                crate::world::RingKind::GravityDash => {
                    state.upside_down = !state.upside_down;
                    state.velocity_y = 0.0;
                    state.dash_slope = crate::world::nonplatformer_dash_slope(
                        ring.rotation_degrees,
                    );
                    state.dashing = true;
                }
                _ => unreachable!(),
            }
            state.on_ground = false;
        }
        self.noncube_ring_input_consumed = true;
        match self.active_mode {
            GameMode::Robot => self.robot.press_consumed = true,
            GameMode::Ball => self.ball.press_consumed = true,
            GameMode::Spider => self.spider.press_consumed = true,
            _ => {}
        }
        self.noncube_touched_rings[index] = false;
    }

    fn apply_noncube_ring(
        &mut self,
        index: usize,
        state: &mut PlayerState,
        allow_black_clamp_grace: bool,
    ) {
        let ring = self.cube.rings[index];
        use crate::world::RingKind;
        self.cube.activation_events.push((
            (ring.collision.left + ring.collision.right) * 0.5,
            (ring.collision.bottom + ring.collision.top) * 0.5,
            0,
        ));
        let pre_activation_velocity = state.velocity_y;
        let magnitude = crate::world::ring_jump_magnitude(
            ring.kind,
            self.active_mode,
            state.scale,
            self.ring_base_velocity_per_frame,
        );
        match ring.kind {
            RingKind::Yellow | RingKind::Pink | RingKind::Red => {
                state.velocity_y = if state.upside_down {
                    -magnitude
                } else {
                    magnitude
                };
            }
            RingKind::Gravity => {
                state.upside_down = !state.upside_down;
                state.velocity_y = if state.upside_down {
                    magnitude
                } else {
                    -magnitude
                };
            }
            RingKind::Green => {
                state.upside_down = !state.upside_down;
                state.velocity_y = if state.upside_down {
                    -magnitude
                } else {
                    magnitude
                };
            }
            RingKind::Black => {
                state.velocity_y = if state.upside_down {
                    magnitude
                } else {
                    -magnitude
                };
            }
            RingKind::Dash => state.dashing = true,
            RingKind::GravityDash => {
                state.upside_down = !state.upside_down;
                state.velocity_y *= 0.5;
                state.dashing = true;
            }
        }
        if allow_black_clamp_grace
            && ring.kind == RingKind::Black
            && pre_activation_velocity * state.velocity_y < 0.0
        {
            match self.active_mode {
                GameMode::Robot => self.robot.black_ring_clamp_grace = true,
                GameMode::Ball => self.ball.black_ring_clamp_grace = true,
                GameMode::Spider => self.spider.black_ring_clamp_grace = true,
                _ => {}
            }
        }
        state.on_ground = false;
        self.noncube_ring_input_consumed = true;
        match self.active_mode {
            GameMode::Robot => self.robot.press_consumed = true,
            GameMode::Ball => self.ball.press_consumed = true,
            _ => {}
        }
        self.noncube_touched_rings[index] = false;
    }

    /// Fresh presses fire already-touched ordinary rings before grounded non-cube movement.
    /// Held-input first contacts still activate in the post-movement collision pass.
    fn activate_noncube_rings(&mut self, state: &mut PlayerState, input: InputState) {
        if !matches!(
            self.active_mode,
            GameMode::Robot | GameMode::Ball | GameMode::Spider
        ) || state.dead
            || self.cube.rings.is_empty()
        {
            return;
        }
        if self.noncube_touched_rings.len() != self.cube.rings.len() {
            self.noncube_touched_rings
                .resize(self.cube.rings.len(), false);
        }
        if !input.jump_held || self.previous_jump_held || self.noncube_ring_input_consumed {
            return;
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for index in 0..self.cube.rings.len() {
            let ring = self.cube.rings[index];
            if matches!(
                ring.kind,
                crate::world::RingKind::Dash | crate::world::RingKind::GravityDash
            ) || !ring_boxes_overlap(outer, ring.collision)
                || !self.noncube_touched_rings[index]
            {
                continue;
            }
            self.apply_noncube_ring(index, state, false);
            break;
        }
    }

    /// Ordinary rings remain active for grounded modes. Robot-specific coefficients are
    /// reconstructed from `PlayerObject::ringJump` and validated by second-press airborne
    /// oracle probes where the robot input cannot be consumed by a normal jump.
    fn collide_noncube_rings(&mut self, state: &mut PlayerState, input: InputState) {
        if !input.jump_held {
            self.noncube_ring_input_consumed = false;
        }
        if !matches!(
            self.active_mode,
            GameMode::Robot | GameMode::Ball | GameMode::Spider
        ) || state.dead || self.cube.rings.is_empty()
        {
            self.noncube_touched_rings.clear();
            return;
        }
        if self.noncube_touched_rings.len() != self.cube.rings.len() {
            self.noncube_touched_rings
                .resize(self.cube.rings.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let prior_touched = self.noncube_touched_rings.clone();
        for (index, ring) in self.cube.rings.iter().enumerate() {
            self.noncube_touched_rings[index] = ring_boxes_overlap(outer, ring.collision);
        }
        if !input.jump_held || self.noncube_ring_input_consumed {
            return;
        }
        let fresh_press = !self.previous_jump_held;
        for (index, ring) in self.cube.rings.iter().enumerate() {
            let overlaps = ring_boxes_overlap(outer, ring.collision);
            let activation_contact = if fresh_press {
                prior_touched.get(index).copied().unwrap_or(false)
            } else {
                !prior_touched.get(index).copied().unwrap_or(false)
            };
            if !overlaps
                || !activation_contact
                || matches!(ring.kind, crate::world::RingKind::Dash | crate::world::RingKind::GravityDash)
            {
                continue;
            }
            self.apply_noncube_ring(index, state, !fresh_press);
            break;
        }
    }

    /// Unrotated descending slope support for non-cube modes. This shares the original
    /// capped-entry cadence and radius-on-slope response validated for cube collision.
    fn collide_noncube_slopes(&mut self, state: &mut PlayerState, dt_seconds: f64) {
        if self.active_mode == GameMode::Wave && !state.dead && !self.cube.slopes.is_empty() {
            let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
            let inner = crate::world::player_mode_inner_box_scaled(state.x, state.y, state.scale, self.active_mode);
            // Wave crush death (canonical uphill t30 / downhill t62 analysis): the
            // floor-pinned wave dies when the slope surface at the leading edge rises
            // above the inner box bottom — the support-snap landing is rejected and
            // the floor pin prevents escape. Before that point the thin lower corner
            // is survivable even though the boxes overlap.
            for slope in self.cube.slopes.overlapping(outer) {
                if !boxes_overlap(slope.bounds, outer) {
                    continue;
                }
                // Leading edge in the movement direction: for the unmirrored floor
                // slope the right outer edge meets the rising surface first.
                let leading_x = if slope.mirrored_horizontal() {
                    outer.left
                } else {
                    outer.right
                };
                let x_local = slope.local_x(leading_x);
                let surface = f64::from(slope.surface_y(x_local));
                let ceiling = slope.ceiling();
                let crush = if ceiling {
                    // mirrored: surface descending toward the player underside
                    inner.top >= surface && state.on_ground
                } else {
                    surface >= inner.bottom && state.on_ground
                };
                if crush {
                    state.dead = true;
                    break;
                }
            }
        }
        if !matches!(
            self.active_mode,
            GameMode::Ship | GameMode::Ball | GameMode::Ufo | GameMode::Robot | GameMode::Spider | GameMode::Swing
        ) || state.dead
            || self.cube.slopes.is_empty()
        {
            self.noncube_on_slope = false;
            return;
        }
        let was_on_slope = self.noncube_on_slope;
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let radius = (outer.right - outer.left) * 0.5;
        // Slope contact is radial rather than a strict rectangle overlap: a player resting
        // exactly on the cap is still touching even when the AABB edges only meet.
        // Once a slope descent is engaged the original continues evaluating the descending
        // edge line beyond the object's rectangular end. Keep a wide broad-phase query while
        // engaged; contact remains limited by the slope/floor endpoint rules below.
        let line_extension = if was_on_slope { 200.0 } else { 0.0 };
        // Engaged contacts also persist vertically without a hard vertical limit: a
        // thrusting ship rising far above the slope crest keeps the ground flag set in the
        // oracle for the entire horizontal engagement window, so vertical bbox separation
        // alone must not end contact once a slope descent is engaged.
        let vertical_extension = if was_on_slope { 200.0 } else { 0.0 };
        let slope_contact_outer = crate::world::SolidBox {
            left: outer.left - 0.001 - line_extension,
            right: outer.right + 0.001 + line_extension,
            bottom: outer.bottom - 0.001 - vertical_extension,
            top: outer.top + 0.001 + vertical_extension,
            breakable: false,
            ice: false,
        };
        let mut contacted = false;
        for slope in self.cube.slopes.overlapping(slope_contact_outer) {
            // Mirrored orientations are evaluated in the slope's canonical local frame;
            // direction 0 degenerates exactly to the oracle-validated path. Ceiling slopes
            // engage only for upside-down players, matching the cube kernel treatment.
            let ceiling = slope.ceiling();
            if ceiling != state.upside_down {
                // Orientation-mismatched solid-triangle contact is fatal in the oracle.
                if !state.dead && state.on_ground && slope.solid_overlaps(outer) {
                    state.dead = true;
                }
                continue;
            }
            // Airborne solid-triangle death (canonical elevated-arrival analysis,
            // quantization-exact for cube t15 / wave t17): an airborne player dies the
            // first tick the inner box leading bottom corner enters the slope's solid
            // triangle. Grounded riders never overlap the solid — the support snap keeps
            // the inner box on the surface — so the test is airborne-only. Evaluated for
            // the movement-direction leading corner in the world frame.
            if !state.dead && !state.on_ground {
                let inner = crate::world::player_mode_inner_box_scaled(
                    state.x, state.y, state.scale, self.active_mode,
                );
                let corner_box = crate::world::SolidBox {
                    left: inner.right - 0.000_5,
                    right: inner.right + 0.000_5,
                    bottom: inner.bottom - 0.000_5,
                    top: inner.bottom + 0.000_5,
                    breakable: false,
                    ice: false,
                };
                if slope.solid_overlaps(corner_box) {
                    state.dead = true;
                    break;
                }
            }
            let mirror_y = slope.bounds.top + slope.bounds.bottom;
            let y_local = if ceiling { mirror_y - state.y } else { state.y };
            let vy_local = if ceiling { -state.velocity_y } else { state.velocity_y };
            let x_local = slope.local_x(state.x);
            if !boxes_overlap(slope.bounds, slope_contact_outer) && !was_on_slope {
                continue;
            }
            let ratio = ((slope.bounds.top - slope.bounds.bottom)
                / (slope.bounds.right - slope.bounds.left)) as f32;
            let slope_angle = ratio.atan();
            let surface = slope.surface_y(x_local);
            let radius_on_slope = radius as f32 / slope_angle.cos();
            let uncapped_target = surface as f32 + radius_on_slope;
            let cap_target = slope.bounds.top as f32 + radius as f32;
            let cap_hysteresis = if ratio < 0.35 { 0.1 } else { 0.5 };
            let capped_region = uncapped_target > cap_target - cap_hysteresis;
            let mut target = uncapped_target.min(cap_target);
            target = target.max(slope.bounds.bottom as f32);
            let target_local = f64::from(target);
            let target_world = if ceiling { mirror_y - target_local } else { target_local };
            let stationary_target =
                was_on_slope && (target_world - self.noncube_last_slope_target).abs() < 0.000_001;
            let cap_suppressed = self.noncube_slope_cap_cooldown > 0
                && (capped_region || ratio < 0.35);
            if cap_suppressed {
                self.noncube_slope_cap_cooldown -= 1;
            }
            let step_down_gap = y_local - target_local;
            let floor_center = if ceiling { 390.0 - radius } else { 90.0 + radius };
            let past_floor_endpoint = self.active_mode != GameMode::Robot
                && was_on_slope
                && target_local
                    < floor_center
                        - if ratio < 0.35 {
                            // Shallow scaled probes hand control to the floor slightly before
                            // the extrapolated target reaches the floor center.
                            1.6 * f64::from(ratio)
                        } else {
                            1.0
                        };
            // First-contact penetration gate (canonical elevated-arrival analysis): the
            // original only engages the surface snap when the body actually penetrates the
            // sloped surface — evaluated at the leading edge clamped into the bounding box,
            // never the extrapolated/capped target. Without this an airborne player crossing
            // above the shallow end of the triangle is snapped up onto the bbox-top cap the
            // moment the outer box overlaps, instead of falling past the corner into the
            // solid-triangle death the oracle shows. Ground-level foot entry still engages
            // immediately: the surface there rises infinitesimally above the floor the
            // instant the leading edge crosses the boundary.
            let lead_x_local = slope
                .local_x(outer.right)
                .clamp(slope.bounds.left, slope.bounds.right);
            let _surface_at_lead = slope.surface_y(lead_x_local);
            let bottom_local = y_local - radius;
            // Grounded riders engage on outer-box contact (the oracle climbs onto the
            // slope foot while the center is still outside the footprint). Airborne first
            // contact is inner-box driven instead: the leading bottom corner must actually
            // reach the surface line inside the footprint — the canonical elevated-arrival
            // oracle falls past the bbox corner with its outer box clipping the triangle
            // and never engages, dying only when the inner corner enters the solid.
            let inner_half = match self.active_mode {
                crate::GameMode::Wave => 1.5,
                crate::GameMode::Spider => 4.05,
                _ => 4.5,
            } * state.scale;
            let inner_lead_world = state.x + inner_half;
            let inner_lead_local = slope.local_x(inner_lead_world);
            let inner_lead_inside = inner_lead_local >= slope.bounds.left
                && inner_lead_local <= slope.bounds.right;
            let surface_at_inner_lead = slope.surface_y(inner_lead_local);
            let inner_bottom_local = y_local - inner_half;
            // Spider support is outer-box driven airborne: the canonical elevated spider
            // snaps onto the crest cap while its inner leading corner is still outside the
            // footprint, matching outer-box surface penetration instead.
            let airborne_penetrating = if self.active_mode == crate::GameMode::Spider {
                let outer_lead_local = slope.local_x(outer.right);
                outer_lead_local >= slope.bounds.left
                    && outer_lead_local <= slope.bounds.right
                    && bottom_local < slope.surface_y(outer_lead_local)
            } else {
                inner_lead_inside && inner_bottom_local < surface_at_inner_lead
            };
            let first_contact_penetrating = self.noncube_slope_grace_ticks > 0
                || state.on_ground
                || airborne_penetrating;
            let can_snap = !cap_suppressed
                && !past_floor_endpoint
                && if was_on_slope {
                    step_down_gap < 4.0
                        && !stationary_target
                        && !(vy_local > 0.0 && target_local < y_local)
                } else {
                    y_local < target_local && first_contact_penetrating
                };
            if can_snap {
                if was_on_slope {
                    if target_world > self.noncube_last_slope_target + 0.000_001 {
                        self.noncube_slope_ascending = true;
                    } else if target_world < self.noncube_last_slope_target - 0.000_001 {
                        self.noncube_slope_ascending = false;
                    }
                }
                state.y = target_world;
                state.velocity_y = 0.0;
                state.on_ground = true;
                contacted = true;
                self.noncube_last_slope_target = target_world;
                if capped_region && target == cap_target {
                    // The cooldown cadence keys on arrival at the cap itself, not on
                    // entering the hysteresis band: the canonical ascent reaches
                    // exactly the cap on the first crossing tick.
                    let slope_ratio = (slope.bounds.top - slope.bounds.bottom)
                        / (slope.bounds.right - slope.bounds.left);
                    self.noncube_slope_cap_cooldown = if slope_ratio < 0.35 {
                        4
                    } else if slope_ratio < 0.75 {
                        2
                    } else {
                        1
                    };
                }
            } else if was_on_slope && vy_local > 0.0 && self.active_mode == GameMode::Ship {
                // Ship thrust-driven departure in the oracle: vertical velocity keeps
                // accumulating and position integrates freely, but the ground flag stays
                // set while the slope engagement persists. Discrete jump/flip/toggle
                // actions in the other modes break contact immediately instead.
                state.on_ground = true;
                contacted = true;
                self.noncube_last_slope_target = target_world;
            } else if was_on_slope
                && self.noncube_slope_ascending
                && capped_region
                && stationary_target
            {
                // Classic crest launch, mirroring the cube kernel's x64 slope-exit
                // branch: |slopeVelocity| * max(0.4, timeSinceSlopeStart * 10),
                // thousandth-quantized, with the mode-family 0.75 conversion factor
                // validated in the canonical upslope matrix (ship/ball/ufo/swing
                // 5.554 vs cube/robot/spider 7.405 at 45 degrees).
                let speed = match self.active_mode {
                    GameMode::Ship => self.ship.speed_units_per_second,
                    GameMode::Ball => self.ball.speed_units_per_second,
                    GameMode::Ufo => self.ufo.speed_units_per_second,
                    GameMode::Robot => self.robot.speed_units_per_second,
                    GameMode::Spider => self.spider.speed_units_per_second,
                    GameMode::Swing => self.swing.speed_units_per_second,
                    _ => self.cube.speed_units_per_second,
                };
                let angle = f64::from(slope_angle).abs();
                if angle > 0.0 {
                    let slope_y_velocity = speed / 60.0 * f64::from(ratio);
                    let velocity_factor = (1.12 / angle).min(1.54);
                    let seconds = f64::from(self.noncube_slope_contact_ticks) / 240.0;
                    let time_factor = (seconds * 10.0).min(1.0).max(0.4);
                    let mode_factor = match self.active_mode {
                        GameMode::Ship | GameMode::Ball | GameMode::Ufo | GameMode::Swing => 0.75,
                        _ => 1.0,
                    };
                    let launch = (slope_y_velocity * velocity_factor * time_factor
                        * mode_factor * 1000.0)
                        .round()
                        / 1000.0;
                    state.velocity_y = if ceiling { -launch } else { launch };
                }
                if self.active_mode == GameMode::Robot {
                    // Robot/spider controllers suppress vertical integration while the
                    // ground flag is set, but the original launch tick has already
                    // accumulated one gravity step before collision rewrites the velocity
                    // (canonical robot: 135.000 cap -> 134.956 launch position).
                    let dt_frames = dt_seconds * 60.0;
                    // Canonical launch-tick gravity steps: robot 0.044 (cap 135.000 ->
                    // 134.956), spider 0.029 (cap 133.500 -> 133.471), matching each
                    // mode's own gravity constant in its integration encoding.
                    let gravity_step = self.robot.gravity_per_frame * dt_frames * dt_frames * 0.9;
                    if ceiling {
                        state.y += gravity_step;
                    } else {
                        state.y -= gravity_step;
                    }
                }
                state.on_ground = false;
                self.noncube_slope_ascending = false;
            } else if stationary_target || (was_on_slope && step_down_gap >= 4.0) {
                let speed = match self.active_mode {
                    GameMode::Ship => self.ship.speed_units_per_second,
                    GameMode::Ball => self.ball.speed_units_per_second,
                    GameMode::Ufo => self.ufo.speed_units_per_second,
                    GameMode::Robot => self.robot.speed_units_per_second,
                    GameMode::Spider => self.spider.speed_units_per_second,
                    GameMode::Swing => self.swing.speed_units_per_second,
                    _ => self.cube.speed_units_per_second,
                };
                let slope_fall = (speed / 60.0 * f64::from(ratio) * 1000.0).round() / 1000.0;
                state.velocity_y = if ceiling { slope_fall } else { -slope_fall };
                if self.active_mode == GameMode::Robot && capped_region {
                    // Robot's ordinary controller suppresses vertical integration while its
                    // ground flag is set, but the original slope-cadence tick has already
                    // accumulated one gravity step before collision rewrites the velocity.
                    let dt_frames = dt_seconds * 60.0;
                    let gravity_step = self.robot.gravity_per_frame * dt_frames * dt_frames * 0.9;
                    if ceiling {
                        state.y += gravity_step;
                    } else {
                        state.y -= gravity_step;
                    }
                }
                state.on_ground = false;
            }
        }
        if contacted {
            self.noncube_slope_contact_ticks = self.noncube_slope_contact_ticks.saturating_add(1);
            self.noncube_slope_grace_ticks = 8;
        } else {
            self.noncube_slope_contact_ticks = 0;
            self.noncube_slope_ascending = false;
            self.noncube_slope_grace_ticks = self.noncube_slope_grace_ticks.saturating_sub(1);
        }
        self.noncube_on_slope = contacted;
    }

    /// Flying-mode ring coefficients reconstructed from the `PlayerObject::ringJump`
    /// factor table. Activation happens before movement because the original input path
    /// fires the touched-ring array from `pushButton`; collision only maintains the array.
    fn activate_flying_rings(&mut self, state: &mut PlayerState, input: InputState) {
        let flying = matches!(
            self.active_mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
        );
        if !flying || self.cube.rings.is_empty() {
            return;
        }
        if self.flying_touched_rings.len() != self.cube.rings.len() {
            self.flying_touched_rings
                .resize(self.cube.rings.len(), false);
        }
        use crate::world::RingKind;
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let can_activate = !state.dead
            && input.jump_held
            && !self.previous_jump_held
            && !self.noncube_ring_input_consumed;
        if !can_activate {
            return;
        }
        let mut activated_index = None;
        for (index, ring) in self.cube.rings.iter().enumerate() {
            // pushButton fires rings that collision registered on a prior update;
            // pressing on the same tick as first contact is too early.
            if ring_boxes_overlap(outer, ring.collision) && self.flying_touched_rings[index] {
                activated_index = Some(index);
                break;
            }
        }
        let Some(index) = activated_index else {
            return;
        };
        let ring = self.cube.rings[index];
        if self.active_mode == GameMode::Swing {
            state.upside_down = self.pre_mode_upside_down;
        }
        let mini = state.scale != 1.0;
        let mode = self.active_mode;
        // Exact impulses represented by the original integer/fraction velocity encoding.
        // Gravity orbs use net factor 0.4; swing/ball/spider mode multipliers are part
        // of the factor table. Black orbs are not mini-scaled.
        let magnitude = crate::world::ring_jump_magnitude(
            ring.kind,
            mode,
            state.scale,
            self.ring_base_velocity_per_frame,
        );
        match ring.kind {
            RingKind::Yellow | RingKind::Pink | RingKind::Red => {
                state.velocity_y = if state.upside_down {
                    -magnitude
                } else {
                    magnitude
                };
            }
            RingKind::Green => {
                state.upside_down = !state.upside_down;
                state.velocity_y = if state.upside_down {
                    -magnitude
                } else {
                    magnitude
                };
            }
            RingKind::Gravity => {
                state.upside_down = !state.upside_down;
                state.velocity_y = if state.upside_down {
                    magnitude
                } else {
                    -magnitude
                };
            }
            RingKind::Black => {
                state.velocity_y = if state.upside_down {
                    magnitude
                } else {
                    -magnitude
                };
            }
            RingKind::Dash => {
                if self.platformer_motion.enabled {
                    if matches!(self.active_mode, GameMode::Ship | GameMode::Ufo)
                        && state.on_ground
                    {
                        self.platformer_vehicle_ground_latch = true;
                    }
                    Self::start_noncube_platformer_dash(state, ring);
                    if matches!(self.active_mode, GameMode::Ship | GameMode::Wave) {
                        self.noncube_platformer_dash_input_consumed = true;
                    }
                    self.platformer_motion.reset_friction_timing();
                    self.platformer_motion.start_slide();
                } else {
                    state.velocity_y = 0.0;
                    state.dash_slope =
                        crate::world::nonplatformer_dash_slope(ring.rotation_degrees);
                    state.dashing = true;
                }
            }
            RingKind::GravityDash => {
                state.upside_down = !state.upside_down;
                if self.platformer_motion.enabled {
                    if matches!(self.active_mode, GameMode::Ship | GameMode::Ufo)
                        && state.on_ground
                    {
                        self.platformer_vehicle_ground_latch = true;
                    }
                    state.velocity_y *= 0.5;
                    Self::start_noncube_platformer_dash(state, ring);
                    if matches!(self.active_mode, GameMode::Ship | GameMode::Wave) {
                        self.noncube_platformer_dash_input_consumed = true;
                    }
                    self.platformer_motion.reset_friction_timing();
                    self.platformer_motion.start_slide();
                } else {
                    state.velocity_y = 0.0;
                    state.dash_slope =
                        crate::world::nonplatformer_dash_slope(ring.rotation_degrees);
                    state.dashing = true;
                }
            }
        }
        if mode == GameMode::Ufo {
            self.ufo.ring_input_consumed = true;
            if !mini && !matches!(ring.kind, RingKind::Red | RingKind::Black) {
                self.ufo.ring_clamp_this_tick = true;
            }
        } else if mode == GameMode::Swing
            && !matches!(ring.kind, RingKind::Dash | RingKind::GravityDash)
        {
            self.swing.ring_input_consumed = true;
        }
        if ring.kind != RingKind::Black {
            state.on_ground = false;
        }
        self.noncube_ring_input_consumed = true;
        if ring.kind == RingKind::Red && mode == GameMode::Ship {
            self.ship.red_ring_boosted = true;
        }
        self.flying_touched_rings[index] = false;
    }

    /// Collision registration for flying-mode rings. Contact must exist on a prior update
    /// before `pushButton` can fire the ring.
    fn collide_flying_rings(&mut self, state: &mut PlayerState, input: InputState) {
        let flying = matches!(
            self.active_mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
        );
        if !flying || self.cube.rings.is_empty() {
            self.flying_touched_rings.clear();
            return;
        }
        if self.flying_touched_rings.len() != self.cube.rings.len() {
            self.flying_touched_rings
                .resize(self.cube.rings.len(), false);
        }
        // Direct kernel users historically exercised activation through this collision
        // entry point. Runtime `step` already invokes activation before movement, where
        // this call is a no-op because the input/ring has been consumed.
        self.activate_flying_rings(state, input);
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for (touched, ring) in self
            .flying_touched_rings
            .iter_mut()
            .zip(self.cube.rings.iter())
        {
            *touched = ring_boxes_overlap(outer, ring.collision);
        }
    }

    pub(crate) fn teleport_rand_state(&self) -> u32 {
        self.teleport_rand_state
    }

    pub(crate) fn set_teleport_rand_state(&mut self, state: u32) {
        self.teleport_rand_state = state;
    }

    pub fn reset_collectible(&mut self, ordinal: usize) {
        if let Some(index) = self
            .collectibles
            .iter()
            .position(|collectible| collectible.ordinal == ordinal)
            && index < self.collectible_collected.len()
        {
            self.collectible_collected[index] = false;
        }
    }

    pub fn mark_collectible_collected(&mut self, ordinal: usize) {
        if let Some(index) = self
            .collectibles
            .iter()
            .position(|collectible| collectible.ordinal == ordinal)
            && index < self.collectible_collected.len()
        {
            self.collectible_collected[index] = true;
        }
    }

    fn collide_collectibles(&mut self, state: &PlayerState) {
        if state.dead || self.collectibles.is_empty() {
            return;
        }
        if self.collectible_collected.len() < self.collectibles.len() {
            self.collectible_collected
                .resize(self.collectibles.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let dual_outer = state.dual_player.as_ref().filter(|dual| !dual.dead).map(|dual| {
            player_mode_outer_box_scaled(dual.x, dual.y, dual.scale, self.secondary_active_mode)
        });
        for index in 0..self.collectibles.len() {
            if self.collectible_collected[index] {
                continue;
            }
            let collision = self.collectibles[index].collision;
            let overlapped = boxes_overlap(outer, collision)
                || dual_outer.is_some_and(|dual| boxes_overlap(dual, collision));
            if overlapped {
                self.collectible_collected[index] = true;
                self.collectible_activations
                    .push((
                        self.collectibles[index].ordinal,
                        self.collectibles[index].item_id,
                    ));
            }
        }
    }

    fn collide_checkpoints(&mut self, state: &PlayerState) {
        self.newly_activated_checkpoint = None;
        if state.dead || self.checkpoints.is_empty() {
            return;
        }
        if self.checkpoint_activated.len() < self.checkpoints.len() {
            self.checkpoint_activated.resize(self.checkpoints.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let dual_outer = state.dual_player.as_ref().filter(|dual| !dual.dead).map(|dual| {
            player_mode_outer_box_scaled(dual.x, dual.y, dual.scale, self.secondary_active_mode)
        });
        for index in 0..self.checkpoints.len() {
            if self.checkpoint_activated[index] {
                continue;
            }
            let collision = self.checkpoints[index];
            if boxes_overlap(outer, collision)
                || dual_outer.is_some_and(|dual| boxes_overlap(dual, collision))
            {
                self.checkpoint_activated[index] = true;
                self.newly_activated_checkpoint = Some(index);
            }
        }
    }

    fn activate_toggle_orbs(&mut self, state: &mut PlayerState, input: InputState) {
        if !input.jump_held {
            self.toggle_orb_input_consumed = false;
        }
        if state.dead
            || self.toggle_orbs.is_empty()
            || !input.jump_held
            || self.previous_jump_held
            || self.toggle_orb_input_consumed
        {
            return;
        }
        if self.toggle_orb_latches.len() != self.toggle_orbs.len() {
            self.toggle_orb_latches.resize(self.toggle_orbs.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for index in 0..self.toggle_orbs.len() {
            let orb = self.toggle_orbs[index];
            if self.toggle_orb_latches[index] && boxes_overlap(outer, orb.collision) {
                self.toggle_orb_activations
                    .push((orb.target_group, orb.activate_group));
                self.toggle_orb_input_consumed = true;
                if self.active_mode == GameMode::Cube {
                    self.cube.consume_fresh_jump_press();
                }
                break;
            }
        }
    }

    fn collide_toggle_orbs(&mut self, state: &mut PlayerState, input: InputState) {
        if !input.jump_held {
            self.toggle_orb_input_consumed = false;
        }
        if state.dead || self.toggle_orbs.is_empty() {
            return;
        }
        if self.toggle_orb_latches.len() != self.toggle_orbs.len() {
            self.toggle_orb_latches.resize(self.toggle_orbs.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for index in 0..self.toggle_orbs.len() {
            let orb = self.toggle_orbs[index];
            let overlapping = boxes_overlap(outer, orb.collision);
            self.toggle_orb_latches[index] = overlapping;
            if overlapping && input.jump_held && !self.toggle_orb_input_consumed {
                self.toggle_orb_activations
                    .push((orb.target_group, orb.activate_group));
                self.toggle_orb_input_consumed = true;
                if self.active_mode == GameMode::Cube {
                    self.cube.consume_fresh_jump_press();
                }
                break;
            }
        }
    }


    pub fn apply_teleport(&mut self, state: &mut PlayerState, command: crate::level::TeleportCommand) {
        let offset_x = if command.preserve_entry_offset {
            state.x - command.source_x
        } else {
            0.0
        };
        let offset_y = if command.preserve_entry_offset {
            state.y - command.source_y
        } else {
            0.0
        };
        state.x = if command.keep_x {
            state.x
        } else {
            command.target_x.map_or(state.x, |x| x + offset_x)
        };
        state.y = if command.keep_y {
            state.y
        } else {
            command.target_y.map_or(state.y, |y| y + offset_y)
        };
        let target_gravity = match command.gravity_mode {
            1 => Some(false),
            2 => Some(true),
            3 => Some(!state.upside_down),
            _ => None,
        };
        if let Some(target) = target_gravity
            && target != state.upside_down
        {
            state.upside_down = target;
            state.velocity_y *= 0.5;
            state.on_ground = false;
        }
        if self.active_mode == GameMode::Cube {
            if state.dual_active && state.upside_down {
                self.cube.force_airborne_preserving_grace(state);
            } else {
                self.cube.force_airborne(state);
            }
        } else {
            state.on_ground = false;
        }
    }

    fn consume_ring_input_for_mode(&mut self, mode: GameMode) {
        self.teleport_input_consumed = true;
        match mode {
            GameMode::Cube => {
                self.cube.ring_input_consumed = true;
                self.cube.consume_fresh_jump_press();
            }
            GameMode::Ufo => self.ufo.ring_input_consumed = true,
            GameMode::Swing => self.swing.ring_input_consumed = true,
            GameMode::Robot => self.robot.press_consumed = true,
            GameMode::Ball => self.ball.press_consumed = true,
            GameMode::Spider => self.spider.press_consumed = true,
            GameMode::Ship | GameMode::Wave => {}
        }
    }

    /// Teleport orbs share the touched-ring input path: a fresh press can fire
    /// contact registered on an earlier update before player movement.
    fn activate_teleport_orbs(&mut self, state: &mut PlayerState, input: InputState) {
        if state.dead || self.teleport_portals.is_empty() {
            return;
        }
        let fresh_press = input.jump_held && !self.previous_jump_held;
        let mut context = TeleportCollisionContext {
            latches: &mut self.teleport_latches,
            touched: &mut self.teleport_touched,
            input_consumed: &mut self.teleport_input_consumed,
            input_held: input.jump_held,
            fresh_press,
            pre_movement: true,
            ordinary_action_available: false,
            secondary_player: false,
        };
        let (activated, camera_ease, activated_orb) = collide_teleport_portals_for_mode(
            state,
            self.active_mode,
            &self.teleport_portals,
            &mut context,
            &mut self.teleport_rand_state,
        );
        if activated_orb {
            self.consume_ring_input_for_mode(self.active_mode);
        }
        self.teleport_camera_ease |= camera_ease;
        if activated && self.active_mode == GameMode::Cube {
            self.cube.force_airborne(state);
        }
    }

    /// Post-movement teleport collision and first-contact orb activation. Portal
    /// target resolution follows `teleportPlayer` and the GDPlayer group rules.
    fn collide_teleport_portals(
        &mut self,
        state: &mut PlayerState,
        input: InputState,
        dt_seconds: f64,
        ordinary_action_available: bool,
    ) {
        if state.dead || self.teleport_portals.is_empty() {
            return;
        }
        let fresh_press = input.jump_held && !self.previous_jump_held;
        let mut context = TeleportCollisionContext {
            latches: &mut self.teleport_latches,
            touched: &mut self.teleport_touched,
            input_consumed: &mut self.teleport_input_consumed,
            input_held: input.jump_held,
            fresh_press,
            pre_movement: false,
            ordinary_action_available,
            secondary_player: false,
        };
        let (activated, camera_ease, activated_orb) = collide_teleport_portals_for_mode(
            state,
            self.active_mode,
            &self.teleport_portals,
            &mut context,
            &mut self.teleport_rand_state,
        );
        if activated_orb {
            self.consume_ring_input_for_mode(self.active_mode);
        }
        self.teleport_camera_ease |= camera_ease;
        if activated && self.active_mode == GameMode::Cube {
            if state.dual_active && state.upside_down && state.on_ground && state.velocity_y == 0.0 {
                let dt_frames = dt_seconds * 60.0;
                state.velocity_y += if state.upside_down {
                    self.cube.gravity_per_frame * state.gravity_multiplier * dt_frames
                } else {
                    -self.cube.gravity_per_frame * state.gravity_multiplier * dt_frames
                };
            }
            self.cube.force_airborne(state);
        }
    }

    fn collide_secondary_teleport_portals(
        &mut self,
        state: &mut PlayerState,
        input: InputState,
        dt_seconds: f64,
    ) {
        if state.dead || self.teleport_portals.is_empty() {
            return;
        }
        let secondary_held = input.player2_jump_held;
        let fresh_press = secondary_held && !self.previous_player2_jump_held;
        let mut context = TeleportCollisionContext {
            latches: &mut self.secondary_teleport_latches,
            touched: &mut self.secondary_teleport_touched,
            input_consumed: &mut self.secondary_teleport_input_consumed,
            input_held: secondary_held,
            fresh_press,
            pre_movement: false,
            ordinary_action_available: false,
            secondary_player: true,
        };
        let (activated, camera_ease, activated_orb) = collide_teleport_portals_for_mode(
            state,
            self.secondary_active_mode,
            &self.teleport_portals,
            &mut context,
            &mut self.teleport_rand_state,
        );
        if activated_orb {
            self.secondary_teleport_input_consumed = true;
        }
        self.teleport_camera_ease |= camera_ease;
        if activated && self.secondary_active_mode == GameMode::Cube {
            if state.dual_active && state.upside_down && state.on_ground && state.velocity_y == 0.0 {
                let dt_frames = dt_seconds * 60.0;
                state.velocity_y += if state.upside_down {
                    self.secondary_cube.gravity_per_frame * state.gravity_multiplier * dt_frames
                } else {
                    -self.secondary_cube.gravity_per_frame * state.gravity_multiplier * dt_frames
                };
            }
            if state.dual_active && state.upside_down {
                self.secondary_cube.force_airborne_preserving_grace(state);
            } else {
                self.secondary_cube.force_airborne(state);
            }
        }
    }

    fn enter_mode(state: &mut PlayerState, mode: GameMode) {
        state.mode = mode;
        if matches!(
            mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
        ) {
            state.velocity_y *= 0.5;
        }
        state.on_ground =
            state.on_ground && matches!(
            mode,
            GameMode::Cube | GameMode::Ball | GameMode::Robot | GameMode::Spider
        );
    }
}

impl GameplayKernel {
    fn step_mode_movement(
        &mut self,
        mode: GameMode,
        state: &mut PlayerState,
        input: InputState,
        dt_seconds: f64,
    ) {
        if mode != GameMode::Cube && state.dashing && !input.jump_held {
            state.dashing = false;
        }
        let noncube_dash_active = mode != GameMode::Cube && state.dashing;
        let dash_start_x = state.x;
        let dash_start_y = state.y;
        macro_rules! step_primary {
            ($kernel:expr) => {{
                $kernel.platformer_motion = self.platformer_motion.clone();
                $kernel.step(state, input, dt_seconds);
                self.platformer_motion = $kernel.platformer_motion.clone();
            }};
        }
        match mode {
            GameMode::Cube => step_primary!(self.cube),
            GameMode::Ship => {
                self.ship.dash_input_consumed = self.noncube_platformer_dash_input_consumed;
                self.ship.platformer_motion = self.platformer_motion.clone();
                self.ship.step(state, input, dt_seconds);
                self.platformer_motion = self.ship.platformer_motion.clone();
            }
            GameMode::Ball => step_primary!(self.ball),
            GameMode::Ufo => step_primary!(self.ufo),
            GameMode::Wave => {
                self.wave.dash_input_consumed = self.noncube_platformer_dash_input_consumed;
                self.wave.platformer_motion = self.platformer_motion.clone();
                self.wave.step(state, input, dt_seconds);
                self.platformer_motion = self.wave.platformer_motion.clone();
            }
            GameMode::Robot => step_primary!(self.robot),
            GameMode::Spider => step_primary!(self.spider),
            GameMode::Swing => step_primary!(self.swing),
        }
        if noncube_dash_active && state.dashing {
            if self.platformer_motion.enabled {
                let dt_frames = dt_seconds * 60.0;
                state.y = dash_start_y + state.dash_force_y_per_frame * dt_frames * 0.9;
                state.velocity_y = state.dash_force_y_per_frame;
                match mode {
                    GameMode::Ship | GameMode::Ufo => {
                        let floor_center_y = if mode == GameMode::Ship {
                            self.ship.floor_center_y
                        } else {
                            self.ufo.floor_center_y
                        } - 15.0 * (1.0 - state.scale);
                        if state.dash_force_y_per_frame <= 0.0 && state.y <= floor_center_y {
                            state.y = floor_center_y;
                            state.on_ground = true;
                        }
                    }
                    GameMode::Ball | GameMode::Robot | GameMode::Spider => {
                        state.on_ground = false;
                    }
                    _ => {}
                }
            } else {
                // PlayerObject::update pins vertical velocity during a non-platformer dash.
                // Mode kernels may integrate their ordinary vertical response first, but the
                // original central movement pass replaces that displacement while the dash lasts.
                state.y = dash_start_y + (state.x - dash_start_x) * state.dash_slope;
                let radius = match mode {
                    GameMode::Wave => 10.0 * state.scale,
                    _ => 15.0 * state.scale,
                };
                state.y = state.y.clamp(90.0 + radius, 360.0 + radius);
                state.velocity_y = 0.0;
            }
        }
        if self.platformer_motion.enabled
            && matches!(mode, GameMode::Ship | GameMode::Ufo)
            && self.platformer_vehicle_ground_latch
        {
            state.on_ground = true;
        }
    }

    fn gravity_coupling_mode(mode: GameMode) -> u8 {
        match mode {
            GameMode::Cube | GameMode::Wave => 0,
            GameMode::Ship => 1,
            GameMode::Ball => 2,
            GameMode::Ufo => 3,
            GameMode::Robot => 4,
            GameMode::Spider => 5,
            GameMode::Swing => 6,
        }
    }

    fn flip_player_gravity(player: &mut PlayerState, target: bool) -> bool {
        if player.upside_down == target {
            return false;
        }
        player.upside_down = target;
        player.velocity_y *= 0.5;
        player.on_ground = false;
        true
    }

    fn update_dual_player(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        if self.dual_portals.is_empty() {
            return;
        }
        if self.dual_latches.len() != self.dual_portals.len() {
            self.dual_latches.resize(self.dual_portals.len(), false);
        }
        let primary_outer =
            player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        if state.dual_player.is_none() {
            for index in 0..self.dual_portals.len() {
                let portal = self.dual_portals[index];
                let overlapping = !portal.exit && boxes_overlap(primary_outer, portal.collision);
                if overlapping && !self.dual_latches[index] {
                    self.dual_latches[index] = true;
                    let mut dual = state.clone();
                    dual.dual_player = None;
                    dual.dual_active = true;
                    dual.upside_down = !state.upside_down;
                    dual.gravity_sign = -dual.gravity_sign;
                    dual.velocity_y = -dual.velocity_y;
                    dual.on_ground = false;
                    state.dual_player = Some(Box::new(dual));
                    self.secondary_active_mode = self.active_mode;
                    break;
                }
                self.dual_latches[index] = overlapping;
            }
        }

        let Some(mut dual) = state.dual_player.take() else {
            return;
        };
        dual.dual_active = true;
        let secondary_input = InputState {
            jump_held: input.jump_held || input.player2_jump_held,
            player2_jump_held: false,
            move_left_held: input.move_left_held,
            move_right_held: input.move_right_held,
        };
        macro_rules! step_secondary {
            ($kernel:expr) => {{
                $kernel.platformer_motion = self.secondary_platformer_motion.clone();
                $kernel.step(&mut dual, secondary_input, dt_seconds);
                self.secondary_platformer_motion = $kernel.platformer_motion.clone();
            }};
        }
        match self.secondary_active_mode {
            GameMode::Cube => step_secondary!(self.secondary_cube),
            GameMode::Ship => step_secondary!(self.secondary_ship),
            GameMode::Ball => step_secondary!(self.secondary_ball),
            GameMode::Ufo => step_secondary!(self.secondary_ufo),
            GameMode::Wave => step_secondary!(self.secondary_wave),
            GameMode::Robot => step_secondary!(self.secondary_robot),
            GameMode::Spider => step_secondary!(self.secondary_spider),
            GameMode::Swing => step_secondary!(self.secondary_swing),
        }
        dual.tick = state.tick;
        if dual.dead {
            state.dead = true;
        }

        let mut secondary_outer = player_mode_outer_box_scaled(
            dual.x,
            dual.y,
            dual.scale,
            self.secondary_active_mode,
        );
        for portal in &self.mode_portals {
            if portal.mode != self.secondary_active_mode
                && boxes_overlap(secondary_outer, portal.collision)
            {
                self.secondary_active_mode = portal.mode;
                Self::enter_mode(&mut dual, portal.mode);
                secondary_outer = player_mode_outer_box_scaled(
                    dual.x,
                    dual.y,
                    dual.scale,
                    self.secondary_active_mode,
                );
                break;
            }
        }
        for portal in &self.size_portals {
            if boxes_overlap(secondary_outer, portal.collision)
                && dual.mini != portal.mini
                && !dual.dead
            {
                dual.mini = portal.mini;
                dual.scale = if portal.mini { 0.6 } else { 1.0 };
                if !matches!(self.secondary_active_mode, GameMode::Cube | GameMode::Wave) {
                    dual.on_ground = false;
                }
                secondary_outer = player_mode_outer_box_scaled(
                    dual.x,
                    dual.y,
                    dual.scale,
                    self.secondary_active_mode,
                );
                break;
            }
        }

        for portal in &self.gravity_portals {
            if !boxes_overlap(secondary_outer, portal.collision) || dual.dead {
                continue;
            }
            let target = if portal.toggle {
                !dual.upside_down
            } else {
                portal.inverse
            };
            if Self::flip_player_gravity(&mut dual, target) {
                if Self::gravity_coupling_mode(self.active_mode)
                    == Self::gravity_coupling_mode(self.secondary_active_mode)
                {
                    Self::flip_player_gravity(state, !target);
                }
                break;
            }
        }

        self.collide_secondary_teleport_portals(&mut dual, input, dt_seconds);

        let mut primary_exit = false;
        let mut secondary_exit = false;
        for portal in self.dual_portals.iter().filter(|portal| portal.exit) {
            primary_exit |= boxes_overlap(primary_outer, portal.collision);
            secondary_exit |= boxes_overlap(secondary_outer, portal.collision);
        }
        if secondary_exit {
            let mut survivor = dual;
            survivor.dual_player = None;
            survivor.dual_active = false;
            survivor.tick = state.tick;
            self.active_mode = self.secondary_active_mode;
            *state = *survivor;
        } else if primary_exit {
            state.dual_active = false;
        } else {
            state.dual_player = Some(dual);
            state.dual_active = true;
        }
    }
}

impl GameplayKernel {
    pub fn stop_platformer_slide(&mut self, affect_primary: bool, affect_secondary: bool) {
        if affect_primary {
            self.platformer_motion.stop_slide();
        }
        if affect_secondary {
            self.secondary_platformer_motion.stop_slide();
        }
    }

    /// Player Control key543 invokes `handlePlayerCommand(543)`: the original clears
    /// the vertical boost state at player byte1858 and the horizontal platformer boost
    /// state at byte2372. The horizontal state is the force/slide latch; the currently
    /// modeled vertical boost state is the ship red-ring boost latch.
    pub fn handle_player_command_543(&mut self, affect_primary: bool, affect_secondary: bool) {
        self.stop_platformer_slide(affect_primary, affect_secondary);
        if affect_primary {
            self.ship.red_ring_boosted = false;
        }
        if affect_secondary {
            self.secondary_ship.red_ring_boosted = false;
        }
    }

    fn apply_pending_force(&mut self, state: &mut PlayerState, dt_seconds: f64) {
        let [force_x, force_y] = self.force_pending;
        self.force_pending = [0.0, 0.0];
        self.force_ids_this_tick.clear();
        if force_x != 0.0 && self.platformer_motion.enabled {
            // x64 force probes give 0.9 units of horizontal acceleration per 60 Hz frame
            // for each unit of authored force. The pending vector is applied one physics
            // tick after the touch, matching the original object/update ordering.
            self.platformer_motion
                .apply_force(force_x * 0.9);
        }
        if force_y != 0.0 {
            state.velocity_y += force_y * 0.9 * dt_seconds * 60.0;
        }
    }

    fn collide_force_objects(&mut self, state: &PlayerState) {
        if state.dead || self.force_objects.is_empty() {
            return;
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let mut total = [0.0, 0.0];
        for object in &self.force_objects {
            let overlapping = if object.radius > 0.0 {
                let center_x = (object.collision.left + object.collision.right) * 0.5;
                let center_y = (object.collision.bottom + object.collision.top) * 0.5;
                // Circular force hitboxes test the player center against the authored object
                // radius directly; unlike rectangular solids they are not expanded by the
                // player half-extents. The x64 force-circle probe loses force application as
                // soon as the center distance crosses radius15.
                (state.x - center_x).powi(2) + (state.y - center_y).powi(2)
                    <= object.radius * object.radius
            } else {
                boxes_overlap(outer, object.collision)
            };
            if !overlapping {
                continue;
            }
            if object.force_id != 0 && !self.force_ids_this_tick.insert(object.force_id) {
                continue;
            }
            let center_x = (object.collision.left + object.collision.right) * 0.5;
            let center_y = (object.collision.bottom + object.collision.top) * 0.5;
            let angle = if object.relative {
                (state.y - center_y).atan2(state.x - center_x)
            } else {
                let flip_offset = if object.flipped_vertical { 180.0 } else { 0.0 };
                ((90.0 - object.rotation_degrees) + flip_offset).to_radians()
            };
            let mut magnitude = object.force;
            if object.use_range {
                let radius = if object.radius > 0.0 {
                    object.radius
                } else {
                    ((object.collision.right - object.collision.left)
                        .max(object.collision.top - object.collision.bottom))
                        * 0.5
                };
                let factor = if radius > 0.0 {
                    let distance = if object.relative {
                        (state.x - center_x).hypot(state.y - center_y)
                    } else {
                        let projection = (state.x - center_x) * angle.cos()
                            + (state.y - center_y) * angle.sin();
                        (projection + radius) * 0.5
                    };
                    if object.relative {
                        (1.0 - distance / radius).clamp(0.0, 1.0)
                    } else {
                        (distance / radius).clamp(0.0, 1.0)
                    }
                } else {
                    1.0
                };
                magnitude = object.min_force + (object.max_force - object.min_force) * factor;
            }
            let directional_harness_scale = if object.relative {
                1.0
            } else {
                0.866_025_340_684_486_8
            };
            total[0] += magnitude * angle.cos() * directional_harness_scale;
            total[1] += magnitude * angle.sin();
        }
        let force_length = total[0].hypot(total[1]);
        if force_length > 9999.0 {
            let scale = 9999.0 / force_length;
            total[0] *= scale;
            total[1] *= scale;
        }
        self.force_pending = total;
    }
}

impl PhysicsKernel for GameplayKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        state.pad_gravity_suppressed = self.noncube_pad_overlap(state);
        state.dual_active = state.dual_player.is_some();
        self.toggle_orb_activations.clear();
        self.collectible_activations.clear();
        self.teleport_camera_ease = false;
        if !input.jump_held {
            self.teleport_input_consumed = false;
            self.noncube_platformer_dash_input_consumed = false;
        }
        if !input.jump_held && !input.player2_jump_held {
            self.secondary_teleport_input_consumed = false;
        }
        self.pre_mode_upside_down = state.upside_down;
        if self.active_mode != GameMode::Cube && state.dashing && self.platformer_motion.enabled {
            state.dash_elapsed_seconds += dt_seconds;
            if !input.jump_held
                || (state.dash_max_duration > 0.0
                    && state.dash_elapsed_seconds > state.dash_max_duration)
            {
                self.stop_noncube_platformer_dash(state);
            }
        }
        self.apply_pending_force(state, dt_seconds);
        self.activate_flying_rings(state, input);
        self.activate_noncube_dash_rings(state, input);
        self.activate_noncube_rings(state, input);
        self.activate_toggle_orbs(state, input);
        self.activate_teleport_orbs(state, input);
        let teleport_ordinary_action_available =
            self.active_mode == GameMode::Cube && state.on_ground;
        self.step_mode_movement(self.active_mode, state, input, dt_seconds);
        if self.platformer_motion.enabled && state.x < -31.0 {
            state.dead = true;
        }

        self.collide_noncube_slopes(state, dt_seconds);
        self.collide_noncube_rings(state, input);
        self.collide_flying_rings(state, input);
        self.collide_noncube_pads(state);
        self.collide_toggle_orbs(state, input);
        self.collide_collectibles(state);
        self.collide_checkpoints(state);
        self.collide_teleport_portals(
            state,
            input,
            dt_seconds,
            teleport_ordinary_action_available,
        );
        self.collide_force_objects(state);
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        let mut speed_portal_x = f64::NEG_INFINITY;
        let speed = self
            .speed_portals
            .iter()
            .filter(|portal| portal.x <= state.x)
            .filter_map(|portal| {
                if portal.x >= speed_portal_x {
                    speed_portal_x = portal.x;
                    Some(portal.speed)
                } else {
                    None
                }
            })
            .last();
        if let Some(speed) = speed {
            self.set_speed(speed);
        }
        let upcoming_mode = self
            .mode_portals
            .iter()
            .find(|portal| boxes_overlap(outer, portal.collision))
            .map(|portal| portal.mode)
            .unwrap_or(self.active_mode);
        for portal in &self.size_portals {
            if boxes_overlap(outer, portal.collision) && state.mini != portal.mini && !state.dead {
                state.mini = portal.mini;
                state.scale = if portal.mini { 0.6 } else { 1.0 };
                if !matches!(upcoming_mode, GameMode::Cube | GameMode::Wave) {
                    state.on_ground = false;
                }
                break;
            }
        }
        if state.dashing
            && self
                .dash_stops
                .iter()
                .any(|stop| boxes_overlap(outer, *stop))
        {
            state.dashing = false;
        }
        for portal in &self.gravity_portals {
            if !boxes_overlap(outer, portal.collision) || state.dead {
                continue;
            }
            let target = if portal.toggle {
                !state.upside_down
            } else {
                portal.inverse
            };
            if Self::flip_player_gravity(state, target) {
                let couple = state.dual_player.is_some()
                    && Self::gravity_coupling_mode(self.active_mode)
                        == Self::gravity_coupling_mode(self.secondary_active_mode);
                if couple && let Some(dual) = state.dual_player.as_deref_mut() {
                    Self::flip_player_gravity(dual, !target);
                }
                break;
            }
        }
        for portal in &self.mode_portals {
            if portal.mode != self.active_mode && boxes_overlap(outer, portal.collision) {
                self.active_mode = portal.mode;
                Self::enter_mode(state, portal.mode);
                break;
            }
        }
        for portal in &self.mirror_portals {
            if boxes_overlap(outer, portal.collision) {
                self.mirrored = portal.mirrored;
            }
        }
        self.update_dual_player(state, input, dt_seconds);
        crate::advance_visual_rotation(state, dt_seconds);
        if let Some(dual) = state.dual_player.as_deref_mut() {
            crate::advance_visual_rotation(dual, dt_seconds);
        }
        self.previous_jump_held = input.jump_held;
        self.previous_player2_jump_held = input.player2_jump_held;
    }
}

#[cfg(test)]
mod tests;
