use crate::{CameraState, GameplayKernel, PlayerState, TriggerRuntime};

/// Complete snapshot of the currently represented deterministic player simulation.
///
/// Geometry Dash practice checkpoints also restore interactive object and trigger state. The
/// cloned gameplay kernel preserves the input/collision latches represented by GDRust. Snapshots
/// can additionally include the trigger runtime so dynamic scene state is restored with the player.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationSnapshot {
    pub player: PlayerState,
    pub kernel: GameplayKernel,
    pub camera: CameraState,
    pub trigger_runtime: Option<TriggerRuntime>,
    pub time_warp: f64,
}

impl SimulationSnapshot {
    pub fn capture(player: &PlayerState, kernel: &GameplayKernel, camera: &CameraState) -> Self {
        Self {
            player: player.clone(),
            kernel: kernel.clone(),
            camera: camera.clone(),
            trigger_runtime: None,
            time_warp: 1.0,
        }
    }

    pub fn capture_with_triggers(
        player: &PlayerState,
        kernel: &GameplayKernel,
        camera: &CameraState,
        trigger_runtime: &TriggerRuntime,
    ) -> Self {
        let mut snapshot = Self::capture(player, kernel, camera);
        snapshot.trigger_runtime = Some(trigger_runtime.clone());
        snapshot
    }

    pub fn restore(
        &self,
        player: &mut PlayerState,
        kernel: &mut GameplayKernel,
        camera: &mut CameraState,
    ) {
        *player = self.player.clone();
        *kernel = self.kernel.clone();
        *camera = self.camera.clone();
    }

    pub fn restore_with_triggers(
        &self,
        player: &mut PlayerState,
        kernel: &mut GameplayKernel,
        camera: &mut CameraState,
        trigger_runtime: &mut TriggerRuntime,
    ) {
        self.restore(player, kernel, camera);
        if let Some(snapshot_runtime) = &self.trigger_runtime {
            *trigger_runtime = snapshot_runtime.clone();
        }
    }
}

/// LIFO practice-checkpoint store. The store itself is deterministic and cloneable so it can be
/// included in a larger level-runtime snapshot later.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PracticeCheckpointStore {
    snapshots: Vec<SimulationSnapshot>,
}

impl PracticeCheckpointStore {
    pub fn place(&mut self, snapshot: SimulationSnapshot) {
        self.snapshots.push(snapshot);
    }

    pub fn remove_latest(&mut self) -> Option<SimulationSnapshot> {
        self.snapshots.pop()
    }

    pub fn clear(&mut self) {
        self.snapshots.clear();
    }

    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }

    pub fn restore_latest(
        &self,
        player: &mut PlayerState,
        kernel: &mut GameplayKernel,
        camera: &mut CameraState,
    ) -> bool {
        let Some(snapshot) = self.snapshots.last() else {
            return false;
        };
        snapshot.restore(player, kernel, camera);
        true
    }

    pub fn latest(&self) -> Option<&SimulationSnapshot> {
        self.snapshots.last()
    }

    pub fn restore_latest_with_triggers(
        &self,
        player: &mut PlayerState,
        kernel: &mut GameplayKernel,
        camera: &mut CameraState,
        trigger_runtime: &mut TriggerRuntime,
    ) -> bool {
        let Some(snapshot) = self.snapshots.last() else {
            return false;
        };
        snapshot.restore_with_triggers(player, kernel, camera, trigger_runtime);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PhysicsKernel;

    #[test]
    fn checkpoint_restores_player_kernel_and_camera_state() {
        let mut player = PlayerState {
            x: 10.0,
            y: 105.0,
            velocity_y: 3.0,
            ..PlayerState::default()
        };
        let mut kernel = GameplayKernel::normal_speed();
        let mut camera = CameraState::default();
        kernel.step(&mut player, crate::InputState::default(), 1.0 / 240.0);
        camera.x = -100.0;
        camera.y = 12.0;

        let snapshot = SimulationSnapshot::capture(&player, &kernel, &camera);
        let mut store = PracticeCheckpointStore::default();
        store.place(snapshot.clone());

        player.x += 100.0;
        player.dead = true;
        kernel.set_speed(crate::PlayerSpeed::Fastest);
        camera.x = 500.0;

        assert!(store.restore_latest(&mut player, &mut kernel, &mut camera));
        assert_eq!(player, snapshot.player);
        assert_eq!(kernel, snapshot.kernel);
        assert_eq!(camera, snapshot.camera);
    }

    #[test]
    fn empty_checkpoint_restore_is_inert() {
        let mut player = PlayerState::default();
        let mut kernel = GameplayKernel::normal_speed();
        let mut camera = CameraState::default();
        let store = PracticeCheckpointStore::default();
        assert!(!store.restore_latest(&mut player, &mut kernel, &mut camera));
    }
}
