use bevy::{color::palettes::css::WHITE, prelude::*};

use crate::plant_component::PlantGrid;

pub struct SetupFieldPlugin;

impl Plugin for SetupFieldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_3d_field);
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

fn setup_3d_field(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {

    commands.spawn((Mesh3d(meshes.add(Cuboid::new(20.0, 0.1, 20.0))),
    MeshMaterial3d(materials.add(Color::from(WHITE)))));

    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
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
            base_color: Color::srgb(0.2, 0.8, 0.2),
            ..default()
        })),
        // Note: We don't add Mesh3d here yet because the system generates it later.
        // If you needed a placeholder, you would use Mesh3d(handle).
    ));

}