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

// 2. Define how to merge voxels (Greedy Meshing)
// If two neighbor cells are identical, we merge them into one big quad.
impl MergeVoxel for Cell {
    // We use a tuple (Type, ColorBytes) to ensure uniqueness.
    // We cast floats to u8 to avoid floating point comparison issues (NaN).
    type MergeValue = (u8, [u8; 4]);

    fn merge_value(&self) -> Self::MergeValue {
        let [r, g, b, a] = self.color;
        (
            self.cell_type,
            [
                (r * 255.0) as u8,
                (g * 255.0) as u8,
                (b * 255.0) as u8,
                (a * 255.0) as u8,
            ],
        )
    }
}

#[derive(Clone, Copy, Default, Debug)]
#[repr(C)] // Ensures standard memory layout

pub struct Cell {
    pub cell_type: u8, // * 0: Air, 1: Plant, 2: Plant cell, 3: Plant root
    pub water: f32,
    pub energy: f32,
    pub color: [f32; 4],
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
