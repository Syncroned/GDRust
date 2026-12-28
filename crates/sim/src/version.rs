use serde::{Deserialize, Serialize};

/// Geometry Dash versions relevant to parsing and compatibility work. Geometry Dash 2.2 is the
/// canonical runtime target; all older values are compatibility labels only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GameVersion {
    Pre20,
    V20,
    V21,
    #[default]
    V22,
}

/// Version-specific behavior must live behind explicit compatibility seams rather than arbitrary
/// checks distributed through physics, rendering, triggers or camera code.
pub trait VersionedBehavior {
    fn version(&self) -> GameVersion {
        GameVersion::V22
    }
}
