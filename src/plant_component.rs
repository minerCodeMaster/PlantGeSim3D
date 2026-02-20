use std::ops::Index;

use bevy::prelude::*;
use bevy_prng::ChaCha8Rng;
use bevy_rand::traits::ForkableRng;
use block_mesh::{MergeVoxel, Voxel, VoxelVisibility};
use ndshape::ConstShape3u32;
use rand::Rng;
use rand_core::RngCore;

// Constants for grid size
pub const GRID_X: usize = 128;
pub const GRID_Y: usize = 38;
pub const GRID_Z: usize = 128;
const GRID_X_32: u32 = GRID_X as u32;
const GRID_Y_32: u32 = GRID_Y as u32;
const GRID_Z_32: u32 = GRID_Z as u32;
const TOTAL_CELLS: usize = GRID_X * GRID_Y * GRID_Z;

// constants for inspect grid
pub const INS_X: usize = 32;
pub const INS_Y: usize = 32;
pub const INS_Z: usize = 32;
const INS_X_32: u32 = INS_X as u32;
const INS_Y_32: u32 = INS_Y as u32;
const INS_Z_32: u32 = INS_Z as u32;
const INS_TOTAL_CELLS: usize = INS_X * INS_Y * INS_Z;

// shape logic for inspect grid
pub type InsSimShape = ConstShape3u32<INS_X_32, INS_Y_32, INS_Z_32>;
pub type InsMeshShape = ConstShape3u32<{INS_X_32 + 2}, {INS_Y_32 + 2}, {INS_Z_32 + 2}>;

// inspect grid logic
#[derive(Component)]
pub struct InspectorGrid {
    pub cells: Vec<Cell>,
    pub is_dirty: bool,
}

impl Default for InspectorGrid {
    fn default() -> Self {
        Self {
            cells: vec![Cell::default(); INS_TOTAL_CELLS],
            is_dirty: true,
        }
    }
}

impl InspectorGrid {
    #[inline(always)]
    pub fn get_index(x: usize, y: usize, z: usize) -> usize {
        x + (y * INS_X) + (z * INS_X * INS_Y)
    }

    #[inline(always)]
    pub fn get_xyz(index: usize) -> (usize, usize, usize) {
        let x = index % INS_X;
        let y = (index / INS_X) % INS_Y;
        let z = index / (INS_X * INS_Y);
        (x, y, z)
    }
}

// inspector plant manager

#[derive(Resource, Default)]
pub struct InspectorManager {
    pub active_plant: Option<PlantData>,
}

impl InspectorManager {
    pub fn spawn_test_plant(&mut self, genome: Genome, rng: &mut ChaCha8Rng) {
        self.active_plant = Some(PlantData {
            id: 1, // Always 1
            genome,
            total_energy: 10.0,
            age: 0.0,
            root_pos: (INS_X / 2, 0, INS_Z / 2), // Center of the 32x32x32 grid
            alive: true,
            rng: rng.fork_rng(),
        });
    }
}

pub type SimShape = ConstShape3u32<GRID_X_32, GRID_Y_32, GRID_Z_32>;

// The shape logic for Meshing (Inner Grid + 2 for padding)
// Padding is required by block_mesh to "see" the edges of the chunk.
pub const P_X: u32 = GRID_X_32 + 2;
pub const P_Y: u32 = GRID_Y_32 + 2;
pub const P_Z: u32 = GRID_Z_32 + 2;
pub type MeshShape = ConstShape3u32<P_X, P_Y, P_Z>;

// 1. Define what makes a voxel "Empty" vs "Solid"
impl Voxel for Cell {
    fn get_visibility(&self) -> VoxelVisibility {
        if self.cell_type == 0 {
            VoxelVisibility::Empty
        } else {
            VoxelVisibility::Opaque
        }
    }
}

impl MergeVoxel for Cell {
    // Merge Strategy: (Cell Type, Plant ID)
    type MergeValue = (u8, u32);

    fn merge_value(&self) -> Self::MergeValue {
        (self.cell_type, self.plant_id)
    }
}

#[derive(Clone, Copy, Default, Debug)]
#[repr(C)] // Ensures standard memory layout

pub struct Cell {
    pub cell_type: u8, // * 0: Air, 1: Plant, 2: Ground, 3: Offspring, 4: Seed
    pub water: f32,
    pub energy: f32,
    pub plant_id: u32,
    pub cell_id: u32,
    pub age: u32,
}

// The immutable rules/genes for the plant
#[derive(Resource, Clone)]
pub struct Genome {
    pub max_height: u32,
    pub color_trait: [f32; 4],
    pub instructions: InstructionsVec,
}

impl Genome {
    pub fn mutate(&mut self, rng: &mut ChaCha8Rng) {
        // Color mutation
        let r1 = (rng.next_u32() as f32 / u32::MAX as f32) * 0.1 - 0.05;
        let r2 = (rng.next_u32() as f32 / u32::MAX as f32) * 0.1 - 0.05;
        let r3 = (rng.next_u32() as f32 / u32::MAX as f32) * 0.1 - 0.05;

        self.color_trait[0] = (self.color_trait[0] + r1).clamp(0.0, 1.0);
        self.color_trait[1] = (self.color_trait[1] + r2).clamp(0.0, 1.0);
        self.color_trait[2] = (self.color_trait[2] + r3).clamp(0.0, 1.0);

        // Instruction mutation
        for i in 0..self.instructions.0.len() {
            if rng.random_range(1..50) > 47 {
                match rng.random_range(1..5) {
                    1 => self.instructions.0[i].left = if rng.random() { rng.random_range(1..20) } else { 0 },
                    2 => self.instructions.0[i].right = if rng.random() { rng.random_range(1..20) } else { 0 },
                    3 => self.instructions.0[i].forward = if rng.random() { rng.random_range(1..20) } else { 0 },
                    4 => self.instructions.0[i].back = if rng.random() { rng.random_range(1..20) } else { 0 },
                    _ => self.instructions.0[i].up = if rng.random() { rng.random_range(1..20) } else { 0 },
                }
            }
        }

        // Max height mutation (Fixed logic)
        if (rng.next_u32() % 10) < 2 {            
            let change: i32 = (rng.next_u32() % 5) as i32 - 2;
            let new_height = (self.max_height as i32 + change).max(15); // Minimum 15 to keep create_genome happy
            self.max_height = new_height as u32;
        }
    }
}

#[derive(Resource, Clone)]
pub struct Instructions {
    pub left: u32,
    pub right: u32,
    pub forward: u32,
    pub back: u32,
    pub up: u32,
}

#[derive(Clone)]
pub struct InstructionsVec(pub Vec<Instructions>);

impl Index<u32> for InstructionsVec {
    type Output = Instructions;

    fn index(&self, index: u32) -> &Instructions {
        &self.0[index as usize]
    }
}

// The active state of a specific plant instance
#[derive(Resource)]
pub struct PlantData {
    pub id: u32,
    pub genome: Genome,
    pub total_energy: f32,
    pub age: f32,
    pub root_pos: (usize, usize, usize), // Where the plant started
    pub alive: bool,
    pub rng: ChaCha8Rng,
}

#[derive(Component)]
pub struct PlantGrid {
    pub cells: Vec<Cell>,
    pub is_dirty: bool, // Dirty flag for rendering updates
}

impl Default for PlantGrid {
    fn default() -> Self {
        Self {
            cells: vec![Cell::default(); TOTAL_CELLS],
            is_dirty: true,
        }
    }
}

impl PlantGrid {
    // Inline for performance
    #[inline(always)]
    pub fn get_index(x: usize, y: usize, z: usize) -> usize {
        x + (y * GRID_X) + (z * GRID_X * GRID_Y)
    }

    #[inline(always)]
    pub fn get_xyz(index: usize) -> (usize, usize, usize) {
        let x = index % GRID_X;
        let y = (index / GRID_X) % GRID_Y;
        let z = index / (GRID_X * GRID_Y);
        (x, y, z)
    }
    
    // Bounds checking helper for neighbor lookups
    pub fn get_cell(&self, x: usize, y: usize, z: usize) -> Option<&Cell> {
        if x >= GRID_X || y >= GRID_Y || z >= GRID_Z {
            return None;
        }
        Some(&self.cells[Self::get_index(x, y, z)])
    }
}

#[derive(Resource)]
pub struct PlantManager {
    pub plants: Vec<Option<PlantData>>, 
    pub free_ids: Vec<u32>, 
}

impl Default for PlantManager {
    fn default() -> Self {
        Self {
            // BURN INDEX 0: We push one 'None' so that index 0 is occupied but empty.
            // This means the first real plant will naturally get index 1.
            plants: vec![None], 
            free_ids: Vec::new(),
        }
    }
}

impl PlantManager {
    pub fn register_plant(&mut self, genome: Genome, root: (usize, usize, usize), source_rng: &mut ChaCha8Rng) -> u32 {

        let plant_rng = source_rng.fork_rng();

        let new_plant_data = |id| PlantData {
            id,
            genome,
            total_energy: 10.0,
            age: 0.0,
            root_pos: root,
            alive: true,
            rng: plant_rng,
        };

        if let Some(recycled_id) = self.free_ids.pop() {
            // REUSE: No math needed. ID matches index.
            let id = recycled_id;
            self.plants[id as usize] = Some(new_plant_data(id));
            id
        } else {
            // NEW: No math needed. The next index is just .len()
            let id = self.plants.len() as u32;
            self.plants.push(Some(new_plant_data(id)));
            id
        }
    }

    pub fn kill_plant(&mut self, id: u32) {
        // Bounds check (Safe against 0 or huge numbers)
        if (id as usize) < self.plants.len() && id != 0 {
            // Set to None to mark as dead
            self.plants[id as usize] = None;
            // Recycle the ID
            self.free_ids.push(id);
        }
    }

    // Direct Access (No -1 Math!)
    #[inline(always)]
    pub fn get_plant(&self, id: u32) -> Option<&PlantData> {
        // If id is 0, this gets index 0 (which is None). SAFE.
        self.plants.get(id as usize)?.as_ref()
    }

    #[inline(always)]
    pub fn get_plant_mut(&mut self, id: u32) -> Option<&mut PlantData> {
        self.plants.get_mut(id as usize)?.as_mut()
    }
}