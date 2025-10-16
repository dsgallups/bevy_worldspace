use std::f32::consts::FRAC_PI_2;

use bevy::{
    color::palettes::tailwind::{BLUE_300, ORANGE_400, PURPLE_400, RED_300},
    prelude::*,
    window::WindowResolution,
};
use bevy_worldspace::{Anchor, prelude::*};

fn main() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(1920, 1080),
                ..default()
            }),
            ..default()
        }),
        WorldspacePlugin,
    ));
    app.init_resource::<DebugStuff>();
    app.add_systems(Startup, setup).add_systems(
        Update,
        (rotate_anchors, insert_anchor_spheres)
            .chain()
            .after(WorldspaceSet::Aabb),
    );
    app.run();
}

#[derive(Resource)]
struct DebugStuff {
    mesh: Handle<Mesh>,
    west: Handle<StandardMaterial>,
    east: Handle<StandardMaterial>,
    north: Handle<StandardMaterial>,
    south: Handle<StandardMaterial>,
}
impl FromWorld for DebugStuff {
    fn from_world(world: &mut World) -> Self {
        let mesh = world.resource_mut::<Assets<Mesh>>().add(Sphere::new(0.2));
        let mut mat = world.resource_mut::<Assets<StandardMaterial>>();
        Self {
            mesh,
            east: mat.add(Color::from(ORANGE_400)),
            west: mat.add(Color::from(PURPLE_400)),
            north: mat.add(Color::WHITE),
            south: mat.add(Color::BLACK),
        }
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        WorldCamera,
        Camera3d::default(),
        Transform::from_translation(Vec3::splat(8.)).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight::default(),
        Transform::from_xyz(0., 4., 2.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    //floor
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(4.))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
    ));

    commands.spawn((
        Anchor::default(),
        Mesh3d(meshes.add(Sphere::default())),
        MeshMaterial3d(materials.add(Color::Srgba(RED_300))),
        Transform::from_xyz(2., 1., -2.),
    ));

    commands.spawn((
        Anchor::default(),
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(Color::Srgba(BLUE_300))),
        Transform::from_xyz(-2., 1., 2.),
    ));
}

#[derive(Component)]
#[relationship_target(relationship = VertexOf)]
pub struct Vertices(Vec<Entity>);

#[derive(Component)]
#[relationship(relationship_target = Vertices)]
pub struct VertexOf(pub Entity);
fn insert_anchor_spheres(
    mut commands: Commands,
    billboards: Populated<(Entity, &AnchorAabb, Option<&Vertices>)>,
    stuff: Res<DebugStuff>,
) {
    for (entity, aabb, vertices) in billboards {
        if let Some(vertices) = vertices {
            for v in &vertices.0 {
                commands.entity(*v).despawn();
            }
        }
        let mut spawn_fn = |position: Vec3, material: Handle<StandardMaterial>| {
            commands.spawn((
                Mesh3d(stuff.mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(position),
                VertexOf(entity),
            ));
        };

        spawn_fn(aabb.world_east(), stuff.east.clone());
        spawn_fn(aabb.world_west(), stuff.west.clone());
        spawn_fn(aabb.world_north(), stuff.north.clone());
        spawn_fn(aabb.world_south(), stuff.south.clone());
    }
}

fn rotate_anchors(transforms: Query<&mut Transform, With<Anchor>>, time: Res<Time>) {
    for mut transform in transforms {
        let sin = time.elapsed_secs().sin();
        let cos = time.elapsed_secs().cos();
        transform.rotation = Quat::from_euler(EulerRot::XYZ, 0., sin, cos);
    }

    //
}
