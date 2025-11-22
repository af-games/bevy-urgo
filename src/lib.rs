pub mod helpers;
pub use helpers::*;

pub struct UrgoPlugins;
use bevy::{app::PluginGroup, app::PluginGroupBuilder};
impl PluginGroup for UrgoPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(HelpersPlugin)
    }
}

pub mod prelude {
    pub use crate::helpers::{
        GlobalTransformHelper, Isometry2dHelper, TransformHelper, 
        TransformHelperBoth, Vec2Helper,TransformHelperMut
    };
}
