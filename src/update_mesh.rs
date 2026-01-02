use std::collections::HashMap;

use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, prelude::*, tasks::{AsyncComputeTaskPool, Task}};
use futures_lite::future;
use crate::plant_component::{Cell, GRID_X, GRID_Y, GRID_Z, PlantGrid, PlantManager};
use block_mesh::{RIGHT_HANDED_Y_UP_CONFIG, greedy_quads};
use ndshape::ConstShape;

use crate::plant_component::{MeshShape, P_X, P_Y, P_Z, SimShape};

// A component to tag entities that are currently calculating a mesh
#[derive(Component)]
pub struct MeshTask(Task<Mesh>);

pub struct UpdateMeshPlugin;

impl Plugin for UpdateMeshPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
                schedule_mesh_task,
                apply_mesh_task
            ));
    }
}

// SYSTEM 1: Schedule the heavy work (Runs on Main Thread, but is very fast)
fn schedule_mesh_task(
    mut commands: Commands,
    mut query: Query<(Entity, &mut PlantGrid), Without<MeshTask>>, // Only query grids NOT currently updating
    manager: Res<PlantManager>,
) {
    let thread_pool = AsyncComputeTaskPool::get();

    for (entity, mut grid) in query.iter_mut() {
        if !grid.is_dirty { continue; }
        
        // 1. Snapshot the data needed for the thread
        // We MUST clone the data because the thread needs to own it.
        // (If grid.cells is huge, this copy is the only cost on the main thread, but it's basically a `memcpy`)
        let cells_snapshot = grid.cells.clone(); 
        grid.is_dirty = false; // Mark clean immediately so we don't spam tasks

        // 2. Extract Color Map
        // We can't access 'Res<PlantManager>' in the thread, so we extract just the colors we need now.
        let mut color_map: HashMap<u32, [f32; 4]> = HashMap::new();
        for plant_id in cells_snapshot.iter().filter_map(|c| Some(c.plant_id)) {
            if !color_map.contains_key(&plant_id) {
                if let Some(plant) = manager.get_plant(plant_id) {
                    color_map.insert(plant_id, plant.genome.color_trait);
                }
            }
        }

        // 3. Spawn the Task
        let task = thread_pool.spawn(async move {
            // --- THIS RUNS IN BACKGROUND ---
            
            // A. Prepare Padding (Same logic as before, just in background)
            let mut padded_voxels = vec![Cell::default(); MeshShape::SIZE as usize];
            for i in 0..SimShape::SIZE {
                let [x, y, z] = SimShape::delinearize(i);
                let padded_idx = MeshShape::linearize([x + 1, y + 1, z + 1]);
                padded_voxels[padded_idx as usize] = cells_snapshot[i as usize];
            }

            // B. Greedy Quads
            let mut buffer = block_mesh::GreedyQuadsBuffer::new(padded_voxels.len());
            greedy_quads(
                &padded_voxels,
                &MeshShape {},
                [0; 3],
                [P_X - 1, P_Y - 1, P_Z - 1],
                &RIGHT_HANDED_Y_UP_CONFIG.faces,
                &mut buffer,
            );

            // C. Build Mesh Attributes
            let num_quads = buffer.quads.num_quads();
            let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());

            if num_quads > 0 {
                let mut indices = Vec::with_capacity(num_quads * 6);
                let mut positions = Vec::with_capacity(num_quads * 4);
                let mut normals = Vec::with_capacity(num_quads * 4);
                let mut colors: Vec<[f32; 4]> = Vec::with_capacity(num_quads * 4);

                for (group_id, face_quads) in buffer.quads.groups.into_iter().enumerate() {
                    let face = &RIGHT_HANDED_Y_UP_CONFIG.faces[group_id];
                    for quad in face_quads {
                        let voxel_index = MeshShape::linearize(quad.minimum) as usize;
                        let cell = &padded_voxels[voxel_index];

                        // Use our local map for colors
                        let voxel_color = match cell.cell_type {
                            2 => [0.28, 0.20, 0.14, 1.0], 
                            1 => *color_map.get(&cell.plant_id).unwrap_or(&[1.0, 0.0, 1.0, 1.0]),
                            3 => [1.0, 0.8, 0.95, 1.0],
                            _ => [1.0, 1.0, 1.0, 0.0], 
                        };

                        indices.extend_from_slice(&face.quad_mesh_indices(positions.len() as u32));
                        positions.extend_from_slice(&face.quad_mesh_positions(&quad, 1.0));
                        normals.extend_from_slice(&face.quad_mesh_normals());
                        for _ in 0..4 { colors.push(voxel_color); }
                    }
                }

                // Center the mesh (Optional, based on your previous code)
                let shift = [GRID_X as f32 / 2.0 + 1.0, GRID_Y as f32 / 2.0 + 1.0, GRID_Z as f32 / 2.0 + 1.0];
                for p in positions.iter_mut() {
                    p[0] -= shift[0];
                    p[1] -= shift[1];
                    p[2] -= shift[2];
                }

                mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
                mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
                mesh.insert_indices(Indices::U32(indices));
            }

            mesh // Return the finished mesh
        });

        // Add the task component to the entity so we can check it later
        commands.entity(entity).insert(MeshTask(task));
    }
}

// SYSTEM 2: Apply the results (Runs on Main Thread)
fn apply_mesh_task(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut query: Query<(Entity, &mut MeshTask, Option<&Mesh3d>)>,
) {
    for (entity, mut task, mesh_handle) in query.iter_mut() {
        // Poll the task to see if it's done
        if let Some(new_mesh) = future::block_on(future::poll_once(&mut task.0)) {
            
            // 1. Update the mesh asset
            if let Some(handle) = mesh_handle {
                // If it already has a mesh, just update the data
                if let Some(m) = meshes.get_mut(handle) {
                    *m = new_mesh;
                }
            } else {
                // First time? Add the component
                commands.entity(entity).insert(Mesh3d(meshes.add(new_mesh)));
            }

            // 2. Remove the task component so 'schedule_mesh_task' can run again
            commands.entity(entity).remove::<MeshTask>();
        }
    }
}

// fn update_plant_mesh(
//     mut commands: Commands,
//     mut meshes: ResMut<Assets<Mesh>>,
//     mut query: Query<(Entity, &mut PlantGrid, Option<&Mesh3d>)>,
//     manager: Res<PlantManager>,
// ) {
//     for (entity, mut grid, mesh_handle) in query.iter_mut() {
//         if !grid.is_dirty { continue; }
        
//         // 1. Prepare a Padded Buffer
//         // block_mesh needs 1 layer of empty voxels around the data to generate edge faces.
//         let mut padded_voxels = vec![Cell::default(); MeshShape::SIZE as usize];

//         // 2. Copy Sim Data into Padded Buffer
//         // We iterate our Sim Grid and place it into the center of the Padded Grid.
//         for x in 0..GRID_X {
//             for y in 31..GRID_Y { // <--- Optimization: Start at 31
//                 for z in 0..GRID_Z {
//                     let idx = PlantGrid::get_index(x, y, z);
                    
//                     // Offset by +1 to center it in the padding
//                     let padded_idx = MeshShape::linearize([x as u32 + 1, y as u32 + 1, z as u32 + 1]);
                    
//                     // Direct copy
//                     padded_voxels[padded_idx as usize] = grid.cells[idx];
//                 }
//             }
//         }
//         // 3. Generate the Mesh (Greedy Quads)
//         let mut buffer = block_mesh::GreedyQuadsBuffer::new(padded_voxels.len());
//         greedy_quads(
//             &padded_voxels,
//             &MeshShape {},
//             [0; 3],
//         [P_X - 1, P_Y - 1, P_Z - 1],
//             &RIGHT_HANDED_Y_UP_CONFIG.faces, // <--- Pass the faces array, not the struct
//             &mut buffer,
//         );

//         // 4. Convert Quads to Bevy Mesh Attributes
//         let num_quads = buffer.quads.num_quads();
//         if num_quads == 0 {
//             continue;
//         }

//         let num_indices = num_quads * 6;
//         let num_vertices = num_quads * 4;
        
//         let mut indices = Vec::with_capacity(num_indices);
//         let mut positions = Vec::with_capacity(num_vertices);
//         let mut normals = Vec::with_capacity(num_vertices);
//         let mut colors: Vec<[f32; 4]> = Vec::with_capacity(num_quads * 4);

//         // Iterate over the groups (one group per face direction)
//         for (group_id, face_quads) in buffer.quads.groups.into_iter().enumerate() {
    
//             // 2. Get the face metadata (normals, indices pattern) for this specific direction
//             let face = &RIGHT_HANDED_Y_UP_CONFIG.faces[group_id];

//             // 3. Iterate over the actual quads in this group
//             for quad in face_quads {
//                 let voxel_index = MeshShape::linearize(quad.minimum) as usize;
//                 let cell = &padded_voxels[voxel_index];

//                 let voxel_color = match cell.cell_type {
//                     2 => [0.28, 0.20, 0.14, 1.0], // Constant Ground Color
//                     1 => {
//                         // Look up the genome color!
//                         if let Some(plant) = manager.get_plant(cell.plant_id) {
//                             plant.genome.color_trait
//                         } else {
//                             [1.0, 0.0, 1.0, 1.0] // Error Magenta (Plant ID not found)
//                         }
//                     },
//                     3 => [1.0, 1.0, 1.0, 1.0], // Constant Plant Color
//                     _ => [1.0, 1.0, 1.0, 0.0], // Invisible/Air
//                 };
                
//                 indices.extend_from_slice(&face.quad_mesh_indices(positions.len() as u32));
//                 positions.extend_from_slice(&face.quad_mesh_positions(&quad, 1.0));
//                 normals.extend_from_slice(&face.quad_mesh_normals());

//                 for _ in 0..4 {
//                     colors.push(voxel_color);
//                 }
//             }
//         }

//         let shift_x = (GRID_X as f32 / 2.0) + 1.0; 
//         let shift_y = (GRID_Y as f32 / 2.0) + 1.0;
//         let shift_z = (GRID_Z as f32 / 2.0) + 1.0;

//         for p in positions.iter_mut() {
//             p[0] -= shift_x;
//             p[1] -= shift_y;
//             p[2] -= shift_z;
//         }

//         let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
//         mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
//         mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
//         mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
//         mesh.insert_indices(Indices::U32(indices));

//         // If mesh handle exists, update it. If not, spawn new.
//         if let Some(handle) = mesh_handle {
//             let _ = meshes.get_mut(handle).map(|m| *m = mesh);
//         } else {
//             commands.entity(entity).insert(Mesh3d(meshes.add(mesh)));
//         }

//         grid.is_dirty = false;
//     }
// }
