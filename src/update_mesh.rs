use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, prelude::*};
use crate::plant_component::{Cell, GRID_X, GRID_Y, GRID_Z, PlantGrid, PlantManager};
use block_mesh::{RIGHT_HANDED_Y_UP_CONFIG, greedy_quads};
use ndshape::ConstShape;

use crate::plant_component::{MeshShape, P_X, P_Y, P_Z, SimShape};

pub struct UpdateMeshPlugin;

impl Plugin for UpdateMeshPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_plant_mesh);
    }
}

fn update_plant_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut query: Query<(Entity, &mut PlantGrid, Option<&Mesh3d>)>,
    manager: Res<PlantManager>,
) {
    for (entity, mut grid, mesh_handle) in query.iter_mut() {
        if !grid.is_dirty { continue; }
        
        // 1. Prepare a Padded Buffer
        // block_mesh needs 1 layer of empty voxels around the data to generate edge faces.
        let mut padded_voxels = vec![Cell::default(); MeshShape::SIZE as usize];

        // 2. Copy Sim Data into Padded Buffer
        // We iterate our Sim Grid and place it into the center of the Padded Grid.
        for i in 0..SimShape::SIZE {
            let [x, y, z] = SimShape::delinearize(i);
            // Offset by +1 to center it in the padding
            let padded_idx = MeshShape::linearize([x + 1, y + 1, z + 1]);
            padded_voxels[padded_idx as usize] = grid.cells[i as usize];
        }

        // 3. Generate the Mesh (Greedy Quads)
        let mut buffer = block_mesh::GreedyQuadsBuffer::new(padded_voxels.len());
        greedy_quads(
            &padded_voxels,
            &MeshShape {},
            [0; 3],
        [P_X - 1, P_Y - 1, P_Z - 1],
            &RIGHT_HANDED_Y_UP_CONFIG.faces, // <--- Pass the faces array, not the struct
            &mut buffer,
        );

        // 4. Convert Quads to Bevy Mesh Attributes
        let num_quads = buffer.quads.num_quads();
        if num_quads == 0 {
            continue;
        }

        let num_indices = num_quads * 6;
        let num_vertices = num_quads * 4;
        
        let mut indices = Vec::with_capacity(num_indices);
        let mut positions = Vec::with_capacity(num_vertices);
        let mut normals = Vec::with_capacity(num_vertices);
        let mut colors: Vec<[f32; 4]> = Vec::with_capacity(num_quads * 4);

        // Iterate over the groups (one group per face direction)
        for (group_id, face_quads) in buffer.quads.groups.into_iter().enumerate() {
    
            // 2. Get the face metadata (normals, indices pattern) for this specific direction
            let face = &RIGHT_HANDED_Y_UP_CONFIG.faces[group_id];

            // 3. Iterate over the actual quads in this group
            for quad in face_quads {
                let voxel_index = MeshShape::linearize(quad.minimum) as usize;
                let cell = &padded_voxels[voxel_index];

                let voxel_color = match cell.cell_type {
                    2 => [0.28, 0.20, 0.14, 1.0], // Constant Ground Color
                    1 | 3 => {
                        // Look up the genome color!
                        if let Some(plant) = manager.get_plant(cell.plant_id) {
                            plant.genome.color_trait
                        } else {
                            [1.0, 0.0, 1.0, 1.0] // Error Magenta (Plant ID not found)
                        }
                    },
                    _ => [1.0, 1.0, 1.0, 0.0], // Invisible/Air
                };
                
                indices.extend_from_slice(&face.quad_mesh_indices(positions.len() as u32));
                positions.extend_from_slice(&face.quad_mesh_positions(&quad, 1.0));
                normals.extend_from_slice(&face.quad_mesh_normals());

                for _ in 0..4 {
                    colors.push(voxel_color);
                }
            }
        }

        let shift_x = (GRID_X as f32 / 2.0) + 1.0; 
        let shift_y = (GRID_Y as f32 / 2.0) + 1.0;
        let shift_z = (GRID_Z as f32 / 2.0) + 1.0;

        for p in positions.iter_mut() {
            p[0] -= shift_x;
            p[1] -= shift_y;
            p[2] -= shift_z;
        }

        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_indices(Indices::U32(indices));

        // If mesh handle exists, update it. If not, spawn new.
        if let Some(handle) = mesh_handle {
            let _ = meshes.get_mut(handle).map(|m| *m = mesh);
        } else {
            commands.entity(entity).insert(Mesh3d(meshes.add(mesh)));
        }

        grid.is_dirty = false;
    }
}
