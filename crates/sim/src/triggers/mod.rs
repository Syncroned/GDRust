pub mod color;
pub mod easing;
pub mod runtime;
pub mod scene;

pub use color::{HsvAdjust, transform_color};
pub use runtime::{PulseEffect, TriggerRuntime};
pub use scene::{
    AreaTintState, AreaTintValue, ColorChannelState, SceneObject, TriggerKind, TriggerObject,
    TriggerScene,
};
