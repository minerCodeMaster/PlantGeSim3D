use std::collections::HashMap;

use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, prelude::*, tasks::{AsyncComputeTaskPool, Task}};
use futures_lite::future;
use crate::{InspectedGenome, SimState, plant_component::{Cell, GRID_X, GRID_Y, GRID_Z, InspectorGrid, PlantGrid, PlantManager}};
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
            ))
        .add_systems(Update, mesh_inspector_grid.run_if(in_state(SimState::InspectMode)));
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
        for plant_opt in manager.plants.iter() {
            if let Some(plant) = plant_opt {
                color_map.insert(plant.id, plant.genome.color_trait);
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

use crate::plant_component::{InsMeshShape, INS_X, INS_Y, INS_Z};

pub fn mesh_inspector_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut query: Query<(Entity, &mut InspectorGrid, Option<&Mesh3d>)>,
    genome_to_test: Option<Res<InspectedGenome>>,
) {
    let Some(genome) = genome_to_test else { return };
    for (entity, mut grid, mesh_handle) in query.iter_mut() {
        if !grid.is_dirty { continue; }
        grid.is_dirty = false;
        
        // 1. Prepare a Padded Buffer for block_mesh (34x34x34)
        let mut padded_voxels = vec![Cell::default(); InsMeshShape::SIZE as usize];

        // 2. Copy Sim Data into Padded Buffer
        for z in 0..INS_Z {
            for y in 0..INS_Y { 
                for x in 0..INS_X {
                    let idx = InspectorGrid::get_index(x, y, z);
                    let padded_idx = InsMeshShape::linearize([x as u32 + 1, y as u32 + 1, z as u32 + 1]);
                    padded_voxels[padded_idx as usize] = grid.cells[idx];
                }
            }
        }

        // 3. Generate the Mesh (Greedy Quads)
        let mut buffer = block_mesh::GreedyQuadsBuffer::new(padded_voxels.len());
        greedy_quads(
            &padded_voxels,
            &InsMeshShape {},
            [0; 3],
            [INS_X as u32 + 1, INS_Y as u32 + 1, INS_Z as u32 + 1],
            &RIGHT_HANDED_Y_UP_CONFIG.faces,
            &mut buffer,
        );

        let num_quads = buffer.quads.num_quads();
        if num_quads == 0 { continue; }

        let mut indices = Vec::with_capacity(num_quads * 6);
        let mut positions = Vec::with_capacity(num_quads * 4);
        let mut normals = Vec::with_capacity(num_quads * 4);
        let mut colors: Vec<[f32; 4]> = Vec::with_capacity(num_quads * 4);

        // 4. Convert Quads to Bevy Mesh Attributes
        for (group_id, face_quads) in buffer.quads.groups.into_iter().enumerate() {
            let face = &RIGHT_HANDED_Y_UP_CONFIG.faces[group_id];

            for quad in face_quads {
                let voxel_index = InsMeshShape::linearize(quad.minimum) as usize;
                let cell = &padded_voxels[voxel_index];

                // Determine color
                let voxel_color = match cell.cell_type {
                    2 => [0.28, 0.20, 0.14, 1.0], // Ground
                    1 => genome.0.color_trait, // Use the extracted genome color!
                    3 => [1.0, 0.8, 0.95, 1.0], // Bud/Sprout
                    _ => [1.0, 1.0, 1.0, 0.0], // Air
                };
                
                indices.extend_from_slice(&face.quad_mesh_indices(positions.len() as u32));
                positions.extend_from_slice(&face.quad_mesh_positions(&quad, 1.0));
                normals.extend_from_slice(&face.quad_mesh_normals());

                for _ in 0..4 {
                    colors.push(voxel_color);
                }
            }
        }

        // 5. Center the Mesh around its origin
        let shift_x = (INS_X as f32 / 2.0) + 1.0; 
        let shift_y = 1.0; // Don't shift Y so the bottom sits flush on the transform
        let shift_z = (INS_Z as f32 / 2.0) + 1.0;

        for p in positions.iter_mut() {
            p[0] -= shift_x;
            p[1] -= shift_y;
            p[2] -= shift_z;
        }

        // 6. Build the actual Bevy Mesh
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_indices(Indices::U32(indices));

        // 7. Apply to Entity
        if let Some(handle) = mesh_handle {
            if let Some(m) = meshes.get_mut(handle) {
                *m = mesh;
            }
        } else {
            commands.entity(entity).insert(Mesh3d(meshes.add(mesh)));
        }
    }
}