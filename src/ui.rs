use crate::{BillboardSet, WorldCamera, prelude::*};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup);
    app.add_systems(
        Update,
        update_billboard_transforms.in_set(BillboardSet::UiTransform),
    );
    app.add_observer(on_new_ui_billboard);
}
#[derive(Component)]
pub struct BillboardRootNode;

fn setup(mut commands: Commands) {
    commands.spawn((
        Name::new("Billboard Root Node"),
        Node {
            position_type: PositionType::Relative,
            width: percent(100.),
            height: percent(100.),
            ..default()
        },
        BillboardRootNode,
    ));
}

fn on_new_ui_billboard(
    ev: On<Insert, BillboardOf>,
    mut commands: Commands,
    root: Query<Entity, With<BillboardRootNode>>,
) {
    let Ok(root) = root.single() else {
        #[cfg(feature = "log")]
        error!("There isn't only one root node! Was it despawned?");
        return;
    };
    //todo: what if the user has a child here?
    commands.entity(ev.event_target()).insert(ChildOf(root));
}

fn update_billboard_transforms(
    billboards: Populated<(&mut UiTransform, &BillboardOf, &BillboardAabb)>,
    transforms: Query<&GlobalTransform>,
    mesh_handles: Query<&Mesh3d>,
    meshes: Res<Assets<Mesh>>,
    camera: Query<(&Camera, &GlobalTransform), With<WorldCamera>>,
) {
    let Ok((camera, camera_global_transform)) = camera.single() else {
        return;
    };
    for (mut ui_transform, billboard_of, billboard_aabb) in billboards {
        let Ok(target_transform) = transforms.get(billboard_of.0) else {
            #[cfg(feature = "log")]
            warn!("No global transform found for the target of a billboard!");
            continue;
        };
        if let Ok(mesh_handle) = mesh_handles.get(billboard_of.0)
            && let Some(meshes) = meshes.get(&mesh_handle.0)
        {
            // let Ok(val) = camera.world_to_viewport(
            //     camera_global_transform,
            //     target_transform.compute_transform().translation,
            // ) else {
            //     warn!("Couldn't calculate the viewport location of a transform!");
            //     continue;
            // };
            // ui_transform.translation = Val2 {
            //     x: Val::Px(val.x),
            //     y: Val::Px(val.y),
            // };
        } else {
            // let Ok(val) = camera.world_to_viewport(
            //     camera_global_transform,
            //     target_transform.compute_transform().translation,
            // ) else {
            //     warn!("Couldn't calculate the viewport location of a transform!");
            //     continue;
            // };
            // ui_transform.translation = Val2 {
            //     x: Val::Px(val.x),
            //     y: Val::Px(val.y),
            // };
        }

        //todo
    }
}
