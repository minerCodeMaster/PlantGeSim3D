use bevy::prelude::*;
use block_mesh::{MergeVoxel, Voxel, VoxelVisibility};
use ndshape::ConstShape3u32;

// Constants for grid size
pub const GRID_X: usize = 64;
pub const GRID_Y: usize = 64;
pub const GRID_Z: usize = 64;
const GRID_X_32: u32 = GRID_X as u32;
const GRID_Y_32: u32 = GRID_Y as u32;
const GRID_Z_32: u32 = GRID_Z as u32;
const TOTAL_CELLS: usize = GRID_X * GRID_Y * GRID_Z;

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
    pub cell_type: u8, // * 0: Air, 1: Plant, 2: Ground, 3: Plant root
    pub water: f32,
    pub energy: f32,
    pub plant_id: u32,
}

// The immutable rules/genes for the plant
#[derive(Clone, Debug)]
pub struct Genome {
    pub growth_rate: f32,
    pub max_height: u32,
    pub color_trait: [f32; 4],
}

// The active state of a specific plant instance
#[derive(Clone, Debug)]
pub struct PlantData {
    pub id: u32,
    pub genome: Genome,
    pub total_energy: f32,
    pub age: f32,
    pub root_pos: (usize, usize, usize), // Where the plant started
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

#[derive(Resource, Default)]
pub struct PlantManager {
    // Option allows us to mark a slot as empty without shifting indices
    pub plants: Vec<Option<PlantData>>, 
    // A list of indices that were deleted and can be reused
    pub free_ids: Vec<u32>, 
}

impl PlantManager {
    pub fn register_plant(&mut self, genome: Genome, root: (usize, usize, usize)) -> u32 {
        let new_plant = PlantData {
            // ID will be assigned below
            id: 0, 
            genome,
            total_energy: 10.0,
            age: 0.0,
            root_pos: root,
        };

        if let Some(recycled_id) = self.free_ids.pop() {
            // Reuse an old slot
            let id = recycled_id;
            // Update the struct's internal ID to match the slot
            self.plants[id as usize] = Some(PlantData { id, ..new_plant }); 
            id
        } else {
            // Create a new slot
            let id = self.plants.len() as u32;
            self.plants.push(Some(PlantData { id, ..new_plant }));
            id
        }
    }

    pub fn kill_plant(&mut self, id: u32) {
        if (id as usize) < self.plants.len() {
            // Mark as empty
            self.plants[id as usize] = None;
            // Add to free list for recycling
            self.free_ids.push(id);
        }
    }

    // Direct O(1) Access
    #[inline(always)]
    pub fn get_plant(&self, id: u32) -> Option<&PlantData> {
        self.plants.get(id as usize)?.as_ref()
    }

    #[inline(always)]
    pub fn get_plant_mut(&mut self, id: u32) -> Option<&mut PlantData> {
        self.plants.get_mut(id as usize)?.as_mut()
    }
}