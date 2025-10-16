pub mod aabb;
#[cfg(feature = "ui")]
pub mod ui;
//pub mod world_stuff;

use bevy::prelude::*;

use crate::aabb::BillboardAabb;

pub mod prelude {
    pub use crate::aabb::*;
    #[cfg(feature = "ui")]
    pub use crate::ui::*;
    pub use crate::{BillboardOf, BillboardSet, Billboards, WorldCamera, WorldspacePlugin};
}

#[derive(Component, Reflect)]
pub struct WorldCamera;

#[derive(SystemSet, Hash, PartialEq, Eq, Clone, Debug)]
pub enum BillboardSet {
    Aabb,
    UiTransform,
}

#[derive(Component, Reflect)]
#[relationship_target(relationship = BillboardOf, linked_spawn)]
pub struct Billboards(Vec<Entity>);

#[derive(Component, Reflect)]
#[relationship(relationship_target = Billboards)]
#[require(BillboardAabb)]
pub struct BillboardOf(pub Entity);

pub struct WorldspacePlugin;

impl Plugin for WorldspacePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (BillboardSet::Aabb, BillboardSet::UiTransform).chain(),
        );

        app.add_plugins((ui::plugin, aabb::plugin));
    }
}
