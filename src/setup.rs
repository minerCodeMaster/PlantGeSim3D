use bevy::{prelude::*};

use crate::plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid, PlantManager};

pub struct SetupFieldPlugin;

impl Plugin for SetupFieldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_3d_field, setup_ground).chain()).init_resource::<PlantManager>();
    }
}


#[derive(Debug, Component, Deref, DerefMut)]
struct CameraSensitivity(Vec2);

impl Default for CameraSensitivity {
    fn default() -> Self {
        Self(
            Vec2::new(0.003, 0.002),
        )
    }
}

fn setup_ground(mut query: Query<&mut PlantGrid>) {
    for mut grid in query.iter_mut() {        
        let center_y = GRID_Y / 2 - 1;
        
        for x in 0..GRID_X {
            for z in 0..GRID_Z {
                let idx = PlantGrid::get_index(x, center_y, z);
                if idx < grid.cells.len() {
                    grid.cells[idx].cell_type = 2; // Ground
                    grid.cells[idx].plant_id = 0;  // Irrelevant for ground
                }
            }
        }
        grid.is_dirty = true;
    }
}

fn setup_3d_field(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {

    commands.spawn((
        // PointLight {
        //     ..default()
        // },
        // AmbientLight {
        //     color: Color::WHITE,
        //     brightness: 0.2,
        //     affects_lightmapped_meshes: true
        // },
        DirectionalLight {
            color: Color::WHITE,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -std::f32::consts::FRAC_PI_4, // Pitch
            std::f32::consts::FRAC_PI_4,  // Yaw
            0.0,                          // Roll
        )),
    ));

    commands.spawn((
        Camera3d::default(),
        CameraSensitivity::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        PlantGrid::default(),
        // Transform and Visibility are now often automatically required, 
        // but explicit Transform is good practice.
        Transform::default(), 
        Visibility::default(),
        
        // FIX: Use MeshMaterial3d for the material
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            ..default()
        })),
        // Note: We don't add Mesh3d here yet because the system generates it later.
        // If you needed a placeholder, you would use Mesh3d(handle).
    ));

}