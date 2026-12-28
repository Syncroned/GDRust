use std::collections::{HashMap, HashSet};

use super::easing::ease;
use super::scene::{TriggerKind, TriggerObject, TriggerScene};

#[derive(Debug, Clone, PartialEq)]
enum TweenKind {
    Move { delta: [f64; 2] },
    Rotate { degrees: f64 },
    Scale { scale: [f64; 2] },
    Alpha { group: i32, from: f64, to: f64 },
}

#[derive(Debug, Clone, PartialEq)]
struct TweenTarget {
    index: usize,
    last_progress: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Tween {
    elapsed: f64,
    duration: f64,
    easing: i32,
    easing_rate: f64,
    targets: Vec<TweenTarget>,
    kind: TweenKind,
}

/// Trigger execution state for a static level scene.
///
/// This is the initial execution foundation, not yet the complete 2.2 trigger system:
/// crossing, touch, spawn delay, group disabling, move/rotate/scale/alpha tweens and GD's
/// easing table are represented, while color/pulse/area/lock and gameplay-coupled triggers
/// remain separate work.
#[derive(Debug, Clone, PartialEq)]
pub struct TriggerRuntime {
    pub scene: TriggerScene,
    pub group_opacity: HashMap<i32, f64>,
    fired: Vec<bool>,
    touch_inside: Vec<bool>,
    disabled_groups: HashSet<i32>,
    spawn_queue: Vec<(f64, i32)>,
    tweens: Vec<Tween>,
    next_crossing: usize,
    pub time: f64,
    pub player_x: f64,
    pub player_y: f64,
}

impl TriggerRuntime {
    pub fn new(scene: TriggerScene) -> Self {
        let fired = vec![false; scene.triggers.len()];
        let touch_inside = vec![false; scene.triggers.len()];
        Self {
            scene,
            group_opacity: HashMap::new(),
            fired,
            touch_inside,
            disabled_groups: HashSet::new(),
            spawn_queue: Vec::new(),
            tweens: Vec::new(),
            next_crossing: 0,
            time: 0.0,
            player_x: 0.0,
            player_y: 0.0,
        }
    }

    pub fn active_tween_count(&self) -> usize {
        self.tweens.len()
    }

    pub fn advance(&mut self, player_x: f64, dt_seconds: f64) {
        self.advance_with_player(player_x, 0.0, dt_seconds);
    }

    pub fn advance_with_player(&mut self, player_x: f64, player_y: f64, dt_seconds: f64) {
        self.time += dt_seconds;
        self.player_x = player_x;
        self.player_y = player_y;
        self.fire_due_spawns();
        self.fire_crossed_triggers();
        self.fire_touch_triggers();
        self.advance_tweens(dt_seconds);
    }

    fn fire_due_spawns(&mut self) {
        let mut index = 0;
        while index < self.spawn_queue.len() {
            if self.spawn_queue[index].0 <= self.time {
                let (_, group) = self.spawn_queue.remove(index);
                self.spawn_group(group);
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
            if trigger.spawn_only || trigger.touch || self.trigger_disabled(trigger) {
                continue;
            }
            if trigger.multi || !self.fired[index] {
                self.fired[index] = true;
                self.activate(index);
            }
        }
    }

    fn fire_touch_triggers(&mut self) {
        for index in 0..self.scene.triggers.len() {
            let trigger = &self.scene.triggers[index];
            if !trigger.touch || self.trigger_disabled(trigger) {
                self.touch_inside[index] = false;
                continue;
            }
            let inside = (self.player_x - trigger.x).abs() <= trigger.radius + 15.0
                && (self.player_y - trigger.y).abs() <= trigger.radius + 15.0;
            let was_inside = std::mem::replace(&mut self.touch_inside[index], inside);
            if inside && !was_inside && (trigger.multi || !self.fired[index]) {
                self.fired[index] = true;
                self.activate(index);
            }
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
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.groups.contains(&group))
            .map(|(index, _)| index)
            .collect()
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

    fn spawn_group(&mut self, group: i32) {
        let indices: Vec<usize> = self
            .scene
            .triggers
            .iter()
            .enumerate()
            .filter(|(_, trigger)| {
                trigger.spawn_only
                    && trigger.groups.contains(&group)
                    && !self.trigger_disabled(trigger)
            })
            .map(|(index, _)| index)
            .collect();
        for index in indices {
            if self.scene.triggers[index].multi || !self.fired[index] {
                self.fired[index] = true;
                self.activate(index);
            }
        }
    }

    fn activate(&mut self, trigger_index: usize) {
        let trigger = self.scene.triggers[trigger_index].clone();
        match trigger.kind {
            TriggerKind::Move => self.start_object_tween(
                &trigger,
                TweenKind::Move {
                    delta: trigger.move_delta,
                },
            ),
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
                        elapsed: 0.0,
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
            TriggerKind::Toggle => {
                if trigger.activate_group {
                    self.disabled_groups.remove(&trigger.target_group);
                } else {
                    self.disabled_groups.insert(trigger.target_group);
                }
                for index in self.target_indices(trigger.target_group) {
                    self.scene.objects[index].active = trigger.activate_group;
                }
            }
            TriggerKind::Spawn => {
                self.spawn_queue.push((
                    self.time + trigger.spawn_delay.max(0.0),
                    trigger.target_group,
                ));
            }
        }
    }

    fn start_object_tween(&mut self, trigger: &TriggerObject, kind: TweenKind) {
        let target_indices = self.target_indices(trigger.target_group);
        if target_indices.is_empty() {
            return;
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
            elapsed: 0.0,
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

    fn advance_tweens(&mut self, dt_seconds: f64) {
        let mut index = 0;
        while index < self.tweens.len() {
            let tween = &mut self.tweens[index];
            tween.elapsed += dt_seconds;
            let progress = ease(
                tween.elapsed / tween.duration,
                tween.easing,
                tween.easing_rate,
            );
            let mut targets = tween.targets.clone();
            let kind = tween.kind.clone();
            match &kind {
                TweenKind::Alpha { group, from, to } => {
                    self.group_opacity
                        .insert(*group, from + (to - from) * progress);
                }
                _ => self.apply_object_tween_step(&mut targets, &kind, progress),
            }
            let finished = progress >= 1.0;
            let tween = &mut self.tweens[index];
            tween.targets = targets;
            if finished {
                self.tweens.remove(index);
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
                TweenKind::Alpha { .. } => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gd_level::parse_level_data;

    use super::TriggerRuntime;
    use crate::triggers::TriggerScene;

    fn runtime(level: &str) -> TriggerRuntime {
        TriggerRuntime::new(TriggerScene::from_level(&parse_level_data(level)))
    }

    #[test]
    fn crossing_move_trigger_applies_eased_incremental_deltas() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,10,3,15,51,7,28,100,29,50,10,1,30,2,85,2;",
        );
        runtime.advance(11.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [25.0, 12.5]);
        assert_eq!(runtime.active_tween_count(), 1);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 50.0]);
        assert_eq!(runtime.active_tween_count(), 0);
    }

    #[test]
    fn instant_move_rotate_and_scale_update_scene_state() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,10,3,15,51,7,28,100,29,50;1,1346,2,11,3,15,51,7,68,90;1,2067,2,12,3,15,51,7,150,2,151,3;",
        );
        runtime.advance(13.0, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 50.0]);
        assert_eq!(runtime.scene.objects[0].rotation_offset, 90.0);
        assert_eq!(runtime.scene.objects[0].scale_multiplier, [2.0, 3.0]);
    }

    #[test]
    fn toggle_disables_member_triggers_and_objects() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1049,2,5,3,15,51,9;1,901,2,6,3,15,51,7,28,100,57,9;",
        );
        runtime.advance(7.0, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 0.0]);
        assert!(!runtime.scene.objects[2].active);
    }

    #[test]
    fn spawn_trigger_fires_spawn_only_group_after_delay() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1268,2,10,3,15,51,9,63,0.5;1,901,2,100,3,15,51,7,28,100,57,9,62,1;",
        );
        runtime.advance(11.0, 0.4);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 0.0]);
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 0.0]);
    }

    #[test]
    fn touch_trigger_uses_player_overlap_rising_edge() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,901,2,50,3,20,51,7,28,100,11,1,87,1;",
        );
        runtime.advance_with_player(100.0, 0.0, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [0.0, 0.0]);
        runtime.advance_with_player(45.0, 20.0, 0.0);
        assert_eq!(runtime.scene.objects[0].move_offset, [100.0, 0.0]);
    }

    #[test]
    fn alpha_trigger_tweens_group_opacity() {
        let mut runtime = runtime(
            "kA6,0;1,1,2,0,3,15,57,7;1,1007,2,10,3,15,51,7,35,0.25,10,1;",
        );
        runtime.advance(11.0, 0.5);
        assert_eq!(runtime.group_opacity.get(&7), Some(&0.625));
        runtime.advance(12.0, 0.5);
        assert_eq!(runtime.group_opacity.get(&7), Some(&0.25));
    }
}
