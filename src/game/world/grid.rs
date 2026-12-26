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
    pub fn iter(self) -> TileAreaIter {
        TileAreaIter {
            min: self.min,
            max: self.max,
            current: self.min,
            finished: self.min.x > self.max.x || self.min.y > self.max.y,
        }
    }
}

impl IntoIterator for TileArea {
    type Item = IVec2;
    type IntoIter = TileAreaIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Clone, Debug)]
pub struct TileAreaIter {
    min: IVec2,
    max: IVec2,
    current: IVec2,
    finished: bool,
}

impl Iterator for TileAreaIter {
    type Item = IVec2;

    fn next(&mut self) -> Option<IVec2> {
        if self.finished {
            return None;
        }

        let pos = self.current;
        if self.current.x < self.max.x {
            self.current.x += 1;
        } else if self.current.y < self.max.y {
            self.current.x = self.min.x;
            self.current.y += 1;
        } else {
            self.finished = true;
        }

        Some(pos)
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

    pub fn is_tile_exist(tilemap: &TilemapChunk, pos: IVec2) -> bool {
        let bounds = tilemap.chunk_size.as_ivec2();
        pos.x >= 0 && pos.y >= 0 && pos.x < bounds.x && pos.y < bounds.y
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