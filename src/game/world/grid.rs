//! Grid coordinate helpers for tilemap cells.

use bevy::prelude::*;
use bevy::sprite_render::TilemapChunk;

/// Rectangular area of tiles with inclusive bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileArea {
    pub min: IVec2,
    pub max: IVec2,
}

impl TileArea {
    pub fn between(a: IVec2, b: IVec2) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }
}

/// Converts between world, cell-local, and tile coordinates for a single cell.
pub struct TileGrid<'a> {
    tilemap: &'a TilemapChunk,
    transform: &'a GlobalTransform,
}

impl<'a> TileGrid<'a> {
    pub fn new(tilemap: &'a TilemapChunk, transform: &'a GlobalTransform) -> Self {
        Self { tilemap, transform }
    }

    /// Converts a world-space point into a tile coordinate, clamped to the cell bounds.
    pub fn world_to_tile(&self, world_pos: Vec2) -> IVec2 {
        let local_pos = self.transform.affine().inverse().transform_point3(world_pos.extend(0.));
        
        let tile_pos = IVec2::new(
            (local_pos.x / self.tilemap.tile_display_size.x as f32 + self.tilemap.chunk_size.x as f32 / 2.).floor() as i32,
            (local_pos.y / self.tilemap.tile_display_size.y as f32 + self.tilemap.chunk_size.y as f32 / 2.).floor() as i32,
        );

        tile_pos.clamp(IVec2::ZERO, self.tilemap.chunk_size.as_ivec2() - IVec2::ONE)
    }

    /// Returns the cell-local rectangle occupied by the given tile area.
    pub fn tile_rect(&self, area: TileArea) -> Rect {
        let tile_size = self.tilemap.tile_display_size.as_vec2();
        let min_local = (area.min.as_vec2() - self.tilemap.chunk_size.as_vec2() / 2.0) * tile_size;
        let size = (area.max - area.min + IVec2::ONE).as_vec2() * tile_size;
        
        Rect {min: min_local, max: min_local + size }
    }
}
