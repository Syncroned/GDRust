use crate::level::{
    DualPortal, DynamicCollisionBinding, DynamicCollisionShape, MirrorPortal, ModePortal,
    SpeedPortal, TeleportPortal, ToggleOrb, Collectible,
};
use crate::world::{
    SolidBox,
    CollisionList, GravityPortal, PadKind, SizePortal, boxes_overlap, player_mode_outer_box_scaled,
};
use crate::{
    BallKernel, CubeKernel, GameMode, InputState, PhysicsKernel, PlayerSpeed, PlayerState,
    RobotKernel, ShipKernel, SpiderKernel, SwingKernel, UfoKernel, WaveKernel,
};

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
    pub dual_portals: Vec<DualPortal>,
    pub mirror_portals: Vec<MirrorPortal>,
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
    secondary_teleport_latches: Vec<bool>,
    toggle_orb_latches: Vec<bool>,
    collectible_collected: Vec<bool>,
    toggle_orb_input_consumed: bool,
    dual_latches: Vec<bool>,
    active_mode: GameMode,
    secondary_active_mode: GameMode,
    noncube_pad_latches: Vec<bool>,
    dynamic_interaction_baseline: Option<DynamicInteractionBaseline>,
    dynamic_transform_cache: crate::dynamic_collision::DynamicTransformCache,
    noncube_ring_input_consumed: bool,
    previous_jump_held: bool,
    pre_mode_upside_down: bool,
}

impl Default for GameplayKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

fn collide_teleport_portals_for_mode(
    state: &mut PlayerState,
    active_mode: GameMode,
    teleport_portals: &[crate::level::TeleportPortal],
    teleport_latches: &mut Vec<bool>,
    fresh_press: bool,
) -> bool {
    if teleport_latches.len() != teleport_portals.len() {
        teleport_latches.resize(teleport_portals.len(), false);
    }
    let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, active_mode);
    let mut activated = false;
    for index in 0..teleport_portals.len() {
        let portal = teleport_portals[index];
        let overlapping = boxes_overlap(outer, portal.collision);
        if !overlapping {
            teleport_latches[index] = false;
            continue;
        }
        if teleport_latches[index] || (portal.orb && !fresh_press) {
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
        state.x = if portal.keep_x {
            state.x
        } else {
            portal.target_x.map_or(state.x, |x| x + offset_x)
        };
        state.y = if portal.keep_y {
            state.y
        } else {
            portal.target_y.map_or(state.y, |y| y + offset_y)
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
        teleport_latches[index] = true;
        activated = true;
    }
    activated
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
            dual_portals: Vec::new(),
            mirror_portals: Vec::new(),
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
            secondary_teleport_latches: Vec::new(),
            toggle_orb_latches: Vec::new(),
            collectible_collected: Vec::new(),
            toggle_orb_input_consumed: false,
            dual_latches: Vec::new(),
            active_mode: GameMode::Cube,
            secondary_active_mode: GameMode::Cube,
            noncube_pad_latches: Vec::new(),
            dynamic_interaction_baseline: None,
            dynamic_transform_cache: Vec::new(),
            noncube_ring_input_consumed: false,
            previous_jump_held: false,
            pre_mode_upside_down: false,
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
        candidates: Option<&std::collections::HashSet<usize>>,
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
        self.cube.pads.truncate(baseline.pads);
        self.cube.rings.truncate(baseline.rings);
        self.dash_stops.clear_dynamic();
        self.cube.slopes.clear_dynamic();
        self.secondary_cube.slopes.clear_dynamic();
        self.spider.spider_pads.clear_dynamic();
        self.spider.spider_orbs.clear_dynamic();
        self.secondary_spider.spider_pads.clear_dynamic();
        self.secondary_spider.spider_orbs.clear_dynamic();
        for binding in &self.dynamic_bindings {
            let refresh = candidates.is_none_or(|set| set.contains(&binding.ordinal));
            let Some(([x, level_y], [scale_x, scale_y], _rotation)) =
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
            if collision.right < player_x - 1000.0 || collision.left > player_x + 1000.0 {
                continue;
            }
            let center_x = (collision.left + collision.right) * 0.5;
            match binding.shape {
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
                DynamicCollisionShape::Ring(kind) => {
                    self.cube.rings.push(crate::world::JumpRing { kind, collision });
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
                    let slope = crate::world::SlopeObject { bounds: collision };
                    self.cube.slopes.push_dynamic(slope);
                    self.secondary_cube.slopes.push_dynamic(slope);
                }
                DynamicCollisionShape::TeleportPortal {
                    target_x,
                    target_y,
                    target_ordinal,
                    preserve_entry_offset,
                    keep_x,
                    keep_y,
                    gravity_mode,
                    orb,
                } => {
                    let (target_x, target_y) = target_ordinal
                        .and_then(|ordinal| {
                            scene
                                .objects
                                .iter()
                                .find(|object| object.ordinal == ordinal)
                        })
                        .map(|object| {
                            let [x, y] = object.transformed_position();
                            (Some(x), Some(y + 90.0))
                        })
                        .unwrap_or((target_x, target_y));
                    self.teleport_portals.push(TeleportPortal {
                        collision,
                        target_x,
                        target_y,
                        preserve_entry_offset,
                        keep_x,
                        keep_y,
                        gravity_mode,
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
                _ => {}
            }
        }
        let mut template_solids = CollisionList::default();
        let mut template_hazards = CollisionList::default();
        crate::dynamic_collision::apply_dynamic_collision_near_cached(
            &self.dynamic_bindings,
            scene,
            &mut template_solids,
            &mut template_hazards,
            player_x,
            1000.0,
            &mut self.dynamic_transform_cache,
            candidates,
        );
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
        ) || state.dead
            || self.cube.rings.is_empty()
            || !input.jump_held
            || self.noncube_ring_input_consumed
        {
            return;
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for ring in &self.cube.rings {
            if !boxes_overlap(outer, ring.collision) {
                continue;
            }
            use crate::world::RingKind;
            let mini = state.scale != 1.0;
            let ball = self.active_mode == GameMode::Ball;
            let spider = self.active_mode == GameMode::Spider;
            match ring.kind {
                RingKind::Yellow => {
                    let magnitude = if ball || spider {
                        if mini { 6.26 } else { 7.826 }
                    } else if mini {
                        8.05
                    } else {
                        10.062
                    };
                    state.velocity_y = if state.upside_down {
                        -magnitude
                    } else {
                        magnitude
                    };
                }
                RingKind::Pink => {
                    let magnitude = if ball {
                        if mini { 4.821 } else { 6.026 }
                    } else if spider {
                        if mini { 4.508 } else { 5.635 }
                    } else if mini {
                        6.44
                    } else {
                        8.05
                    };
                    state.velocity_y = if state.upside_down {
                        -magnitude
                    } else {
                        magnitude
                    };
                }
                RingKind::Gravity => {
                    state.upside_down = !state.upside_down;
                    let magnitude = if ball || spider {
                        if mini { 2.505 } else { 3.131 }
                    } else if mini {
                        3.578
                    } else {
                        4.472
                    };
                    state.velocity_y = if state.upside_down {
                        magnitude
                    } else {
                        -magnitude
                    };
                }
                RingKind::Green => {
                    state.upside_down = !state.upside_down;
                    let magnitude = if ball || spider {
                        if mini { 6.26 } else { 7.826 }
                    } else if mini {
                        8.944
                    } else {
                        11.18
                    };
                    state.velocity_y = if state.upside_down {
                        -magnitude
                    } else {
                        magnitude
                    };
                }
                RingKind::Black => {
                    let magnitude = if spider { 16.5 } else { 15.0 };
                    state.velocity_y = if state.upside_down {
                        magnitude
                    } else {
                        -magnitude
                    };
                }
                RingKind::Red => {
                    let magnitude = if ball || spider {
                        if mini { 8.389 } else { 10.486 }
                    } else if mini {
                        11.448
                    } else {
                        14.31
                    };
                    state.velocity_y = if state.upside_down {
                        -magnitude
                    } else {
                        magnitude
                    };
                }
                RingKind::Dash => state.dashing = true,
                RingKind::GravityDash => {
                    state.upside_down = !state.upside_down;
                    state.velocity_y *= 0.5;
                    state.dashing = true;
                }
            }
            state.on_ground = false;
            self.noncube_ring_input_consumed = true;
            match self.active_mode {
                GameMode::Robot => self.robot.press_consumed = true,
                GameMode::Ball => self.ball.press_consumed = true,
                _ => {}
            }
            break;
        }
    }

    /// Flying-mode ring coefficients reconstructed from the `PlayerObject::ringJump`
    /// factor table. Unlike grounded modes, these activate only on a fresh input press
    /// because the original input path fires the touched-ring array from `pushButton`.
    fn collide_flying_rings(&mut self, state: &mut PlayerState, input: InputState) {
        if !matches!(
            self.active_mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
        ) || state.dead
            || self.cube.rings.is_empty()
            || !input.jump_held
            || self.previous_jump_held
            || self.noncube_ring_input_consumed
        {
            return;
        }
        use crate::world::RingKind;
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for ring in &self.cube.rings {
            if !boxes_overlap(outer, ring.collision) {
                continue;
            }
            if self.active_mode == GameMode::Swing {
                state.upside_down = self.pre_mode_upside_down;
            }
            let mini = state.scale != 1.0;
            let base = 11.18 * if mini { 0.8 } else { 1.0 };
            let mode = self.active_mode;
            let magnitude = match ring.kind {
                RingKind::Yellow | RingKind::Green => {
                    let factor = if ring.kind == RingKind::Green && mode == GameMode::Ship {
                        0.7
                    } else {
                        1.0
                    };
                    base * factor * if mode == GameMode::Swing { 0.6 } else { 1.0 }
                }
                RingKind::Pink => {
                    let factor = match mode {
                        GameMode::Ship => 0.37,
                        GameMode::Ufo => 0.42,
                        _ => 0.72,
                    };
                    base * factor * if mode == GameMode::Swing { 0.6 } else { 1.0 }
                }
                RingKind::Gravity => base * 0.8 * if mode == GameMode::Swing { 0.6 } else { 1.0 },
                RingKind::Red => {
                    let factor = match mode {
                        GameMode::Ship => {
                            if mini {
                                1.4
                            } else {
                                1.0
                            }
                        }
                        GameMode::Ufo => {
                            if mini {
                                1.36
                            } else {
                                1.02
                            }
                        }
                        _ => 1.38,
                    };
                    base * factor * if mode == GameMode::Swing { 0.6 } else { 1.0 }
                }
                RingKind::Black => {
                    if mode == GameMode::Ufo {
                        11.2
                    } else {
                        14.0
                    }
                }
                RingKind::Dash | RingKind::GravityDash => 0.0,
            };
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
                    state.velocity_y = 0.0;
                    state.dashing = true;
                }
                RingKind::GravityDash => {
                    state.upside_down = !state.upside_down;
                    state.velocity_y = 0.0;
                    state.dashing = true;
                }
            }
            state.on_ground = false;
            self.noncube_ring_input_consumed = true;
            break;
        }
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

    fn collide_collectibles(&mut self, state: &PlayerState) {
        if state.dead || self.collectibles.is_empty() {
            return;
        }
        if self.collectible_collected.len() < self.collectibles.len() {
            self.collectible_collected
                .resize(self.collectibles.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for index in 0..self.collectibles.len() {
            if self.collectible_collected[index] {
                continue;
            }
            if boxes_overlap(outer, self.collectibles[index].collision) {
                self.collectible_collected[index] = true;
                self.collectible_activations
                    .push((
                        self.collectibles[index].ordinal,
                        self.collectibles[index].item_id,
                    ));
            }
        }
    }

    fn collide_toggle_orbs(&mut self, state: &PlayerState, input: InputState) {
        if !input.jump_held {
            self.toggle_orb_input_consumed = false;
        }
        if state.dead || self.toggle_orbs.is_empty() || !input.jump_held || self.toggle_orb_input_consumed {
            return;
        }
        if self.toggle_orb_latches.len() != self.toggle_orbs.len() {
            self.toggle_orb_latches.resize(self.toggle_orbs.len(), false);
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, self.active_mode);
        for index in 0..self.toggle_orbs.len() {
            let orb = self.toggle_orbs[index];
            if boxes_overlap(outer, orb.collision) {
                self.toggle_orb_activations
                    .push((orb.target_group, orb.activate_group));
                self.toggle_orb_input_consumed = true;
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

    /// Teleport portal/orb behavior reconstructed from `teleportPlayer` and the
    /// group-target resolution rules documented in GDPlayer. This is not yet
    /// executable-oracle validated because the object-spec harness does not build
    /// linked teleport marker objects.
    fn collide_teleport_portals(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        if state.dead || self.teleport_portals.is_empty() {
            return;
        }
        let fresh_press = input.jump_held && !self.previous_jump_held;
        let activated = collide_teleport_portals_for_mode(
            state,
            self.active_mode,
            &self.teleport_portals,
            &mut self.teleport_latches,
            fresh_press,
        );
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
        let secondary_held = input.jump_held || input.player2_jump_held;
        let fresh_press = secondary_held && !self.previous_jump_held;
        let activated = collide_teleport_portals_for_mode(
            state,
            self.secondary_active_mode,
            &self.teleport_portals,
            &mut self.secondary_teleport_latches,
            fresh_press,
        );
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
        match mode {
            GameMode::Cube => self.cube.step(state, input, dt_seconds),
            GameMode::Ship => self.ship.step(state, input, dt_seconds),
            GameMode::Ball => self.ball.step(state, input, dt_seconds),
            GameMode::Ufo => self.ufo.step(state, input, dt_seconds),
            GameMode::Wave => self.wave.step(state, input, dt_seconds),
            GameMode::Robot => self.robot.step(state, input, dt_seconds),
            GameMode::Spider => self.spider.step(state, input, dt_seconds),
            GameMode::Swing => self.swing.step(state, input, dt_seconds),
        }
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
        };
        match self.secondary_active_mode {
            GameMode::Cube => self.secondary_cube.step(&mut dual, secondary_input, dt_seconds),
            GameMode::Ship => self.secondary_ship.step(&mut dual, secondary_input, dt_seconds),
            GameMode::Ball => self.secondary_ball.step(&mut dual, secondary_input, dt_seconds),
            GameMode::Ufo => self.secondary_ufo.step(&mut dual, secondary_input, dt_seconds),
            GameMode::Wave => self.secondary_wave.step(&mut dual, secondary_input, dt_seconds),
            GameMode::Robot => self.secondary_robot.step(&mut dual, secondary_input, dt_seconds),
            GameMode::Spider => self.secondary_spider.step(&mut dual, secondary_input, dt_seconds),
            GameMode::Swing => self.secondary_swing.step(&mut dual, secondary_input, dt_seconds),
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

impl PhysicsKernel for GameplayKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        state.pad_gravity_suppressed = self.noncube_pad_overlap(state);
        state.dual_active = state.dual_player.is_some();
        self.toggle_orb_activations.clear();
        self.collectible_activations.clear();
        self.pre_mode_upside_down = state.upside_down;
        self.step_mode_movement(self.active_mode, state, input, dt_seconds);

        self.collide_noncube_rings(state, input);
        self.collide_flying_rings(state, input);
        self.collide_noncube_pads(state);
        self.collide_toggle_orbs(state, input);
        self.collide_collectibles(state);
        self.collide_teleport_portals(state, input, dt_seconds);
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
            if portal.toggle {
                state.velocity_y *= 0.5;
                state.upside_down = !state.upside_down;
                state.on_ground = false;
                break;
            }
            if state.upside_down != portal.inverse {
                state.upside_down = portal.inverse;
                state.velocity_y *= 0.5;
                state.on_ground = false;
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::SolidBox;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct OracleTrace {
        samples: Vec<OracleSample>,
    }

    #[derive(Deserialize)]
    struct OracleSample {
        tick: u64,
        x: f64,
        y: f64,
        vy: f64,
        mode: String,
        dead: bool,
        #[serde(rename = "onGround")]
        on_ground: bool,
        #[serde(rename = "upsideDown")]
        upside_down: bool,
        scale: f64,
    }

    #[derive(Deserialize)]
    struct PadOracleTrace {
        cases: Vec<PadOracleCase>,
    }

    #[derive(Deserialize)]
    struct PadOracleCase {
        mode: String,
        pad: String,
        samples: Vec<OracleSample>,
    }

    fn oracle_mode(mode: &str) -> GameMode {
        match mode {
            "cube" => GameMode::Cube,
            "ship" => GameMode::Ship,
            "ball" => GameMode::Ball,
            "ufo" => GameMode::Ufo,
            "wave" => GameMode::Wave,
            "robot" => GameMode::Robot,
            "spider" => GameMode::Spider,
            "swing" => GameMode::Swing,
            _ => panic!("unknown oracle mode {mode}"),
        }
    }

    #[derive(Deserialize)]
    struct RotatedHazardOracleTrace {
        cases: Vec<RotatedHazardOracleCase>,
    }

    #[derive(Deserialize)]
    struct RotatedHazardOracleCase {
        rot: f64,
        samples: Vec<OracleSample>,
    }

    #[test]
    fn matches_rotated_rect_solid_collision_oracle() {
        #[derive(serde::Deserialize)]
        struct RotatedSolidTrace {
            cases: Vec<RotatedSolidCase>,
        }
        #[derive(serde::Deserialize)]
        struct RotatedSolidCase {
            rot: f64,
            samples: Vec<OracleSample>,
        }
        let oracle: RotatedSolidTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/rotated_rect_solid_collision.json"
        ))
        .unwrap();
        for case in oracle.cases {
            let quarter_turn = (case.rot / 90.0).round() as i32;
            let transpose = (case.rot % 90.0) == 0.0 && quarter_turn % 2 != 0;
            let width = if transpose { 32.0 } else { 62.0 };
            let height = if transpose { 62.0 } else { 32.0 };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.cube.solids.push(crate::world::SolidBox::from_level_center(
                60.0, 15.0, width, height,
            ));
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in case.samples {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                assert!((state.x - sample.x).abs() < 0.000001, "rot {} tick {} x", case.rot, sample.tick);
                assert_eq!(state.dead, sample.dead, "rot {} tick {} death", case.rot, sample.tick);
            }
        }
    }

    #[test]
    fn matches_scaled_rect_solid_collision_oracle() {
        #[derive(serde::Deserialize)]
        struct ScaledSolidTrace {
            cases: Vec<ScaledSolidCase>,
        }
        #[derive(serde::Deserialize)]
        struct ScaledSolidCase {
            sx: f64,
            samples: Vec<OracleSample>,
        }
        let oracle: ScaledSolidTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/scaled_rect_solid_collision.json"
        ))
        .unwrap();
        for case in oracle.cases {
            let mut kernel = GameplayKernel::normal_speed();
            kernel.cube.solids.push(crate::world::SolidBox::from_level_center(
                60.0,
                15.0,
                62.0 * case.sx,
                32.0,
            ));
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in case.samples {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                assert!((state.x - sample.x).abs() < 0.000001, "sx {} tick {} x", case.sx, sample.tick);
                assert_eq!(state.dead, sample.dead, "sx {} tick {} death", case.sx, sample.tick);
            }
        }
    }

    #[test]
    fn matches_scaled_circle_hazard_collision_oracle() {
        #[derive(serde::Deserialize)]
        struct ScaledCircleTrace {
            cases: Vec<ScaledCircleCase>,
        }
        #[derive(serde::Deserialize)]
        struct ScaledCircleCase {
            sx: f64,
            sy: f64,
            samples: Vec<OracleSample>,
        }
        let oracle: ScaledCircleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/scaled_circle_hazard_collision.json"
        ))
        .unwrap();
        for case in oracle.cases {
            let level = gd_level::parse_level_data(&format!(
                "kA6,0;1,88,2,60,3,45,128,{},129,{};",
                case.sx, case.sy
            ));
            let collision = crate::StaticLevelCollision::from_level(&level);
            let mut kernel = GameplayKernel::normal_speed();
            kernel.cube.hazards = collision.hazards;
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in case.samples {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                assert!((state.x - sample.x).abs() < 0.000001, "scale {},{} tick {} x", case.sx, case.sy, sample.tick);
                assert_eq!(state.dead, sample.dead, "scale {},{} tick {} death", case.sx, case.sy, sample.tick);
            }
        }
    }

    #[test]
    fn collision_block_is_nonphysical_in_oracle_trace() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/collision_block_nonphysical.json"
        ))
        .unwrap();
        let level = gd_level::parse_level_data("kA6,0;1,1816,2,60,3,15;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert!(collision.solids.is_empty());
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.solids = collision.solids;
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in &oracle.samples {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            assert!((state.x - sample.x).abs() < 0.000001);
            assert_eq!(state.dead, sample.dead, "tick {} death", sample.tick);
        }
    }

    #[test]
    fn matches_breakable_brick_side_pass_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_breakable_brick_side_pass.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.solids.push(
            SolidBox::from_level_center(60.0, 60.0, 30.0, 30.0).with_breakable(true),
        );
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in &oracle.samples {
            let input = InputState {
                jump_held: (5..8).contains(&sample.tick),
                ..InputState::default()
            };
            kernel.step(&mut state, input, 1.0 / 240.0);
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000001,
                    "tick {} {}: actual {}, oracle {}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.dead, sample.dead, "tick {} death", sample.tick);
        }
        assert!(
            kernel.cube.solids.is_empty(),
            "breakable brick was not destroyed after side contact"
        );
    }

    #[test]
    fn matches_rotated_rect_hazard_death_oracle() {
        let oracle: RotatedHazardOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/rotated_rect_hazard_death.json"
        ))
        .unwrap();
        for case in oracle.cases {
            let quarter_turns = (case.rot / 90.0).round() as i64;
            let quarter_rotation = (case.rot - quarter_turns as f64 * 90.0).abs() < 0.000001;
            let mut width = 45.0 * 0.3;
            let mut height = 56.0 * 0.4;
            if quarter_rotation && quarter_turns.rem_euclid(2) == 1 {
                std::mem::swap(&mut width, &mut height);
            }
            let mut kernel = GameplayKernel::normal_speed();
            kernel.cube.hazards.push(crate::world::HazardObject::Rect(
                SolidBox::from_level_center(100.0, 15.0, width, height),
            ));
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in &case.samples {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                assert!(
                    (state.x - sample.x).abs() < 0.000001,
                    "rot {} tick {} x: actual {}, oracle {}",
                    case.rot,
                    sample.tick,
                    state.x,
                    sample.x
                );
                assert_eq!(
                    state.dead, sample.dead,
                    "rot {} tick {} death mismatch",
                    case.rot, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_cube_to_ship_portal_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_to_ship_portal.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.mode_portals.push(ModePortal {
            collision: SolidBox::from_level_center(100.0, 15.0, 34.0, 86.0),
            mode: GameMode::Ship,
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_001,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(
                state.mode,
                oracle_mode(&sample.mode),
                "tick {}",
                sample.tick
            );
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[test]
    fn matches_spider_orb_airborne_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/spider_orb_airborne.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.mode_portals.push(ModePortal {
            collision: SolidBox::from_level_center(60.0, 15.0, 34.0, 86.0),
            mode: GameMode::Spider,
        });
        kernel
            .spider
            .spider_orbs
            .push(crate::world::OrientedCollisionObject {
                collision: SolidBox::from_level_center(70.0, 60.0, 36.0, 36.0),
                facing_down: false,
            });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: matches!(sample.tick, 2 | 35),
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_001,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(
                state.mode,
                oracle_mode(&sample.mode),
                "tick {}",
                sample.tick
            );
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
            assert_eq!(
                state.upside_down, sample.upside_down,
                "tick {} upside_down",
                sample.tick
            );
        }
    }



    #[test]
    fn matches_breakable_brick_landing_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_breakable_brick_landing.json"
        ))
        .unwrap();
        let collision = crate::level::StaticLevelCollision::from_level(&gd_level::parse_level_data(
            "kS38,1;1,143,2,178,3,30;",
        ));
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.solids = collision.solids.clone();
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: (30..55).contains(&sample.tick),
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_001,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.dead, sample.dead, "tick {}", sample.tick);
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[test]
    fn matches_inverse_spider_orb_airborne_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/spider_inverse_orb_airborne.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.gravity_portals.push(crate::world::GravityPortal {
            inverse: true,
            toggle: false,
            collision: SolidBox::from_level_center(30.0, 15.0, 25.0, 75.0),
        });
        kernel.mode_portals.push(ModePortal {
            collision: SolidBox::from_level_center(60.0, 15.0, 34.0, 86.0),
            mode: GameMode::Spider,
        });
        kernel
            .spider
            .spider_orbs
            .push(crate::world::OrientedCollisionObject {
                collision: SolidBox::from_level_center(50.0, 35.0, 36.0, 36.0),
                facing_down: false,
            });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: sample.tick == 30,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_001,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
            assert_eq!(state.upside_down, sample.upside_down, "tick {}", sample.tick);
        }
    }

    #[test]
    fn matches_wave_block_death_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/wave_block_death.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.mode_portals.push(ModePortal {
            collision: SolidBox::from_level_center(20.0, 15.0, 34.0, 86.0),
            mode: GameMode::Wave,
        });
        kernel
            .wave
            .solids
            .push(SolidBox::from_level_center(200.0, 15.0, 30.0, 30.0));
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_01,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(
                state.mode,
                oracle_mode(&sample.mode),
                "tick {}",
                sample.tick
            );
            assert_eq!(state.dead, sample.dead, "tick {} dead", sample.tick);
        }
    }

    #[test]
    fn matches_non_cube_block_death_oracles() {
        for (oracle_text, mode) in [
            (
                include_str!("../../../../fixtures/traces/ball_block_death.json"),
                GameMode::Ball,
            ),
            (
                include_str!("../../../../fixtures/traces/ufo_block_death.json"),
                GameMode::Ufo,
            ),
            (
                include_str!("../../../../fixtures/traces/robot_block_death.json"),
                GameMode::Robot,
            ),
            (
                include_str!("../../../../fixtures/traces/spider_block_death.json"),
                GameMode::Spider,
            ),
            (
                include_str!("../../../../fixtures/traces/swing_block_death.json"),
                GameMode::Swing,
            ),
        ] {
            let oracle: OracleTrace = serde_json::from_str(oracle_text).unwrap();
            let mut kernel = GameplayKernel::normal_speed();
            kernel.mode_portals.push(ModePortal {
                collision: SolidBox::from_level_center(20.0, 15.0, 34.0, 86.0),
                mode,
            });
            let solid = SolidBox::from_level_center(200.0, 15.0, 30.0, 30.0);
            match mode {
                GameMode::Ball => kernel.ball.solids.push(solid),
                GameMode::Ufo => kernel.ufo.solids.push(solid),
                GameMode::Robot => kernel.robot.solids.push(solid),
                GameMode::Spider => kernel.spider.solids.push(solid),
                GameMode::Swing => kernel.swing.solids.push(solid),
                _ => unreachable!(),
            }
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in oracle.samples.iter().skip(1) {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                for (field, actual, expected) in [
                    ("x", state.x, sample.x),
                    ("y", state.y, sample.y),
                    ("vy", state.velocity_y, sample.vy),
                ] {
                    assert!(
                        (actual - expected).abs() < 0.000_01,
                        "{mode:?} tick {} {}: actual {:?}, oracle {:?}",
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.mode,
                    oracle_mode(&sample.mode),
                    "tick {}",
                    sample.tick
                );
                assert_eq!(
                    state.dead, sample.dead,
                    "{mode:?} tick {} dead",
                    sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_dash_stop_modifier_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_dash_stop_modifier.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.rings.push(crate::world::JumpRing {
            kind: crate::world::RingKind::Dash,
            collision: SolidBox::from_level_center(45.0, 75.0, 36.0, 36.0),
        });
        kernel
            .dash_stops
            .push(SolidBox::from_level_center(100.0, 75.0, 30.0, 30.0));
        let mut state = PlayerState {
            y: oracle
                .samples
                .first()
                .map(|sample| sample.y)
                .unwrap_or(105.0),
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: sample.tick >= 34,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_01,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
        }
    }

    #[test]
    fn matches_gravity_portal_oracles() {
        for (oracle_text, inverse_only) in [
            (
                include_str!("../../../../fixtures/traces/cube_inverse_gravity_portal.json"),
                true,
            ),
            (
                include_str!("../../../../fixtures/traces/cube_gravity_portal_roundtrip.json"),
                false,
            ),
        ] {
            let oracle: OracleTrace = serde_json::from_str(oracle_text).unwrap();
            let mut kernel = GameplayKernel::normal_speed();
            kernel.gravity_portals.push(GravityPortal {
                inverse: true,
                toggle: false,
                collision: SolidBox::from_level_center(100.0, 15.0, 25.0, 75.0),
            });
            if !inverse_only {
                kernel.gravity_portals.push(GravityPortal {
                    inverse: false,
                    toggle: false,
                    collision: SolidBox::from_level_center(250.0, 15.0, 25.0, 75.0),
                });
            }
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in oracle.samples.iter().skip(1) {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                for (field, actual, expected) in [
                    ("x", state.x, sample.x),
                    ("y", state.y, sample.y),
                    ("vy", state.velocity_y, sample.vy),
                ] {
                    assert!(
                        (actual - expected).abs() < 0.000_01,
                        "tick {} {}: actual {:?}, oracle {:?}",
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "tick {}",
                    sample.tick
                );
                assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
            }
        }
    }
    #[test]
    fn matches_green_gravity_modulator_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_green_gravity_modulator.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.gravity_portals.push(GravityPortal {
            inverse: false,
            toggle: true,
            collision: SolidBox::from_level_center(45.0, 15.0, 30.0, 30.0),
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_3,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(
                state.upside_down, sample.upside_down,
                "tick {}",
                sample.tick
            );
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[test]
    fn matches_mini_size_portal_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_mini_size_portal.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.size_portals.push(SizePortal {
            mini: true,
            collision: SolidBox::from_level_center(20.0, 15.0, 31.0, 90.0),
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: sample.tick >= 2,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
                ("scale", state.scale, sample.scale),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_01,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }
    #[test]
    fn matches_size_portal_roundtrip_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_size_portal_roundtrip.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.size_portals.push(SizePortal {
            mini: true,
            collision: SolidBox::from_level_center(20.0, 15.0, 31.0, 90.0),
        });
        kernel.size_portals.push(SizePortal {
            mini: false,
            collision: SolidBox::from_level_center(250.0, 15.0, 31.0, 90.0),
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: sample.tick >= 2,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
                ("scale", state.scale, sample.scale),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_01,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }
    #[test]
    fn matches_mini_size_portal_block_landing_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_mini_size_portal_block.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.size_portals.push(SizePortal {
            mini: true,
            collision: SolidBox::from_level_center(20.0, 15.0, 31.0, 90.0),
        });
        kernel
            .cube
            .solids
            .push(SolidBox::from_level_center(200.0, 15.0, 30.0, 30.0));
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: sample.tick >= 2,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
                ("scale", state.scale, sample.scale),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_01,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }
    #[test]
    fn matches_cross_mode_pad_oracles() {
        let oracle: PadOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/crossmode_pads.json"
        ))
        .unwrap();
        for case in &oracle.cases {
            let mode = oracle_mode(&case.mode);
            let (kind, width, height) = match case.pad.as_str() {
                "yellow" => (PadKind::Yellow, 25.0, 4.0),
                "pink" => (PadKind::Pink, 25.0, 5.0),
                "gravity" => (PadKind::Gravity, 25.0, 6.0),
                "red" => (PadKind::Red, 29.0, 7.0),
                other => panic!("unknown pad {other}"),
            };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.mode_portals.push(ModePortal {
                collision: SolidBox::from_level_center(20.0, 15.0, 34.0, 86.0),
                mode,
            });
            kernel.cube.pads.push(crate::world::JumpPad {
                kind,
                collision: SolidBox::from_level_center(80.0, 15.0, width, height),
            });
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.set_start_mode(&mut state, mode);
            for sample in case.samples.iter().skip(1) {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_05),
                    ("vy", state.velocity_y, sample.vy, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} {} tick {} {}: actual {:?}, oracle {:?}",
                        case.mode,
                        case.pad,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "{} {} tick {} onGround",
                    case.mode, case.pad, sample.tick
                );
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{} {} tick {} upsideDown",
                    case.mode, case.pad, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_mini_cube_pad_oracles() {
        #[derive(Deserialize)]
        struct MiniPadOracleTrace {
            cases: Vec<MiniPadOracleCase>,
        }
        #[derive(Deserialize)]
        struct MiniPadOracleCase {
            pad: String,
            samples: Vec<OracleSample>,
        }
        let oracle: MiniPadOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_mini_pads.json"
        ))
        .unwrap();
        for case in &oracle.cases {
            let (kind, width, height) = match case.pad.as_str() {
                "yellow" => (PadKind::Yellow, 25.0, 4.0),
                "pink" => (PadKind::Pink, 25.0, 5.0),
                "gravity" => (PadKind::Gravity, 25.0, 6.0),
                "red" => (PadKind::Red, 29.0, 7.0),
                other => panic!("unknown pad {other}"),
            };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.size_portals.push(SizePortal {
                mini: true,
                collision: SolidBox::from_level_center(20.0, 15.0, 31.0, 90.0),
            });
            kernel.cube.pads.push(crate::world::JumpPad {
                kind,
                collision: SolidBox::from_level_center(80.0, 15.0, width, height),
            });
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1) {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_05),
                    ("vy", state.velocity_y, sample.vy, 0.000_001),
                    ("scale", state.scale, sample.scale, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} tick {} {}: actual {:?}, oracle {:?}",
                        case.pad,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "{} tick {} onGround",
                    case.pad, sample.tick
                );
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{} tick {} upsideDown",
                    case.pad, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_mini_cube_ring_oracles() {
        #[derive(Deserialize)]
        struct MiniRingOracleTrace {
            cases: Vec<MiniRingOracleCase>,
        }
        #[derive(Deserialize)]
        struct MiniRingOracleCase {
            ring: String,
            samples: Vec<OracleSample>,
        }
        let oracle: MiniRingOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_mini_rings.json"
        ))
        .unwrap();
        for case in &oracle.cases {
            let kind = match case.ring.as_str() {
                "yellow" => crate::world::RingKind::Yellow,
                "pink" => crate::world::RingKind::Pink,
                "gravity" => crate::world::RingKind::Gravity,
                "green" => crate::world::RingKind::Green,
                "black" => crate::world::RingKind::Black,
                "red" => crate::world::RingKind::Red,
                other => panic!("unknown ring {other}"),
            };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.size_portals.push(SizePortal {
                mini: true,
                collision: SolidBox::from_level_center(20.0, 15.0, 31.0, 90.0),
            });
            kernel.cube.rings.push(crate::world::JumpRing {
                kind,
                collision: SolidBox::from_level_center(80.0, 15.0, 36.0, 36.0),
            });
            let mut state = PlayerState {
                y: 165.0,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1) {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: sample.tick >= 50,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_15),
                    ("vy", state.velocity_y, sample.vy, 0.000_6),
                    ("scale", state.scale, sample.scale, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} tick {} {}: actual {:?}, oracle {:?}",
                        case.ring,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "{} tick {} onGround",
                    case.ring, sample.tick
                );
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{} tick {} upsideDown",
                    case.ring, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_robot_ring_oracles() {
        #[derive(Deserialize)]
        struct RingOracleTrace {
            cases: Vec<RingOracleCase>,
        }
        #[derive(Deserialize)]
        struct RingOracleCase {
            ring: String,
            samples: Vec<OracleSample>,
        }
        let oracle: RingOracleTrace =
            serde_json::from_str(include_str!("../../../../fixtures/traces/robot_rings.json"))
                .unwrap();
        for case in &oracle.cases {
            let kind = match case.ring.as_str() {
                "yellow" => crate::world::RingKind::Yellow,
                "pink" => crate::world::RingKind::Pink,
                "gravity" => crate::world::RingKind::Gravity,
                "green" => crate::world::RingKind::Green,
                "black" => crate::world::RingKind::Black,
                "red" => crate::world::RingKind::Red,
                other => panic!("unknown ring {other}"),
            };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.mode_portals.push(ModePortal {
                collision: SolidBox::from_level_center(20.0, 15.0, 34.0, 86.0),
                mode: GameMode::Robot,
            });
            kernel.cube.rings.push(crate::world::JumpRing {
                kind,
                collision: SolidBox::from_level_center(110.0, 45.0, 36.0, 36.0),
            });
            let mut state = PlayerState::default();
            for sample in case.samples.iter().skip(1) {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: (30..40).contains(&sample.tick) || sample.tick >= 65,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_05),
                    ("vy", state.velocity_y, sample.vy, 0.000_001),
                    ("scale", state.scale, sample.scale, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} tick {} {}: actual {:?}, oracle {:?}",
                        case.ring,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "{} tick {} onGround",
                    case.ring, sample.tick
                );
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{} tick {} upsideDown",
                    case.ring, sample.tick
                );
                assert_eq!(
                    state.mode,
                    oracle_mode(&sample.mode),
                    "{} tick {} mode",
                    case.ring,
                    sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_ball_ring_oracles() {
        #[derive(Deserialize)]
        struct RingOracleTrace {
            cases: Vec<RingOracleCase>,
        }
        #[derive(Deserialize)]
        struct RingOracleCase {
            ring: String,
            samples: Vec<OracleSample>,
        }
        let oracle: RingOracleTrace =
            serde_json::from_str(include_str!("../../../../fixtures/traces/ball_rings.json"))
                .unwrap();
        for case in &oracle.cases {
            let kind = match case.ring.as_str() {
                "yellow" => crate::world::RingKind::Yellow,
                "pink" => crate::world::RingKind::Pink,
                "gravity" => crate::world::RingKind::Gravity,
                "green" => crate::world::RingKind::Green,
                "black" => crate::world::RingKind::Black,
                "red" => crate::world::RingKind::Red,
                other => panic!("unknown ring {other}"),
            };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.mode_portals.push(ModePortal {
                collision: SolidBox::from_level_center(20.0, 15.0, 34.0, 86.0),
                mode: GameMode::Ball,
            });
            kernel.cube.rings.push(crate::world::JumpRing {
                kind,
                collision: SolidBox::from_level_center(80.0, 35.0, 36.0, 36.0),
            });
            let mut state = PlayerState {
                y: 165.0,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1) {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: sample.tick >= 50,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_1),
                    ("vy", state.velocity_y, sample.vy, 0.000_7),
                    ("scale", state.scale, sample.scale, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} tick {} {}: actual {:?}, oracle {:?}",
                        case.ring,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "{} tick {} onGround",
                    case.ring, sample.tick
                );
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{} tick {} upsideDown",
                    case.ring, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_spider_ring_oracles() {
        #[derive(Deserialize)]
        struct RingOracleTrace {
            cases: Vec<RingOracleCase>,
        }
        #[derive(Deserialize)]
        struct RingOracleCase {
            ring: String,
            samples: Vec<OracleSample>,
        }
        let oracle: RingOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/spider_rings.json"
        ))
        .unwrap();
        for case in &oracle.cases {
            let kind = match case.ring.as_str() {
                "yellow" => crate::world::RingKind::Yellow,
                "pink" => crate::world::RingKind::Pink,
                "gravity" => crate::world::RingKind::Gravity,
                "green" => crate::world::RingKind::Green,
                "black" => crate::world::RingKind::Black,
                "red" => crate::world::RingKind::Red,
                other => panic!("unknown ring {other}"),
            };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.mode_portals.push(ModePortal {
                collision: SolidBox::from_level_center(20.0, 15.0, 34.0, 86.0),
                mode: GameMode::Spider,
            });
            kernel.cube.rings.push(crate::world::JumpRing {
                kind,
                collision: SolidBox::from_level_center(80.0, 35.0, 36.0, 36.0),
            });
            let mut state = PlayerState {
                y: 165.0,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1) {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: sample.tick >= 50,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_1),
                    ("vy", state.velocity_y, sample.vy, 0.000_7),
                    ("scale", state.scale, sample.scale, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} tick {} {}: actual {:?}, oracle {:?}",
                        case.ring,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "{} tick {} onGround",
                    case.ring, sample.tick
                );
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{} tick {} upsideDown",
                    case.ring, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_noncube_mini_ring_oracles() {
        #[derive(Deserialize)]
        struct MiniRingOracleTrace {
            cases: Vec<MiniNoncubeRingCase>,
        }
        #[derive(Deserialize)]
        struct MiniNoncubeRingCase {
            mode: String,
            ring: String,
            samples: Vec<OracleSample>,
        }
        let oracle: MiniRingOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/noncube_mini_rings.json"
        ))
        .unwrap();
        for case in &oracle.cases {
            let kind = match case.ring.as_str() {
                "yellow" => crate::world::RingKind::Yellow,
                "pink" => crate::world::RingKind::Pink,
                "gravity" => crate::world::RingKind::Gravity,
                "green" => crate::world::RingKind::Green,
                "black" => crate::world::RingKind::Black,
                "red" => crate::world::RingKind::Red,
                other => panic!("unknown ring {other}"),
            };
            let mut kernel = GameplayKernel::normal_speed();
            kernel.mode_portals.push(ModePortal {
                collision: SolidBox::from_level_center(15.0, 15.0, 34.0, 86.0),
                mode: oracle_mode(&case.mode),
            });
            kernel.size_portals.push(SizePortal {
                mini: true,
                collision: SolidBox::from_level_center(30.0, 15.0, 31.0, 90.0),
            });
            kernel.cube.rings.push(crate::world::JumpRing {
                kind,
                collision: SolidBox::from_level_center(80.0, 35.0, 36.0, 36.0),
            });
            let mut state = PlayerState {
                y: 165.0,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1).take(55) {
                let jump_held = if case.mode == "robot" {
                    (30..40).contains(&sample.tick) || sample.tick >= 50
                } else {
                    sample.tick >= 50
                };
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
                let velocity_tolerance = if case.mode == "robot" {
                    0.000_6
                } else {
                    0.000_9
                };
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_3),
                    ("vy", state.velocity_y, sample.vy, velocity_tolerance),
                    ("scale", state.scale, sample.scale, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} {} tick {} {}: actual {:?}, oracle {:?}",
                        case.mode,
                        case.ring,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "{} {} tick {} onGround",
                    case.mode, case.ring, sample.tick
                );
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{} {} tick {} upsideDown",
                    case.mode, case.ring, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_upside_down_solid_landing_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_upside_solid_landing.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.gravity_portals.push(crate::world::GravityPortal {
            inverse: true,
            toggle: false,
            collision: SolidBox::from_level_center(50.0, 15.0, 25.0, 75.0),
        });
        kernel
            .cube
            .solids
            .push(SolidBox::from_level_center(150.0, 200.0, 30.0, 30.0));
        let mut state = PlayerState {
            y: 105.0,
            on_ground: true,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            for (field, actual, expected, tolerance) in [
                ("x", state.x, sample.x, 0.000_001),
                ("y", state.y, sample.y, 0.000_05),
                ("vy", state.velocity_y, sample.vy, 0.000_001),
            ] {
                assert!(
                    (actual - expected).abs() < tolerance,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(
                state.on_ground, sample.on_ground,
                "tick {} onGround",
                sample.tick
            );
            assert_eq!(
                state.upside_down, sample.upside_down,
                "tick {} upsideDown",
                sample.tick
            );
        }
    }

    #[test]
    fn matches_edge_ground_hysteresis_jump_oracles() {
        #[derive(Deserialize)]
        struct CoyoteOracleTrace {
            cases: Vec<CoyoteOracleCase>,
        }
        #[derive(Deserialize)]
        struct CoyoteOracleCase {
            #[serde(rename = "pressTick")]
            press_tick: u64,
            samples: Vec<OracleSample>,
        }
        let oracle: CoyoteOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_edge_coyote.json"
        ))
        .unwrap();
        for case in &oracle.cases {
            let mut kernel = GameplayKernel::normal_speed();
            kernel.gravity_portals.push(crate::world::GravityPortal {
                inverse: true,
                toggle: false,
                collision: SolidBox::from_level_center(50.0, 15.0, 25.0, 75.0),
            });
            kernel
                .cube
                .solids
                .push(SolidBox::from_level_center(150.0, 200.0, 30.0, 30.0));
            let mut state = PlayerState {
                y: 105.0,
                on_ground: true,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1) {
                let input = InputState {
                    jump_held: (case.press_tick..case.press_tick + 2).contains(&sample.tick),
                    player2_jump_held: false,
                };
                kernel.step(&mut state, input, 1.0 / 240.0);
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_05),
                    ("vy", state.velocity_y, sample.vy, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "press {} tick {} {}: actual {:?}, oracle {:?}",
                        case.press_tick,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.on_ground, sample.on_ground,
                    "press {} tick {} onGround",
                    case.press_tick, sample.tick
                );
            }
        }
    }

    #[test]
    fn matches_mini_wave_bounds_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/wave_mini_bounds.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.mode_portals.push(ModePortal {
            collision: SolidBox::from_level_center(15.0, 15.0, 25.0, 75.0),
            mode: GameMode::Wave,
        });
        kernel.size_portals.push(SizePortal {
            mini: true,
            collision: SolidBox::from_level_center(30.0, 15.0, 31.0, 90.0),
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: sample.tick >= 30,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected, tolerance) in [
                ("x", state.x, sample.x, 0.000_001),
                ("y", state.y, sample.y, 0.000_05),
                ("vy", state.velocity_y, sample.vy, 0.000_001),
                ("scale", state.scale, sample.scale, 0.000_001),
            ] {
                assert!(
                    (actual - expected).abs() < tolerance,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(
                state.on_ground, sample.on_ground,
                "tick {} onGround",
                sample.tick
            );
            assert_eq!(state.mode, GameMode::Wave, "tick {} mode", sample.tick);
        }
    }
    #[test]
    fn matches_mini_noncube_movement_oracles() {
        for (name, mode, portal_width, portal_height) in [
            ("ship", GameMode::Ship, 25.0, 75.0),
            ("ufo", GameMode::Ufo, 25.0, 75.0),
            ("ball", GameMode::Ball, 25.0, 75.0),
            ("robot", GameMode::Robot, 25.0, 75.0),
            ("spider", GameMode::Spider, 25.0, 75.0),
            ("swing", GameMode::Swing, 25.0, 75.0),
        ] {
            let oracle_text = match name {
                "ship" => include_str!("../../../../fixtures/traces/ship_mini_movement.json"),
                "ufo" => include_str!("../../../../fixtures/traces/ufo_mini_movement.json"),
                "ball" => include_str!("../../../../fixtures/traces/ball_mini_movement.json"),
                "robot" => include_str!("../../../../fixtures/traces/robot_mini_movement.json"),
                "spider" => include_str!("../../../../fixtures/traces/spider_mini_movement.json"),
                "swing" => include_str!("../../../../fixtures/traces/swing_mini_movement.json"),
                _ => unreachable!(),
            };
            let oracle: OracleTrace = serde_json::from_str(oracle_text).unwrap();
            let mut kernel = GameplayKernel::normal_speed();
            kernel.mode_portals.push(ModePortal {
                collision: SolidBox::from_level_center(15.0, 15.0, portal_width, portal_height),
                mode,
            });
            kernel.size_portals.push(SizePortal {
                mini: true,
                collision: SolidBox::from_level_center(30.0, 15.0, 31.0, 90.0),
            });
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in oracle.samples.iter().skip(1) {
                let jump_held = match mode {
                    GameMode::Ship | GameMode::Robot => (30..100).contains(&sample.tick),
                    GameMode::Ufo | GameMode::Swing => {
                        (30..33).contains(&sample.tick) || (50..53).contains(&sample.tick)
                    }
                    GameMode::Ball | GameMode::Spider => (30..33).contains(&sample.tick),
                    GameMode::Cube | GameMode::Wave => unreachable!(),
                };
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_5),
                    ("vy", state.velocity_y, sample.vy, 0.000_5),
                    ("scale", state.scale, sample.scale, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{name} tick {} {}: actual {:?}, oracle {:?}",
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "{name} tick {} upsideDown",
                    sample.tick
                );
            }
        }
    }

    #[test]
    fn flying_ring_impulses_follow_ring_jump_factor_table() {
        for (mode, kind, expected) in [
            (GameMode::Ship, crate::world::RingKind::Yellow, 11.18),
            (GameMode::Ship, crate::world::RingKind::Pink, 4.1366),
            (GameMode::Ship, crate::world::RingKind::Green, -7.826),
            (GameMode::Ufo, crate::world::RingKind::Pink, 4.6956),
            (GameMode::Ufo, crate::world::RingKind::Black, -11.2),
            (GameMode::Wave, crate::world::RingKind::Red, 15.4284),
            (GameMode::Swing, crate::world::RingKind::Yellow, 6.708),
        ] {
            let mut kernel = GameplayKernel::normal_speed();
            kernel.set_start_mode(&mut PlayerState::default(), mode);
            kernel.cube.rings.push(crate::world::JumpRing {
                kind,
                collision: SolidBox::from_level_center(0.0, 15.0, 100.0, 100.0),
            });
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.collide_flying_rings(
                &mut state,
                InputState {
                    jump_held: true,
                    player2_jump_held: false,
                },
            );
            assert!(
                (state.velocity_y - expected).abs() < 0.000_001,
                "{mode:?} {kind:?}: {} != {expected}",
                state.velocity_y
            );
        }
    }

    #[test]
    fn teleport_portal_moves_player_and_latches_overlap() {
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals.push(crate::level::TeleportPortal {
            collision: SolidBox::from_level_center(0.0, 15.0, 25.0, 90.0),
            target_x: Some(500.0),
            target_y: Some(205.0),
            preserve_entry_offset: false,
            keep_x: false,
            keep_y: false,
            gravity_mode: 1,
            orb: false,
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        kernel.step(
            &mut state,
            InputState {
                jump_held: false,
                player2_jump_held: false,
            },
            1.0 / 240.0,
        );
        assert_eq!(state.x, 500.0);
        assert_eq!(state.y, 205.0);
        assert!(!state.upside_down);
    }

    #[test]
    fn teleport_orb_requires_input() {
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals.push(crate::level::TeleportPortal {
            collision: SolidBox::from_level_center(0.0, 15.0, 25.0, 90.0),
            target_x: None,
            target_y: Some(205.0),
            preserve_entry_offset: false,
            keep_x: false,
            keep_y: false,
            gravity_mode: 0,
            orb: true,
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        kernel.step(
            &mut state,
            InputState {
                jump_held: false,
                player2_jump_held: false,
            },
            1.0 / 240.0,
        );
        assert_eq!(state.y, 105.0);
        kernel.step(
            &mut state,
            InputState {
                jump_held: true,
                player2_jump_held: false,
            },
            1.0 / 240.0,
        );
        assert_eq!(state.y, 205.0);
    }
    #[test]
    fn matches_inverse_spider_pad_teleport_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/spider_inverse_pad_teleport.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.set_start_mode(&mut PlayerState::default(), GameMode::Spider);
        kernel.gravity_portals.push(crate::world::GravityPortal {
            inverse: true,
            toggle: false,
            collision: SolidBox::from_level_center(30.0, 15.0, 25.0, 75.0),
        });
        kernel
            .spider
            .spider_pads
            .push(crate::world::OrientedCollisionObject {
                collision: SolidBox::from_level_center(150.0, 240.0, 30.0, 30.0),
                facing_down: false,
            });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_001,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.upside_down, sample.upside_down, "tick {}", sample.tick);
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[derive(Deserialize)]
    struct DualOracleTrace {
        cases: std::collections::HashMap<String, Vec<DualOracleSample>>,
    }

    #[derive(Deserialize)]
    struct DualOracleSample {
        tick: u64,
        player1: DualOraclePlayer,
        dual: bool,
        player2: Option<DualOraclePlayer>,
    }

    #[derive(Deserialize)]
    struct DualOraclePlayer {
        x: f64,
        y: f64,
        vy: f64,
        mode: String,
        scale: f64,
        #[serde(rename = "upsideDown")]
        upside_down: bool,
        #[serde(rename = "onGround")]
        on_ground: bool,
        dead: bool,
    }

    fn assert_dual_player(
        actual: &PlayerState,
        expected: &DualOraclePlayer,
        tick: u64,
        label: &str,
    ) {
        for (field, actual, expected) in [
            ("x", actual.x, expected.x),
            ("y", actual.y, expected.y),
            ("vy", actual.velocity_y, expected.vy),
        ] {
            assert!(
                (actual - expected).abs() < 0.000_01,
                "tick {tick} {label} {field}: actual {actual:?}, oracle {expected:?}"
            );
        }
        assert_eq!(actual.mode, oracle_mode(&expected.mode), "tick {tick} {label} mode");
        assert!((actual.scale - expected.scale).abs() < 0.000_001, "tick {tick} {label} scale");
        assert_eq!(actual.upside_down, expected.upside_down, "tick {tick} {label} upside");
        assert_eq!(actual.on_ground, expected.on_ground, "tick {tick} {label} ground");
    }

    fn assert_dual_case(case: &str, exit: Option<(f64, f64)>, hazard: Option<(f64, f64)>, input_at: impl Fn(u64) -> bool) {
        let oracle: DualOracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_dual_portals.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.dual_portals.push(crate::level::DualPortal {
            collision: SolidBox::from_level_center(60.0, 15.0, 41.0, 91.0),
            exit: false,
        });
        if let Some((x, y)) = exit {
            kernel.dual_portals.push(crate::level::DualPortal {
                collision: SolidBox::from_level_center(x, y, 41.0, 91.0),
                exit: true,
            });
        }
        if let Some((x, y)) = hazard {
            let hazard = crate::world::HazardObject::Circle(crate::world::CircularHazard::from_level_center(x, y, 12.0));
            kernel.cube.hazards.push(hazard);
            kernel.secondary_cube.hazards.push(hazard);
        }
        let mode_portal_y = match case {
            "mode_primary" => Some(-40.0),
            _ if case.starts_with("mode_") && case.ends_with("_both") => Some(15.0),
            _ if case.starts_with("mode_") && case.ends_with("_companion") => Some(80.0),
            "mode_both" => Some(15.0),
            "mode_companion" => Some(80.0),
            _ => None,
        };
        if let Some(y) = mode_portal_y {
            let mode = if case.contains("_ball") {
                GameMode::Ball
            } else if case.contains("_ufo") {
                GameMode::Ufo
            } else if case.contains("_wave") {
                GameMode::Wave
            } else if case.contains("_robot") {
                GameMode::Robot
            } else if case.contains("_spider") {
                GameMode::Spider
            } else if case.contains("_swing") {
                GameMode::Swing
            } else {
                GameMode::Ship
            };
            kernel.mode_portals.push(crate::level::ModePortal {
                collision: SolidBox::from_level_center(110.0, y, 34.0, 86.0),
                mode,
            });
        }
        let pad_y = match case {
            "pad_primary" => Some(15.0),
            "pad_companion" => Some(100.0),
            "pad_neither" => Some(-40.0),
            _ => None,
        };
        if let Some(y) = pad_y {
            let pad = crate::world::JumpPad {
                kind: crate::world::PadKind::Yellow,
                collision: SolidBox::from_level_center(110.0, y, 25.0, 4.0),
            };
            kernel.cube.pads.push(pad);
            kernel.secondary_cube.pads.push(pad);
        }
        let mini_y = match case {
            "mini_both" => Some(15.0),
            "mini_companion" => Some(80.0),
            "mini_primary" => Some(-40.0),
            _ => None,
        };
        if let Some(y) = mini_y {
            kernel.size_portals.push(crate::world::SizePortal {
                mini: true,
                collision: SolidBox::from_level_center(110.0, y, 31.0, 90.0),
            });
        }
        let block_y = match case {
            "block_primary" => Some(15.0),
            "block_companion" => Some(100.0),
            "block_neither" => Some(-40.0),
            _ => None,
        };
        if let Some(y) = block_y {
            let solid = SolidBox::from_level_center(110.0, y, 30.0, 30.0);
            kernel.cube.solids.push(solid);
            kernel.secondary_cube.solids.push(solid);
        }
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in &oracle.cases[case] {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: input_at(sample.tick),
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            assert_eq!(state.dual_player.is_some(), sample.dual, "tick {} dual", sample.tick);
            assert_eq!(state.dead, sample.player1.dead, "tick {} p1 dead", sample.tick);
            assert_dual_player(&state, &sample.player1, sample.tick, &format!("{case} p1"));
            match (state.dual_player.as_deref(), sample.player2.as_ref()) {
                (Some(actual), Some(expected)) => assert_dual_player(actual, expected, sample.tick, &format!("{case} p2")),
                (None, None) => {}
                (actual, expected) => panic!(
                    "tick {} player2 presence mismatch: actual {:?}, expected {:?}",
                    sample.tick,
                    actual.is_some(),
                    expected.is_some()
                ),
            }
        }
    }

    #[test]
    fn matches_dual_activation_oracle() {
        assert_dual_case("activation", None, None, |_| false);
    }

    #[test]
    fn matches_dual_input_hold_oracle() {
        assert_dual_case("input_hold", None, None, |tick| (30..=39).contains(&tick));
    }

    #[test]
    fn matches_dual_primary_exit_oracle() {
        assert_dual_case("exit_primary", Some((120.0, -20.0)), None, |_| false);
    }

    #[test]
    fn matches_dual_secondary_exit_oracle() {
        assert_dual_case("exit_secondary", Some((120.0, 100.0)), None, |_| false);
    }

    #[test]
    fn matches_dual_primary_death_oracle() {
        assert_dual_case("death_primary", None, Some((100.0, 15.0)), |_| false);
    }

    #[test]
    fn matches_dual_companion_death_oracle() {
        assert_dual_case("death_companion", None, Some((100.0, 100.0)), |_| false);
    }

    #[test]
    fn matches_dual_mode_transition_oracles() {
        for case in [
            "mode_both",
            "mode_companion",
            "mode_primary",
            "mode_ball_both",
            "mode_ball_companion",
            "mode_ufo_both",
            "mode_ufo_companion",
            "mode_wave_both",
            "mode_wave_companion",
            "mode_robot_both",
            "mode_robot_companion",
            "mode_spider_both",
            "mode_spider_companion",
            "mode_swing_both",
            "mode_swing_companion",
        ] {
            assert_dual_case(case, None, None, |_| false);
        }
    }

    #[test]
    fn matches_dual_pad_oracles() {
        for case in ["pad_primary", "pad_companion", "pad_neither"] {
            assert_dual_case(case, None, None, |_| false);
        }
    }

    #[test]
    fn matches_dual_mini_portal_oracles() {
        for case in ["mini_both", "mini_companion", "mini_primary"] {
            assert_dual_case(case, None, None, |_| false);
        }
    }

    #[test]
    fn matches_dual_block_oracles() {
        for case in ["block_primary", "block_companion", "block_neither"] {
            assert_dual_case(case, None, None, |_| false);
        }
    }


    #[test]
    fn speed_portals_activate_by_center_x_crossing() {
        let mut kernel = GameplayKernel::normal_speed();
        kernel.speed_portals.push(SpeedPortal {
            x: 60.0,
            collision: SolidBox::from_level_center(60.0, -500.0, 1.0, 1.0),
            speed: crate::PlayerSpeed::Fast,
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        let mut previous_x = state.x;
        let mut fast_tick = None;
        for tick in 1..=60 {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            let dx = state.x - previous_x;
            if fast_tick.is_none() && dx > 1.6 {
                fast_tick = Some(tick);
            }
            previous_x = state.x;
        }
        assert_eq!(fast_tick, Some(48));
    }

    #[test]
    fn mirror_portals_follow_oracle_activation_positions() {
        let mut kernel = GameplayKernel::normal_speed();
        kernel.mirror_portals.push(MirrorPortal {
            collision: SolidBox::from_level_center(60.0, 15.0, 44.0, 92.0),
            mirrored: true,
        });
        kernel.mirror_portals.push(MirrorPortal {
            collision: SolidBox::from_level_center(110.0, 15.0, 44.0, 92.0),
            mirrored: false,
        });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for tick in 1..=72 {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            let expected = (18..57).contains(&tick);
            assert_eq!(kernel.mirrored, expected, "tick {tick}");
        }
    }

    #[test]
    fn matches_linked_teleport_oracle() {
        #[derive(serde::Deserialize)]
        struct Trace {
            samples: Vec<Sample>,
        }
        #[derive(serde::Deserialize)]
        struct Sample {
            tick: u64,
            x: f64,
            y: f64,
            vy: f64,
            #[serde(rename = "onGround")]
            on_ground: bool,
        }
        let oracle: Trace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_teleport_linked.json"
        ))
        .unwrap();
        let level = gd_level::parse_level_data("kA6,0;1,747,2,100,3,15,54,135;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.teleport_portals.len(), 1);
        assert_eq!(collision.teleport_portals[0].target_y, Some(240.0));
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals = collision.teleport_portals;
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            assert!(
                (state.x - sample.x).abs() < 0.000_001,
                "tick {} x expected {} got {}",
                sample.tick,
                sample.x,
                state.x
            );
            assert!(
                (state.y - sample.y).abs() < 0.000_01,
                "tick {} y expected {} got {}",
                sample.tick,
                sample.y,
                state.y
            );
            assert!(
                (state.velocity_y - sample.vy).abs() < 0.000_01,
                "tick {} vy expected {} got {}",
                sample.tick,
                sample.vy,
                state.velocity_y
            );
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[test]
    fn matches_gravity_inverting_teleport_oracle() {
        #[derive(serde::Deserialize)]
        struct Trace {
            samples: Vec<Sample>,
        }
        #[derive(serde::Deserialize)]
        struct Sample {
            x: f64,
            y: f64,
            vy: f64,
            #[serde(rename = "onGround")]
            on_ground: bool,
            #[serde(rename = "upsideDown")]
            upside_down: bool,
        }
        let oracle: Trace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_teleport_gravity_invert.json"
        ))
        .unwrap();
        let level = gd_level::parse_level_data("kA6,0;1,747,2,100,3,15,54,135,354,2;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals = collision.teleport_portals;
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            assert!((state.x - sample.x).abs() < 0.000_001);
            assert!((state.y - sample.y).abs() < 0.000_01, "y {} vs {}", sample.y, state.y);
            assert!((state.velocity_y - sample.vy).abs() < 0.000_01, "vy {} vs {}", sample.vy, state.velocity_y);
            assert_eq!(state.on_ground, sample.on_ground);
            assert_eq!(state.upside_down, sample.upside_down);
        }
    }

    #[test]
    fn matches_unlinked_teleport_oracle() {
        #[derive(serde::Deserialize)]
        struct Trace {
            samples: Vec<Sample>,
        }
        #[derive(serde::Deserialize)]
        struct Sample {
            tick: u64,
            x: f64,
            y: f64,
            vy: f64,
            #[serde(rename = "onGround")]
            on_ground: bool,
        }
        let oracle: Trace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_teleport_unlinked.json"
        ))
        .unwrap();
        let level = gd_level::parse_level_data(
            "kA6,0;1,2902,2,100,3,15,51,7;1,1,2,300,3,150,57,7;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.teleport_portals.len(), 1);
        assert_eq!(collision.teleport_portals[0].target_x, Some(300.0));
        assert_eq!(collision.teleport_portals[0].target_y, Some(240.0));
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals = collision.teleport_portals;
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            assert!((state.x - sample.x).abs() < 0.000_001, "tick {} x {} vs {}", sample.tick, sample.x, state.x);
            assert!((state.y - sample.y).abs() < 0.000_01, "tick {} y {} vs {}", sample.tick, sample.y, state.y);
            assert!((state.velocity_y - sample.vy).abs() < 0.000_01, "tick {} vy {} vs {}", sample.tick, sample.vy, state.velocity_y);
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[test]
    fn teleport_preserve_and_keep_modifiers_match_oracle_positions() {
        for (properties, expected_x, expected_y) in [
            ("351,1", 272.7020568847656, 240.0),
            ("352,1", 72.7020492553711, 240.0),
            ("353,1", 300.0, 105.0),
            ("352,1,353,1", 72.7020492553711, 105.0),
        ] {
            let level_text = format!(
                "kA6,0;1,2902,2,100,3,15,51,7,{properties};1,1,2,300,3,150,57,7;"
            );
            let level = gd_level::parse_level_data(&level_text);
            let collision = crate::StaticLevelCollision::from_level(&level);
            let mut kernel = GameplayKernel::normal_speed();
            kernel.teleport_portals = collision.teleport_portals;
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for _ in 0..56 {
                kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            }
            assert!(
                (state.x - expected_x).abs() < 0.000_01,
                "{properties}: x expected {expected_x} got {}",
                state.x
            );
            assert!(
                (state.y - expected_y).abs() < 0.000_01,
                "{properties}: y expected {expected_y} got {}",
                state.y
            );
        }
    }

    fn assert_teleport_gravity_trace(trace: &str, level_text: &str) {
        #[derive(serde::Deserialize)]
        struct Trace {
            samples: Vec<Sample>,
        }
        #[derive(serde::Deserialize)]
        struct Sample {
            tick: u64,
            x: f64,
            y: f64,
            vy: f64,
            #[serde(rename = "onGround")]
            on_ground: bool,
            #[serde(rename = "upsideDown")]
            upside_down: bool,
        }
        let oracle: Trace = serde_json::from_str(trace).unwrap();
        let level = gd_level::parse_level_data(level_text);
        let collision = crate::StaticLevelCollision::from_level(&level);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.gravity_portals = collision.gravity_portals;
        kernel.teleport_portals = collision.teleport_portals;
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
            assert!((state.x - sample.x).abs() < 0.000_001, "tick {} x {} vs {}", sample.tick, sample.x, state.x);
            assert!((state.y - sample.y).abs() < 0.000_01, "tick {} y {} vs {}", sample.tick, sample.y, state.y);
            assert!((state.velocity_y - sample.vy).abs() < 0.000_01, "tick {} vy {} vs {}", sample.tick, sample.vy, state.velocity_y);
            assert_eq!(state.on_ground, sample.on_ground, "tick {} ground", sample.tick);
            assert_eq!(state.upside_down, sample.upside_down, "tick {} gravity", sample.tick);
        }
    }

    #[test]
    fn matches_normalizing_teleport_from_inverted_oracle() {
        assert_teleport_gravity_trace(
            include_str!("../../../../fixtures/traces/cube_teleport_normal_from_inverted.json"),
            "kA6,0;1,11,2,90,3,15;1,747,2,110,3,15,54,135,354,1;",
        );
    }

    #[test]
    fn matches_toggle_teleport_from_normal_oracle() {
        assert_teleport_gravity_trace(
            include_str!("../../../../fixtures/traces/cube_teleport_toggle_from_normal.json"),
            "kA6,0;1,747,2,100,3,15,54,135,354,3;",
        );
    }

    #[test]
    fn matches_toggle_teleport_from_inverted_oracle() {
        assert_teleport_gravity_trace(
            include_str!("../../../../fixtures/traces/cube_teleport_toggle_from_inverted.json"),
            "kA6,0;1,11,2,90,3,15;1,747,2,110,3,15,54,135,354,3;",
        );
    }

    #[test]
    fn matches_teleport_orb_oracle() {
        #[derive(serde::Deserialize)]
        struct Trace {
            samples: Vec<Sample>,
        }
        #[derive(serde::Deserialize)]
        struct Sample {
            tick: u64,
            x: f64,
            y: f64,
            vy: f64,
            #[serde(rename = "onGround")]
            on_ground: bool,
        }
        let oracle: Trace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_teleport_orb.json"
        ))
        .unwrap();
        let level = gd_level::parse_level_data(
            "kA6,0;1,3027,2,100,3,75,51,7;1,1,2,300,3,150,57,7;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.teleport_portals.len(), 1);
        assert!(collision.teleport_portals[0].orb);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals = collision.teleport_portals;
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            let jump_held = (20..=22).contains(&sample.tick) || (70..=71).contains(&sample.tick);
            kernel.step(
                &mut state,
                InputState {
                    jump_held,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            assert!((state.x - sample.x).abs() < 0.000_001, "tick {} x {} vs {}", sample.tick, sample.x, state.x);
            assert!((state.y - sample.y).abs() < 0.000_01, "tick {} y {} vs {}", sample.tick, sample.y, state.y);
            assert!((state.velocity_y - sample.vy).abs() < 0.000_01, "tick {} vy {} vs {}", sample.tick, sample.vy, state.velocity_y);
            assert_eq!(state.on_ground, sample.on_ground, "tick {} ground", sample.tick);
        }
    }

    #[test]
    fn matches_dual_teleport_oracle() {
        #[derive(serde::Deserialize)]
        struct Trace {
            samples: Vec<Sample>,
        }
        #[derive(serde::Deserialize)]
        struct Sample {
            tick: u64,
            player1: PlayerSample,
            dual: bool,
            player2: Option<PlayerSample>,
        }
        #[derive(serde::Deserialize)]
        struct PlayerSample {
            x: f64,
            y: f64,
            vy: f64,
            #[serde(rename = "onGround")]
            on_ground: bool,
            #[serde(rename = "upsideDown")]
            upside_down: bool,
        }
        let oracle: Trace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_dual_teleport.json"
        ))
        .unwrap();
        let level = gd_level::parse_level_data(
            "kA6,0;1,286,2,30,3,15;1,1,2,100,3,60,128,6;1,2902,2,100,3,15,51,7;1,914,2,300,3,150,57,7;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.solids = collision.solids.clone();
        kernel.secondary_cube.solids = collision.solids.clone();
        kernel.dual_portals = collision.dual_portals.clone();
        kernel.teleport_portals = collision.teleport_portals.clone();
        assert_eq!(kernel.teleport_portals.len(), 1);
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter() {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: false,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            {
                let (actual, expected, label) = (&state, &sample.player1, "p1");
                assert!((actual.x - expected.x).abs() < 0.000_01, "tick {} {label} x {} vs {}", sample.tick, expected.x, actual.x);
                assert!((actual.y - expected.y).abs() < 0.000_01, "tick {} {label} y {} vs {}", sample.tick, expected.y, actual.y);
                assert!((actual.velocity_y - expected.vy).abs() < 0.000_01, "tick {} {label} vy {} vs {}", sample.tick, expected.vy, actual.velocity_y);
                assert_eq!(actual.on_ground, expected.on_ground, "tick {} {label} ground", sample.tick);
                assert_eq!(actual.upside_down, expected.upside_down, "tick {} {label} gravity", sample.tick);
            }
            assert_eq!(state.dual_player.is_some(), sample.dual, "tick {} dual", sample.tick);
            match (state.dual_player.as_deref(), sample.player2.as_ref()) {
                (Some(actual), Some(expected)) => {
                    assert!((actual.x - expected.x).abs() < 0.000_01, "tick {} p2 x {} vs {}", sample.tick, expected.x, actual.x);
                    assert!((actual.y - expected.y).abs() < 0.000_01, "tick {} p2 y {} vs {}", sample.tick, expected.y, actual.y);
                    assert!((actual.velocity_y - expected.vy).abs() < 0.000_01, "tick {} p2 vy {} vs {}", sample.tick, expected.vy, actual.velocity_y);
                    assert_eq!(actual.on_ground, expected.on_ground, "tick {} p2 ground", sample.tick);
                    assert_eq!(actual.upside_down, expected.upside_down, "tick {} p2 gravity", sample.tick);
                }
                (None, None) => {}
                _ => panic!("tick {} dual player mismatch", sample.tick),
            }
        }
    }

}
