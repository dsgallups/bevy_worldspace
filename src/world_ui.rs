use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::render_resource::{TextureFormat, TextureUsages},
};

use crate::camera::WorldCamera;

#[derive(Component, Reflect, Default)]
pub struct WorldBillboard {}

#[derive(Component, Reflect, Default)]
pub struct ActiveWorldBillboard {}

/// This is only used for despawning automatically
#[derive(Component, Reflect)]
#[relationship(relationship_target = ForTextureCamera)]
struct TextureCameraOf(pub Entity);

/// This is only used for despawning automatically
#[derive(Component, Reflect)]
#[relationship_target(relationship = TextureCameraOf, linked_spawn)]
struct ForTextureCamera(Entity);

pub(super) fn plugin(app: &mut App) {
    app.add_observer(on_new_world_billboard);
}

fn on_new_world_billboard(
    ev: On<Insert, WorldBillboard>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    parents: Query<&ChildOf>,
    camera: Query<&GlobalTransform, With<WorldCamera>>,
) {
    let Ok(camera_transform) = camera.single() else {
        return;
    };

    let billboard_node = ev.event_target();

    let mut image = Image::new_target_texture(512, 512, TextureFormat::Rgba8UnormSrgb);

    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;

    let image_handle = images.add(image);

    let texture_camera = commands
        .spawn((
            Name::new("Texture Camera"),
            Camera2d,
            Camera {
                order: -2,
                target: RenderTarget::Image(image_handle.clone().into()),
                ..default()
            },
        ))
        .id();

    let root_node = commands
        .spawn((
            Node {
                width: px(20.),
                height: px(20.),
                ..default()
            },
            UiTargetCamera(texture_camera),
        ))
        .id();

    let material_handle = materials.add(StandardMaterial {
        base_color_texture: Some(image_handle),
        reflectance: 0.02,
        unlit: false,
        ..default()
    });

    let camera_transform = camera_transform.compute_transform();

    let render_entity_transform = Transform {
        rotation: camera_transform.rotation,
        ..default()
    };

    let mut render_entity = commands.spawn((
        Name::new("UI Render Entity"),
        Mesh3d(meshes.add(Rectangle::from_size(Vec2::splat(3.)))),
        render_entity_transform,
        MeshMaterial3d(material_handle),
        ActiveWorldBillboard::default(),
    ));

    if let Ok(parent) = parents.get(billboard_node) {
        render_entity.insert(ChildOf(parent.0));
    }
    let render_entity = render_entity.id();

    commands
        .entity(texture_camera)
        .insert(TextureCameraOf(render_entity));

    commands.entity(billboard_node).insert(ChildOf(root_node));
}
