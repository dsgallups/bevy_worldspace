use crate::prelude::*;
use bevy::prelude::*;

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
        #[expect(unused_variables)] local_vertex_position: Vec3,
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
    pub fn ui_east(&self) -> Vec2 {
        self.east.0
    }
    pub fn world_east(&self) -> Vec3 {
        self.east.1
    }

    pub fn ui_west(&self) -> Vec2 {
        self.west.0
    }
    pub fn world_west(&self) -> Vec3 {
        self.west.1
    }

    pub fn ui_north(&self) -> Vec2 {
        self.north.0
    }
    pub fn world_north(&self) -> Vec3 {
        self.north.1
    }

    pub fn ui_south(&self) -> Vec2 {
        self.south.0
    }
    pub fn world_south(&self) -> Vec3 {
        self.south.1
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, update_billboard_aabb.in_set(BillboardSet::Aabb));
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
            }
            billboard_aabb.set(&builder);
        }
    }
}
