use std::collections::HashSet;

use crate::checkpoint::{PracticeCheckpointStore, SimulationSnapshot};
use crate::level::DynamicCollisionShape;
use crate::{
    CameraState, FollowCamera, GameplayKernel, InputState, PhysicsKernel, PlayerState,
    TriggerRuntime,
};

/// Stateful level-attempt orchestration on top of the physics and trigger kernels.
///
/// The runtime owns respawn/checkpoint restoration ordering. Physics remains fixed-step and
/// deterministic; callers choose when to place or remove practice checkpoints.
#[derive(Debug, Clone, Copy, PartialEq)]
struct EndAnimation {
    start: [f64; 2],
    target: [f64; 2],
    start_rotation: f32,
    secondary_start: Option<[f64; 2]>,
    secondary_start_rotation: f32,
    elapsed: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LevelRuntime {
    pub player: PlayerState,
    pub kernel: GameplayKernel,
    pub camera: CameraState,
    pub completed: bool,
    pub time_warp: f64,
    pub user_coins_collected: u32,
    user_coin_ordinals: HashSet<usize>,
    pub trigger_runtime: TriggerRuntime,
    pub checkpoints: PracticeCheckpointStore,
    initial_snapshot: SimulationSnapshot,
    previous_jump_held: bool,
    death_elapsed: f64,
    release_jump_next_tick: bool,
    release_player2_jump_next_tick: bool,
    end_animation: Option<EndAnimation>,
}

impl LevelRuntime {
    pub fn new(
        player: PlayerState,
        mut kernel: GameplayKernel,
        mut trigger_runtime: TriggerRuntime,
    ) -> Self {
        let camera = CameraState::default();
        let mut collision_relevant_ordinals: Vec<usize> = kernel
            .dynamic_bindings
            .iter()
            .map(|binding| binding.ordinal)
            .collect();
        for binding in &kernel.dynamic_bindings {
            if let DynamicCollisionShape::TeleportPortal { target_group, .. } = binding.shape
                && target_group != 0
                && let Some(indices) = trigger_runtime.scene.group_objects.get(&target_group)
            {
                collision_relevant_ordinals.extend(
                    indices
                        .iter()
                        .filter_map(|index| trigger_runtime.scene.objects.get(*index))
                        .map(|object| object.ordinal),
                );
            }
        }
        trigger_runtime.set_collision_relevant_ordinals(collision_relevant_ordinals);
        kernel.sync_dynamic_collision(&trigger_runtime.scene, player.x, None);
        let initial_snapshot =
            SimulationSnapshot::capture_with_triggers(&player, &kernel, &camera, &trigger_runtime);
        Self {
            player,
            kernel,
            camera,
            trigger_runtime,
            checkpoints: PracticeCheckpointStore::default(),
            initial_snapshot,
            completed: false,
            time_warp: 1.0,
            user_coins_collected: 0,
            user_coin_ordinals: HashSet::new(),
            previous_jump_held: false,
            death_elapsed: 0.0,
            release_jump_next_tick: false,
            release_player2_jump_next_tick: false,
            end_animation: None,
        }
    }

    pub fn step(&mut self, input: InputState, dt_seconds: f64) {
        if self.completed {
            self.previous_jump_held = input.jump_held;
            return;
        }
        if let Some(animation) = &mut self.end_animation {
            animation.elapsed += dt_seconds * self.time_warp;
            let progress = animation.elapsed.clamp(0.0, 1.0);
            let eased = progress.powf(1.8);
            self.player.x = animation.start[0] + (animation.target[0] - animation.start[0]) * eased;
            self.player.y = animation.start[1] + (animation.target[1] - animation.start[1]) * eased;
            self.player.rotation = animation.start_rotation + 360.0 * eased as f32;
            if let Some(dual) = &mut self.player.dual_player
                && let Some(start) = animation.secondary_start
            {
                dual.x = start[0] + (animation.target[0] - start[0]) * eased;
                dual.y = start[1] + (animation.target[1] - start[1]) * eased;
                dual.rotation = animation.secondary_start_rotation + 360.0 * eased as f32;
            }
            if animation.elapsed >= 1.0 - 0.000_000_001 {
                self.player.x = animation.target[0];
                self.player.y = animation.target[1];
                if let Some(dual) = &mut self.player.dual_player {
                    dual.x = animation.target[0];
                    dual.y = animation.target[1];
                }
                self.completed = true;
                self.end_animation = None;
            }
            self.previous_jump_held = input.jump_held;
            return;
        }
        if self.player.dead {
            self.death_elapsed += dt_seconds * self.time_warp;
            if self.death_elapsed >= 1.0 - 0.000_000_001 {
                self.respawn();
            }
            self.previous_jump_held = input.jump_held;
            return;
        }
        let jump_pressed = input.jump_held && !self.previous_jump_held;
        let scaled_dt = dt_seconds * self.time_warp;
        let mut effective_input = input;
        if self.release_jump_next_tick {
            effective_input.jump_held = false;
            self.release_jump_next_tick = false;
        }
        if self.release_player2_jump_next_tick {
            effective_input.player2_jump_held = false;
            self.release_player2_jump_next_tick = false;
        }
        let was_alive = !self.player.dead;
        self.kernel.step(&mut self.player, effective_input, scaled_dt);
        if was_alive && self.player.dead {
            self.trigger_runtime.run_registered_death_actions();
        }
        let toggle_orbs = std::mem::take(&mut self.kernel.toggle_orb_activations);
        for (group, active) in toggle_orbs {
            self.trigger_runtime.apply_toggle_orb(group, active);
        }
        if self.kernel.newly_activated_checkpoint.is_some() {
            self.kernel.newly_activated_checkpoint = None;
            self.place_checkpoint();
        }
        let collectibles = std::mem::take(&mut self.kernel.collectible_activations);
        for (ordinal, item) in collectibles {
            if let Some(object) = self.trigger_runtime.scene.objects.get_mut(ordinal)
                && object.ordinal == ordinal
            {
                object.active = false;
            }
            if item < 0 {
                if self.user_coin_ordinals.insert(ordinal) {
                    self.user_coins_collected += 1;
                }
            } else {
                self.trigger_runtime.add_item(item, 1);
            }
        }
        if self.kernel.teleport_camera_ease {
            self.camera.teleport_ease = 0.5;
        }
        let (viewport_width, viewport_height) = self.trigger_runtime.viewport();
        FollowCamera {
            viewport_width: viewport_width as f32,
            padding: self.trigger_runtime.camera_mode_padding as f32,
            free_mode: self.trigger_runtime.camera_free_mode,
            mode_easing: self.trigger_runtime.camera_mode_easing as f32,
            ..FollowCamera::default()
        }
        .update_with_dt(&self.player, &mut self.camera, scaled_dt as f32);
        let camera_zoom = f64::from(self.camera.zoom).max(0.05);
        self.trigger_runtime.set_camera(
            f64::from(self.camera.x) + viewport_width / (2.0 * camera_zoom),
            f64::from(self.camera.y) + viewport_height / (2.0 * camera_zoom),
            viewport_width / (2.0 * camera_zoom),
            viewport_height / (2.0 * camera_zoom),
        );
        self.trigger_runtime
            .set_teleport_rand_state(self.kernel.teleport_rand_state());
        self.trigger_runtime.advance_with_player_input(
            self.player.x,
            self.player.y,
            scaled_dt,
            jump_pressed,
            input.jump_held,
        );
        self.kernel
            .set_teleport_rand_state(self.trigger_runtime.teleport_rand_state());
        let camera_transform = self.trigger_runtime.camera_transform;
        self.camera.zoom = camera_transform.zoom as f32;
        self.camera.rotation = camera_transform.rotation_degrees as f32;
        let constrained_zoom = camera_transform.zoom.max(0.05);
        self.trigger_runtime
            .apply_camera_constraints(&mut self.camera, constrained_zoom);
        self.camera.x +=
            (camera_transform.offset[0] + self.trigger_runtime.camera_shake_offset[0]) as f32;
        self.camera.y +=
            (camera_transform.offset[1] + self.trigger_runtime.camera_shake_offset[1]) as f32;
        self.trigger_runtime.set_camera(
            f64::from(self.camera.x) + viewport_width / (2.0 * constrained_zoom),
            f64::from(self.camera.y) + viewport_height / (2.0 * constrained_zoom),
            viewport_width / (2.0 * constrained_zoom),
            viewport_height / (2.0 * constrained_zoom),
        );
        for event in self.trigger_runtime.gravity_events.drain(..) {
            if event.affect_primary {
                self.player.gravity_multiplier = event.multiplier;
            }
            if event.affect_secondary
                && let Some(secondary) = self.player.dual_player.as_mut()
            {
                secondary.gravity_multiplier = event.multiplier;
            }
        }
        for time_mod in self.trigger_runtime.time_warp_events.drain(..) {
            self.time_warp = time_mod.clamp(0.1, 2.0);
        }
        for event in self.trigger_runtime.player_control_events.drain(..) {
            if event.release_platformer {
                self.kernel
                    .release_platformer_directions(event.affect_primary, event.affect_secondary);
            }
            if event.player_command {
                self.kernel
                    .handle_player_command_543(event.affect_primary, event.affect_secondary);
            }
            if event.affect_primary {
                self.release_jump_next_tick |= event.release_jump;
            }
            if event.affect_secondary {
                self.release_player2_jump_next_tick |= event.release_jump;
            }
        }
        for event in self.trigger_runtime.teleport_events.drain(..) {
            if event.smooth_camera_ease {
                self.camera.teleport_ease = 0.5;
            }
            self.kernel.apply_teleport(
                &mut self.player,
                crate::level::TeleportCommand {
                    source_x: event.source_x,
                    source_y: event.source_y,
                    target_x: event.target_x,
                    target_y: event.target_y,
                    preserve_entry_offset: event.preserve_entry_offset,
                    keep_x: event.keep_x,
                    keep_y: event.keep_y,
                    gravity_mode: event.gravity_mode,
                },
            );
        }
        let end_events = std::mem::take(&mut self.trigger_runtime.end_events);
        for event in end_events {
            self.time_warp = 1.0;
            if event.spawn_group > 0 {
                self.trigger_runtime.spawn_group(event.spawn_group);
            }
            let target_level = if event.target_group > 0 {
                self.trigger_runtime
                    .scene
                    .group_objects
                    .get(&event.target_group)
                    .into_iter()
                    .flatten()
                    .copied()
                    .min()
                    .and_then(|ordinal| self.trigger_runtime.scene.objects.get(ordinal))
                    .filter(|object| object.active)
                    .map(|object| object.transformed_position())
                    .unwrap_or([event.x, event.y])
            } else {
                [event.x, event.y]
            };
            let target = [target_level[0], target_level[1] + 90.0];
            if event.instant {
                self.player.x = target[0];
                self.player.y = target[1];
                if let Some(dual) = &mut self.player.dual_player {
                    dual.x = target[0];
                    dual.y = target[1];
                }
                self.completed = true;
            } else {
                self.end_animation = Some(EndAnimation {
                    start: [self.player.x, self.player.y],
                    target,
                    start_rotation: self.player.rotation,
                    secondary_start: self
                        .player
                        .dual_player
                        .as_ref()
                        .map(|dual| [dual.x, dual.y]),
                    secondary_start_rotation: self
                        .player
                        .dual_player
                        .as_ref()
                        .map(|dual| dual.rotation)
                        .unwrap_or(0.0),
                    elapsed: 0.0,
                });
            }
        }
        let reset_groups = std::mem::take(&mut self.trigger_runtime.reset_events);
        for group in reset_groups {
            let ordinals: Vec<usize> = self
                .kernel
                .collectibles
                .iter()
                .map(|collectible| collectible.ordinal)
                .collect();
            for ordinal in ordinals {
                let is_target = self
                    .trigger_runtime
                    .scene
                    .objects
                    .get(ordinal)
                    .is_some_and(|object| object.groups.contains(&group));
                if is_target {
                    if let Some(object) = self.trigger_runtime.scene.objects.get_mut(ordinal) {
                        object.active = true;
                    }
                    self.kernel.reset_collectible(ordinal);
                }
            }
        }
        if self.trigger_runtime.scene_dirty() {
            let candidates = self.trigger_runtime.take_collision_candidate_ordinals();
            self.kernel.sync_dynamic_collision(
                &self.trigger_runtime.scene,
                self.player.x,
                candidates.as_deref(),
            );
            if let Some(candidates) = candidates {
                self.trigger_runtime
                    .return_collision_candidate_scratch(candidates);
            }
        }
        self.previous_jump_held = input.jump_held;
    }

    pub fn place_checkpoint(&mut self) {
        let mut snapshot = SimulationSnapshot::capture_with_triggers(
            &self.player,
            &self.kernel,
            &self.camera,
            &self.trigger_runtime,
        );
        snapshot.time_warp = self.time_warp;
        self.checkpoints.place(snapshot);
    }

    pub fn remove_latest_checkpoint(&mut self) -> bool {
        self.checkpoints.remove_latest().is_some()
    }

    /// Restore the newest practice checkpoint, or restart the attempt when none exists.
    pub fn respawn(&mut self) {
        let restored_checkpoint = self.checkpoints.restore_latest_with_triggers(
            &mut self.player,
            &mut self.kernel,
            &mut self.camera,
            &mut self.trigger_runtime,
        );
        if restored_checkpoint {
            if let Some(snapshot) = self.checkpoints.latest() {
                self.time_warp = snapshot.time_warp;
            }
        } else {
            self.initial_snapshot.restore_with_triggers(
                &mut self.player,
                &mut self.kernel,
                &mut self.camera,
                &mut self.trigger_runtime,
            );
            self.time_warp = self.initial_snapshot.time_warp;
        }
        for ordinal in self.user_coin_ordinals.iter().copied() {
            if let Some(object) = self.trigger_runtime.scene.objects.get_mut(ordinal)
                && object.ordinal == ordinal
            {
                object.active = false;
            }
            self.kernel.mark_collectible_collected(ordinal);
        }
        self.player.dead = false;
        self.previous_jump_held = false;
        self.death_elapsed = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use gd_level::parse_level_data;

    use super::*;
    use crate::TriggerScene;

    fn runtime() -> LevelRuntime {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,-10,3,0,51,7,28,100;",
        ));
        LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        )
    }

    #[test]
    fn checkpoint_respawn_restores_player_and_trigger_state() {
        let mut runtime = runtime();
        runtime.place_checkpoint();
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(runtime.player.x > 0.0);
        assert_eq!(runtime.trigger_runtime.scene.objects[0].move_offset, [100.0, 0.0]);
        runtime.player.dead = true;
        runtime.respawn();
        assert!(!runtime.player.dead);
        assert_eq!(runtime.player.x, 0.0);
        assert_eq!(runtime.trigger_runtime.scene.objects[0].move_offset, [0.0, 0.0]);
    }

    #[test]
    fn checkpoint_respawn_restores_time_warp_state() {
        let mut runtime = runtime();
        runtime.time_warp = 0.5;
        runtime.place_checkpoint();
        runtime.time_warp = 0.25;
        runtime.player.dead = true;
        runtime.respawn();
        assert_eq!(runtime.time_warp, 0.5);

        runtime.checkpoints.clear();
        runtime.time_warp = 0.25;
        runtime.player.dead = true;
        runtime.respawn();
        assert_eq!(runtime.time_warp, 1.0);
    }

    #[test]
    fn toggle_orb_input_disables_target_group() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,0,3,0,57,7;",
        ));
        let mut kernel = GameplayKernel::normal_speed();
        kernel.toggle_orbs.push(crate::level::ToggleOrb {
            collision: crate::world::SolidBox::from_level_center(50.0, 15.0, 36.0, 36.0),
            target_group: 7,
            activate_group: false,
        });
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(scene),
        );
        for _ in 0..40 {
            runtime.step(
                InputState {
                    jump_held: true,
                    ..InputState::default()
                },
                1.0 / 240.0,
            );
        }
        assert!(!runtime.trigger_runtime.scene.objects[0].active);
    }

    #[test]
    fn moving_grouped_solid_updates_gameplay_collision() {
        let level = parse_level_data(
            "kA6,0;1,1,2,100,3,15,57,7;1,901,2,-10,3,0,51,7,28,100;1,901,2,-10,3,0,51,8,28,50;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.dynamic_bindings.len(), 1);
        assert!(collision.solids.is_empty());
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.solids = collision.solids.clone();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        for _ in 0..80 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert!(!runtime.player.dead, "player died at {runtime:?}");
        assert!(runtime.player.x > 100.0);
    }

    #[test]
    fn moving_grouped_ring_updates_gameplay_interaction_geometry() {
        let level = parse_level_data(
            "kA6,0;1,36,2,100,3,15,57,7;1,901,2,-10,3,0,51,7,28,100;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.dynamic_bindings.len(), 1);
        assert!(collision.rings.is_empty());
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.rings = collision.rings.clone();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState::default(),
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        assert_eq!(runtime.kernel.cube.rings.len(), 1);
        let before = runtime.kernel.cube.rings[0].collision;
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.kernel.cube.rings.len(), 1);
        let after = runtime.kernel.cube.rings[0].collision;
        assert!((after.left - before.left - 100.0).abs() < 0.0001);
    }

    #[test]
    fn moving_grouped_teleport_updates_gameplay_interaction_geometry() {
        let level = parse_level_data(
            "kA6,0;1,2902,2,100,3,15,57,7,51,8;1,914,2,300,3,150,57,8;1,901,2,-10,3,0,51,7,28,100;1,901,2,-10,3,0,51,8,28,50;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.dynamic_bindings.len(), 1);
        assert!(collision.teleport_portals.is_empty());
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals = collision.teleport_portals.clone();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState::default(),
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        assert_eq!(runtime.kernel.teleport_portals.len(), 1);
        let before = runtime.kernel.teleport_portals[0].collision;
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.kernel.teleport_portals.len(), 1);
        let portal = &runtime.kernel.teleport_portals[0];
        assert!((portal.collision.left - before.left - 100.0).abs() < 0.0001);
        assert_eq!(portal.target_candidates, vec![[350.0, 240.0]]);
        for _ in 0..160 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert!(runtime.player.x >= 350.0, "player state {:?}", runtime.player);
        assert!((runtime.player.y - 240.0).abs() < 30.0);
    }

    #[test]
    fn removing_checkpoint_makes_respawn_restart_attempt() {
        let mut runtime = runtime();
        runtime.step(InputState::default(), 1.0 / 240.0);
        runtime.place_checkpoint();
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(runtime.remove_latest_checkpoint());
        runtime.player.dead = true;
        runtime.respawn();
        assert_eq!(runtime.player.x, 0.0);
        assert_eq!(runtime.trigger_runtime.time, 0.0);
    }
    #[test]
    fn death_respawns_after_one_second() {
        let mut runtime = runtime();
        runtime.player.dead = true;
        for _ in 0..239 {
            runtime.step(InputState::default(), 1.0 / 240.0);
            assert!(runtime.player.dead);
        }
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(!runtime.player.dead);
    }

    #[test]
    fn gravity_trigger_updates_player_gravity_multiplier() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,2066,2,-10,3,0,148,0.5;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.player.gravity_multiplier, 0.5);
    }

    #[test]
    fn player_control_jump_release_uses_original_player_selectors() {
        for (properties, primary, secondary) in [
            ("", true, true),
            (",200,1", false, true),
            (",138,1", true, false),
            (",138,1,200,1", true, true),
        ] {
            let scene = TriggerScene::from_level(&parse_level_data(&format!(
                "kA6,0;1,1932,2,-10,3,0,540,1{properties};"
            )));
            let mut runtime = LevelRuntime::new(
                PlayerState {
                    y: 105.0,
                    ..PlayerState::default()
                },
                GameplayKernel::normal_speed(),
                TriggerRuntime::new(scene),
            );
            runtime.step(InputState::default(), 1.0 / 240.0);
            assert_eq!(runtime.release_jump_next_tick, primary);
            assert_eq!(runtime.release_player2_jump_next_tick, secondary);
        }
    }

    #[test]
    fn gravity_trigger_uses_original_multiplier_clamps_and_player_selectors() {
        for (properties, expected_primary, expected_secondary) in [
            ("", 0.1, 0.1),
            (",148,3", 2.0, 2.0),
            (",148,0.5,201,1", 0.5, 1.0),
            (",148,0.5,138,1", 1.0, 0.5),
            (",148,0.5,200,1", 0.5, 1.0),
        ] {
            let scene = TriggerScene::from_level(&parse_level_data(&format!(
                "kA6,0;1,2066,2,-10,3,0{properties};"
            )));
            let mut runtime = LevelRuntime::new(
                PlayerState {
                    y: 105.0,
                    dual_active: true,
                    dual_player: Some(Box::new(PlayerState::default())),
                    ..PlayerState::default()
                },
                GameplayKernel::normal_speed(),
                TriggerRuntime::new(scene),
            );
            runtime.step(InputState::default(), 1.0 / 240.0);
            assert_eq!(runtime.player.gravity_multiplier, expected_primary);
            assert_eq!(
                runtime.player.dual_player.as_ref().unwrap().gravity_multiplier,
                expected_secondary
            );
        }
    }

    #[test]
    fn end_trigger_marks_level_completed() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,3600,2,-10,3,0;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(!runtime.completed);
        for _ in 0..240 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert!(runtime.completed);
        assert!((runtime.player.x + 10.0).abs() < 0.000_001);
        assert!((runtime.player.y - 90.0).abs() < 0.000_001);
        let x = runtime.player.x;
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.player.x, x);
    }

    #[test]
    fn end_trigger_resets_time_warp_before_completion_animation() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,3600,2,-10,3,0;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.time_warp = 0.5;
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.time_warp, 1.0);
        assert!(!runtime.completed);
    }

    #[test]
    fn instant_end_trigger_uses_target_position_group() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,100,3,30,57,7;1,3600,2,-10,3,0,71,7,487,1;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(runtime.completed);
        assert!((runtime.player.x - 100.0).abs() < 0.000_001);
        assert!((runtime.player.y - 120.0).abs() < 0.000_001);
    }

    #[test]
    fn end_trigger_spawn_id_activates_spawn_only_group() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,0,3,15,57,7;1,3600,2,-10,3,0,51,9,487,1;1,901,2,100,3,15,51,7,28,100,57,9,62,1;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(runtime.completed);
        assert_eq!(runtime.trigger_runtime.scene.objects[0].move_offset, [100.0, 0.0]);
    }

    #[test]
    fn collectible_collision_increments_item_once() {
        let level = parse_level_data("kA6,0;1,1275,2,20,3,15,80,5;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_collectibles, 1);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.collectibles = collision.collectibles.clone();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        for _ in 0..12 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert_eq!(runtime.trigger_runtime.items.get(&5).copied().unwrap_or(0), 1);
        for _ in 0..18 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert_eq!(runtime.trigger_runtime.items.get(&5).copied().unwrap_or(0), 1);
        assert!(!runtime.trigger_runtime.scene.objects[0].active);
    }

    #[test]
    fn user_coin_collision_counts_coin_without_item_mutation() {
        let level = parse_level_data("kA6,0;1,1329,2,20,3,15,80,5;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_collectibles, 1);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.collectibles = collision.collectibles.clone();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        for _ in 0..12 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert_eq!(runtime.user_coins_collected, 1);
        assert_eq!(runtime.trigger_runtime.items.get(&5).copied().unwrap_or(0), 0);
        assert!(!runtime.trigger_runtime.scene.objects[0].active);
    }

    #[test]
    fn user_coin_collection_survives_respawn_without_double_counting() {
        let level = parse_level_data("kA6,0;1,1329,2,20,3,15,80,5;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.collectibles = collision.collectibles.clone();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        for _ in 0..12 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert_eq!(runtime.user_coins_collected, 1);
        runtime.respawn();
        assert!(!runtime.trigger_runtime.scene.objects[0].active);
        for _ in 0..12 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert_eq!(runtime.user_coins_collected, 1);
        assert!(!runtime.trigger_runtime.scene.objects[0].active);
    }

    #[test]
    fn reset_collectible_restores_physical_availability() {
        let level = parse_level_data("kA6,0;1,1275,2,20,3,15,57,7,80,5;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        for _ in 0..12 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert!(!runtime.trigger_runtime.scene.objects[0].active);
        runtime.trigger_runtime.scene.objects[0].active = true;
        runtime.kernel.reset_collectible(0);
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.trigger_runtime.items.get(&5).copied().unwrap_or(0), 2);
    }

    #[test]
    fn time_warp_trigger_scales_subsequent_simulation_time() {
        let level = parse_level_data("kA6,0;1,1935,2,20,3,15,120,0.5;");
        let mut runtime = LevelRuntime::new(
            PlayerState::default(),
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        for _ in 0..20 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert_eq!(runtime.time_warp, 0.5);
        assert!(runtime.player.x < 24.0, "{}", runtime.player.x);
        assert!(runtime.player.x > 15.0, "{}", runtime.player.x);
    }

    #[test]
    fn time_warp_values_are_clamped_to_original_bounds() {
        for (value, expected) in [(0.0, 0.1), (0.05, 0.1), (3.0, 2.0), (1.5, 1.5)] {
            let level = parse_level_data(&format!(
                "kA6,0;1,1935,2,20,3,15,120,{value};"
            ));
            let mut runtime = LevelRuntime::new(
                PlayerState::default(),
                GameplayKernel::normal_speed(),
                TriggerRuntime::new(TriggerScene::from_level(&level)),
            );
            for _ in 0..20 {
                runtime.step(InputState::default(), 1.0 / 240.0);
            }
            assert_eq!(runtime.time_warp, expected);
        }
    }

    #[test]
    fn player_control_release_jump_interrupts_ship_thrust_for_one_tick() {
        let make_runtime = |level_text| {
            let mut kernel = GameplayKernel::normal_speed();
            let mut player = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.set_start_mode(&mut player, crate::GameMode::Ship);
            LevelRuntime::new(
                player,
                kernel,
                TriggerRuntime::new(TriggerScene::from_level(&parse_level_data(level_text))),
            )
        };
        let input = InputState {
            jump_held: true,
            player2_jump_held: false,
            move_left_held: false,
            move_right_held: false,
        };
        let mut controlled = make_runtime("kA6,0;1,1932,2,15,3,15,540,1;");
        let mut uncontrolled = make_runtime("kA6,0;");
        for _ in 0..20 {
            controlled.step(input, 1.0 / 240.0);
            uncontrolled.step(input, 1.0 / 240.0);
        }
        assert!(controlled.player.y < uncontrolled.player.y - 0.01,
            "{} vs {}",
            controlled.player.y,
            uncontrolled.player.y
        );
    }

    #[test]
    fn player_control_release_platformer_interrupts_directional_input() {
        let make_runtime = |level_text| {
            let mut kernel = GameplayKernel::normal_speed();
            kernel.set_platformer(true);
            LevelRuntime::new(
                PlayerState {
                    y: 105.0,
                    ..PlayerState::default()
                },
                kernel,
                TriggerRuntime::new(TriggerScene::from_level(&parse_level_data(level_text))),
            )
        };
        let input = InputState {
            move_right_held: true,
            ..InputState::default()
        };
        let mut controlled = make_runtime("kA6,0;1,1932,2,15,3,15,541,1;");
        let mut uncontrolled = make_runtime("kA6,0;");
        for _ in 0..80 {
            controlled.step(input, 1.0 / 240.0);
            uncontrolled.step(input, 1.0 / 240.0);
        }
        assert!(
            controlled.player.x < uncontrolled.player.x - 2.0,
            "{} vs {}",
            controlled.player.x,
            uncontrolled.player.x
        );
    }

    #[test]
    fn crossed_on_death_trigger_runs_toggle_action_on_death() {
        let level = parse_level_data(
            "kA6,0;1,1812,2,10,3,15,51,7;1,8,2,30,3,15;1,1,2,500,3,15,57,7;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.cube.hazards = collision.hazards.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState {
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        for _ in 0..40 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert!(runtime.player.dead);
        let target = runtime
            .trigger_runtime
            .scene
            .objects
            .iter()
            .find(|object| object.groups.contains(&7))
            .unwrap();
        assert!(!target.active);
    }

    #[test]
    fn teleport_trigger_moves_player_to_grouped_target() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,300,3,150,57,7;1,3022,2,-10,3,15,51,7;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.player.x, 300.0);
        assert_eq!(runtime.player.y, 240.0);
    }

    #[test]
    fn smooth_teleport_trigger_arms_half_second_camera_ease() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,300,3,150,57,7;1,3022,2,-10,3,15,51,7,55,1;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.camera.teleport_ease, 0.5);
    }

    #[test]
    fn multi_target_teleport_trigger_uses_shared_original_rand_sequence() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,300,3,150,57,7;1,1,2,500,3,150,57,7;1,3022,2,-10,3,15,51,7;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.player.x, 500.0);
        assert_eq!(runtime.player.y, 240.0);
        assert_ne!(
            runtime.kernel.teleport_rand_state(),
            crate::teleport_rand::initial_teleport_rand_state()
        );
    }

    #[test]
    fn teleport_trigger_applies_keep_offsets_and_gravity_mode() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,300,3,150,57,7;1,3022,2,-10,3,15,51,7,351,1,353,1,354,2;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(runtime.player.x > 300.0);
        assert!(runtime.player.y < 110.0);
        assert!(runtime.player.upside_down);
    }

    #[test]
    fn static_camera_trigger_moves_camera_to_group_main_object() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,500,3,200,57,7,34,1;1,1914,2,-10,3,15,71,7;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!((f64::from(runtime.camera.x) - (500.0 - 284.8)).abs() < 0.000_1);
        assert!((f64::from(runtime.camera.y) - (290.0 - 160.0)).abs() < 0.000_1);
    }

    #[test]
    fn static_camera_exit_restores_follow_camera_control() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,500,3,200,57,7,34,1;1,1914,2,-10,3,15,71,7;1,1914,2,2,3,15,110,1;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        for _ in 0..4 {
            runtime.step(InputState::default(), 1.0 / 240.0);
        }
        assert!(runtime.trigger_runtime.static_camera_center.is_none());
    }

    #[test]
    fn camera_zoom_offset_rotation_and_shake_reach_runtime_camera() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1913,2,-10,3,15,371,2;1,1916,2,-10,3,15,28,100,29,50;1,2015,2,-10,3,15,68,90;1,1520,2,-10,3,15,75,5,84,0,10,1;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.camera.zoom, 2.0);
        assert_eq!(runtime.camera.rotation, 90.0);
        let shake_x = runtime.trigger_runtime.camera_shake_offset[0] as f32;
        let shake_y = runtime.trigger_runtime.camera_shake_offset[1] as f32;
        let expected_x = runtime.player.x as f32 + 75.0 - 569.6 * 0.5 + 100.0 + shake_x;
        let expected_y = 50.0 + shake_y;
        assert!((runtime.camera.x - expected_x).abs() < 0.000_1);
        assert!((runtime.camera.y - expected_y).abs() < 0.000_1);
        assert_ne!(runtime.trigger_runtime.camera_shake_offset, [0.0, 0.0]);
    }

    #[test]
    fn edge_camera_trigger_clamps_camera_to_grouped_edge_objects() {
        let scene = TriggerScene::from_level(&parse_level_data(
            "kA6,0;1,1,2,100,3,15,57,7,34,1;1,2062,2,-10,3,15,164,1,51,7;",
        ));
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            GameplayKernel::normal_speed(),
            TriggerRuntime::new(scene),
        );
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert!(runtime.camera.x >= 100.0);
    }


    #[test]
    fn moving_grouped_teleport_target_updates_destination_without_moving_portal() {
        let level = parse_level_data(
            "kA6,0;1,2902,2,100,3,15,57,7,51,8;1,914,2,300,3,150,57,8;1,901,2,-10,3,0,51,8,28,50;",
        );
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.dynamic_bindings.len(), 1);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.teleport_portals = collision.teleport_portals.clone();
        kernel.dynamic_bindings = collision.dynamic_bindings.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState::default(),
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        assert_eq!(runtime.kernel.teleport_portals[0].target_candidates, vec![[300.0, 240.0]]);
        runtime.step(InputState::default(), 1.0 / 240.0);
        assert_eq!(runtime.kernel.teleport_portals[0].target_candidates, vec![[350.0, 240.0]]);
    }



    #[test]
    fn checkpoint_object_places_respawn_point_and_death_restores_it() {
        // Object 2063 at x100 activates on overlap; a spike at x220 then kills the cube,
        // and the death timer restores the player to the checkpoint position.
        let level = parse_level_data("kA6,0;1,2063,2,100,3,15;1,8,2,220,3,15;");
        let collision = crate::StaticLevelCollision::from_level(&level);
        assert_eq!(collision.checkpoints.len(), 1);
        assert_eq!(collision.stats.imported_checkpoints, 1);
        let mut kernel = GameplayKernel::normal_speed();
        kernel.checkpoints = collision.checkpoints.clone();
        kernel.cube.hazards = collision.hazards.clone();
        let mut runtime = LevelRuntime::new(
            PlayerState {
                x: 0.0,
                y: 105.0,
                ..PlayerState::default()
            },
            kernel,
            TriggerRuntime::new(TriggerScene::from_level(&level)),
        );
        let mut placed_at = None;
        for _ in 0..400 {
            runtime.step(InputState::default(), 1.0 / 240.0);
            if placed_at.is_none() && runtime.checkpoints.len() == 1 {
                placed_at = Some((runtime.player.x, runtime.player.tick));
            }
            if placed_at.is_some() && runtime.player.dead {
                break;
            }
        }
        let (checkpoint_x, _) = placed_at.expect("checkpoint object never activated");
        // Activation occurs on first hitbox overlap: the player's leading edge meets the
        // checkpoint box 30 units (player halfwidth 15 + box halfwidth 15) before its center.
        assert!(
            (checkpoint_x - 70.0).abs() < 3.0,
            "checkpoint placed at x {checkpoint_x}"
        );
        assert!(runtime.player.dead, "player never hit the spike");
        // Advance until the death timer respawns the player, then measure immediately.
        let mut respawned_x = None;
        for _ in 0..300 {
            runtime.step(InputState::default(), 1.0 / 240.0);
            if !runtime.player.dead {
                respawned_x = Some(runtime.player.x);
                break;
            }
        }
        let respawned_x = respawned_x.expect("player never respawned");
        assert!(
            (respawned_x - checkpoint_x).abs() < 1.0,
            "respawned at x {respawned_x} instead of checkpoint x {checkpoint_x}"
        );
    }


    #[test]
    fn gdh_spike_hazard_death_matches_oracle() {
        // Machine-oracle probe: the 2.2 hand-drawn spike objects 3034-3037 are type-2 hazards
        // with classic spike hitbox multipliers (object memory extraction at +0x394/0x398),
        // and a grounded cube running into object 3034 dies at tick 64 exactly like id8;
        // the colored variant 3046 is type-7 non-colliding decoration.
        for (id, expected_death) in [(3034, Some(64)), (3037, Some(64)), (3046, None)] {
            let level = parse_level_data(&format!("kA6,0;1,{id},2,100,3,15;"));
            let collision = crate::StaticLevelCollision::from_level(&level);
            let mut kernel = GameplayKernel::normal_speed();
            kernel.cube.hazards = collision.hazards.clone();
            let mut runtime = LevelRuntime::new(
                PlayerState {
                    x: 0.0,
                    y: 105.0,
                    ..PlayerState::default()
                },
                kernel,
                TriggerRuntime::new(TriggerScene::from_level(&level)),
            );
            let mut death_tick = None;
            for _ in 0..200 {
                runtime.step(InputState::default(), 1.0 / 240.0);
                if runtime.player.dead && death_tick.is_none() {
                    death_tick = Some(runtime.player.tick);
                    break;
                }
            }
            assert_eq!(
                death_tick, expected_death,
                "object {id} death tick mismatch"
            );
        }
    }


    #[test]
    fn saw98_corrected_radius_matches_oracle_death_boundary() {
        // Machine-oracle scan: a grounded cube passing beneath saw object 98 dies when the
        // saw center is at level y38 or lower and survives at y39, matching the oracle
        // radius field 9.0 (object+0x38c) rather than the radius-share fallback 12.0.
        for (level_y, expected) in [(38.0, true), (39.0, false)] {
            let level = parse_level_data(&format!("kA6,0;1,98,2,100,3,{level_y};"));
            let collision = crate::StaticLevelCollision::from_level(&level);
            let mut kernel = GameplayKernel::normal_speed();
            kernel.cube.hazards = collision.hazards.clone();
            let mut runtime = LevelRuntime::new(
                PlayerState {
                    x: 0.0,
                    y: 105.0,
                    ..PlayerState::default()
                },
                kernel,
                TriggerRuntime::new(TriggerScene::from_level(&level)),
            );
            let mut died = false;
            for _ in 0..160 {
                runtime.step(InputState::default(), 1.0 / 240.0);
                if runtime.player.dead {
                    died = true;
                    break;
                }
            }
            assert_eq!(died, expected, "saw at level y{level_y} death mismatch");
        }
    }

}
