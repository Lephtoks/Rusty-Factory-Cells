use std::collections::HashMap;
use bevy::image::{ImageArrayLayout, ImageLoaderSettings};
use bevy::prelude::*;
use bevy::sprite_render::{TileData, TilemapChunk, TilemapChunkTileData};
use crate::game::world::blocks::StaticBlock;

#[derive(Component)]
pub struct Cell {
    blocks: HashMap<IVec2, TileBlock>,
}
impl Cell {
    pub fn new() -> Self {
        Cell {
            blocks: HashMap::new(),
        }
    }

    pub fn add_block(&mut self, pos: IVec2, block: TileBlock) {
        self.blocks.insert(pos, block);
    }
    pub fn remove_block(&mut self, pos: IVec2) {
        self.blocks.remove(&pos);
    }
}
pub enum TileBlock {
    Entity(Entity),
    Static(StaticBlock)
}

const TILE_SIZE: u32 = 32;
impl Cell {
    pub fn generate_tilemap(asset_server: Res<AssetServer>, size: u32) -> (TilemapChunk, TilemapChunkTileData) {
        let tileset = asset_server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.array_layout = Some(ImageArrayLayout::RowCount { rows: 2 });
            })
            .load("textures/white_tile.png");

        (
            TilemapChunk {
                chunk_size: UVec2::splat(size),
                tile_display_size: UVec2::splat(TILE_SIZE),
                tileset,
                ..default()
            },
            Self::generate_tilemap_data(size)
        )
    }

    fn generate_tilemap_data(size: u32) -> TilemapChunkTileData {
        TilemapChunkTileData(
            (0..size).flat_map(|y| (0..size).map(move |x| (x, y)))
            .map(|(x, y)| {
                let mut tile = TileData::from_tileset_index(0);

                tile.color = if (x + y) % 2 == 0 {
                    Color::srgb(0.3, 0.7, 0.3)
                } else {
                    Color::srgb(0.15, 0.4, 0.15)
                };

                Some(tile)
            })
            .collect())
    }
}