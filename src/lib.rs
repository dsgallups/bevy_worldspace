pub mod aabb;
pub mod ui;
//pub mod world_stuff;

use bevy::prelude::*;

use crate::aabb::AnchorAabb;

pub mod prelude {
    pub use crate::aabb::*;
    pub use crate::ui::*;
    pub use crate::{BillboardOf, Billboards, WorldCamera, WorldspacePlugin, WorldspaceSet};
}

#[derive(Component, Reflect)]
pub struct WorldCamera;

#[derive(SystemSet, Hash, PartialEq, Eq, Clone, Debug)]
pub enum WorldspaceSet {
    Aabb,
    UiTransform,
}

#[derive(Component, Reflect)]
#[require(AnchorAabb)]
pub struct Anchor;

#[derive(Component, Reflect)]
#[relationship_target(relationship = BillboardOf, linked_spawn)]
pub struct Billboards(Vec<Entity>);

#[derive(Component, Reflect)]
#[relationship(relationship_target = Billboards)]
pub struct BillboardOf(pub Entity);

pub struct WorldspacePlugin;

impl Plugin for WorldspacePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (WorldspaceSet::Aabb, WorldspaceSet::UiTransform).chain(),
        );

        app.add_plugins((ui::plugin, aabb::plugin));
    }
}
