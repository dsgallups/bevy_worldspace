use std::f32::EPSILON;

use bevy::{
    color::palettes::tailwind::{ORANGE_400, PURPLE_400},
    prelude::*,
};

use crate::{
    billboard::{BillboardOf, BillboardSet, Billboards},
    camera::WorldCamera,
};

pub struct Extremes {
    coordinate: f32,
    points: Vec<(Vec2, Vec3)>,
}
impl Default for Extremes {
    fn default() -> Self {
        Self {
            coordinate: 0.,
            points: Vec::with_capacity(4),
        }
    }
}

impl Extremes {
    fn reset(&mut self) {
        self.coordinate = 0.;
        self.points.clear();
    }
    fn set_new(&mut self, coordinate: f32, ui_point: Vec2, worldspace_point: Vec3) {
        self.coordinate = coordinate;
        self.points.clear();
        self.points.push((ui_point, worldspace_point));
    }
    fn push(&mut self, ui_point: Vec2, worldspace_point: Vec3) {
        self.points.push((ui_point, worldspace_point));
    }
    fn result(&self) -> (Vec2, Vec3) {
        if self.points.is_empty() {
            return (Vec2::ZERO, Vec3::ZERO);
        }
        let (ui_sum, world_sum) = self.points.iter().fold(
            (Vec2::ZERO, Vec3::ZERO),
            |(acc_ui, acc_world), (ui, world)| (acc_ui + *ui, acc_world + *world),
        );

        (
            ui_sum / self.points.len() as f32,
            world_sum / self.points.len() as f32,
        )
    }
}

#[derive(Default)]
struct AabbBuilder {
    west: Extremes,
    north: Extremes,
    south: Extremes,
    east: Extremes,
}
impl AabbBuilder {
    pub fn reset(&mut self) {
        self.north.reset();
        self.south.reset();
        self.east.reset();
        self.west.reset();
    }

    pub fn handle(
        &mut self,
        camera_location: Vec2,
        world_position: Vec3,
        local_vertex_position: Vec3,
    ) {
        const EPS: f32 = 4.;
        // info!(
        //     "\nPoint: {camera_location:?}\nworld position: {world_position:?}\nlocal position: {local_vertex_position:?}\ncoord: {}",
        //     self.east.coordinate
        // );
        if self.east.points.is_empty() || camera_location.x > self.east.coordinate + EPS {
            // info!("Won");
            self.east
                .set_new(camera_location.x, camera_location, world_position);
        } else if (camera_location.x - self.east.coordinate).abs() <= EPS {
            // info!("Pushing");
            self.east.push(camera_location, world_position);
        }

        if self.west.points.is_empty() || camera_location.x < self.west.coordinate + EPS {
            self.west
                .set_new(camera_location.x, camera_location, world_position);
        } else if (camera_location.x - self.west.coordinate).abs() <= EPS {
            self.west.push(camera_location, world_position);
        }

        if self.north.points.is_empty() || camera_location.y < self.north.coordinate + EPS {
            self.north
                .set_new(camera_location.y, camera_location, world_position);
        } else if (camera_location.y - self.north.coordinate).abs() <= EPS {
            self.north.push(camera_location, world_position);
        }

        if self.south.points.is_empty() || camera_location.y > self.south.coordinate + EPS {
            self.south
                .set_new(camera_location.y, camera_location, world_position);
        } else if (camera_location.y - self.south.coordinate).abs() <= EPS {
            self.south.push(camera_location, world_position);
        }
    }
}

/// Holds the most extreme vertices of each cardinal direction
#[derive(Component, Default)]
pub struct BillboardAabb {
    east: (Vec2, Vec3),
    west: (Vec2, Vec3),
    north: (Vec2, Vec3),
    south: (Vec2, Vec3),
}

impl BillboardAabb {
    fn set(&mut self, builder: &AabbBuilder) {
        self.east = builder.east.result();
        self.west = builder.west.result();
        self.north = builder.north.result();
        self.south = builder.south.result();
    }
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

// impl BillboardAabb {
//     pub fn reset(&mut self) {
//         self.east = (Vec2::ZERO, Vec3::ZERO);
//         self.west = (Vec2::ZERO, Vec3::ZERO);
//         self.north = (Vec2::ZERO, Vec3::ZERO);
//         self.south = (Vec2::ZERO, Vec3::ZERO);
//     }

//     pub fn world_positions(&self) -> [Vec3; 4] {
//         [self.east.1, self.west.1, self.north.1, self.south.1]
//     }

//     /// This function will take the location,
//     /// and determine if it's the east-most, northern-most, southern-most
//     /// or western-most point.
//     fn handle(&mut self, camera_location: Vec2, world_position: Vec3) {
//         if self.east.0 == Vec2::ZERO || camera_location.x > self.east.0.x {
//             self.east = (camera_location, world_position);
//         }

//         if self.west.0 == Vec2::ZERO || camera_location.x < self.west.0.x {
//             self.west = (camera_location, world_position);
//         }

//         // topmost point is the lowest y in screen coordinates
//         if self.north.0 == Vec2::ZERO || camera_location.y < self.north.0.y {
//             self.north = (camera_location, world_position);
//         }

//         // bottom most point is the  highest y in screen coordinates
//         if self.south.0 == Vec2::ZERO || camera_location.y > self.south.0.y {
//             self.south = (camera_location, world_position);
//         }
//     }
// }

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<DebugStuff>();
    app.add_systems(Update, update_billboard_aabb.in_set(BillboardSet::Aabb));
    app.add_systems(Update, debug.in_set(BillboardSet::UiTransform));
}

fn update_billboard_aabb(
    billboards: Populated<(&BillboardOf, &mut BillboardAabb)>,
    mesh_handles: Query<(&Mesh3d, &GlobalTransform), With<Billboards>>,
    meshes: Res<Assets<Mesh>>,
    camera: Query<(&Camera, &GlobalTransform), With<WorldCamera>>,
    mut builder: Local<AabbBuilder>,
) {
    let Ok((camera, camera_transform)) = camera.single() else {
        return;
    };

    for (billboard_of, mut billboard_aabb) in billboards {
        if let Ok((mesh_handle, glob_trns)) = mesh_handles.get(billboard_of.0)
            && let Some(mesh) = meshes.get(&mesh_handle.0)
            && let Some(positions) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            && let Some(floats) = positions.as_float3()
        {
            info!("====NEW LOOP====");
            builder.reset();
            let global_transform = glob_trns.compute_transform();

            for vertex_position in floats.iter().map(|[x, y, z]| Vec3::new(*x, *y, *z)) {
                let local_vertex_position =
                    global_transform.rotation * (global_transform.scale * vertex_position);

                let world_position = global_transform.translation
                    + (global_transform.rotation * (global_transform.scale * vertex_position));

                let Ok(cam_location) = camera.world_to_viewport(camera_transform, world_position)
                else {
                    continue;
                };
                builder.handle(cam_location, world_position, local_vertex_position);

                //billboard_aabb.handle(cam_location, world_position);
            }
            billboard_aabb.set(&builder);

            info!("====END LOOP====");

            // for position in billboard_aabb.world_positions() {
            //     commands.spawn((
            //         Mesh3d(meshes.add(Sphere::new(0.2))),
            //         MeshMaterial3d(mat.0.clone()),
            //         Transform::from_translation(position),
            //         VertexOf(mesh_e),
            //     ));
            // }
        }
    }
}

#[derive(Component)]
#[relationship_target(relationship = VertexOf)]
pub struct Vertices(Vec<Entity>);

#[derive(Component)]
#[relationship(relationship_target = Vertices)]
pub struct VertexOf(pub Entity);
fn debug(
    mut commands: Commands,
    billboards: Populated<(Entity, &BillboardAabb, Option<&Vertices>)>,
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

        spawn_fn(aabb.east.1, stuff.east.clone());
        spawn_fn(aabb.west.1, stuff.west.clone());
        spawn_fn(aabb.north.1, stuff.north.clone());
        spawn_fn(aabb.south.1, stuff.south.clone());
    }
}

/*
let Ok((mesh_handle, glob_trns)) = mesh_handles.get(billboard_of.0) else {
    continue;
};

let Some(mesh) = meshes.get(&mesh_handle.0) else {
    warn!("no mesh");
    continue;
};

let Some(positions) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
    warn!("no vertices");
    continue;
};
let Some(floats) = positions.as_float3() else {
    warn!("not floats");
    continue;
};
let global_transform = glob_trns.compute_transform();

for position in floats.iter().map(|[x, y, z]| Vec3::new(*x, *y, *z)) {
    let world_position = global_transform.translation
        + (global_transform.rotation * (global_transform.scale * position));

    let Ok(cam_location) = camera.world_to_viewport(camera_transform, world_position)
    else {
        continue;
    };

    billboard_aabb.handle(cam_location);
}
 */
