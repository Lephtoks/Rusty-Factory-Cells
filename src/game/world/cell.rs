use std::collections::HashMap;
use bevy::ecs::entity_disabling::Disabled;
use bevy::ecs::error::info;
use bevy::ecs::relationship;
use bevy::ecs::relationship::RelationshipAccessorInitializer::Relationship;
use bevy::image::{ImageArrayLayout, ImageLoaderSettings};
use bevy::prelude::*;
use bevy::reflect::array::Array;
use bevy::sprite_render::{TileData, TilemapChunk, TilemapChunkTileData};
use crate::game::data::atlas::{AnimatedSpriteAtlas, BlockAtlas};
use crate::game::data::blocks::BlockCatalog;
use crate::game::data::direction::Direction;
use crate::game::world::blocks::{AnimateSprite, BlockState, BlockType, StaticBlock, WrongBlockMarker};
use crate::game::world::camera::MainCamera;
use crate::game::world::grid::{TileArea, TileGrid};
use crate::game::world::outline::RectOutline;
use crate::game::world::representer::RepresenterStore;
use crate::game::world::selection::{CellSelection, RED_SELECTION};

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
    pub fn is_tile_occupied(&self, pos: IVec2) -> bool {
        self.blocks.contains_key(&pos)
    }
    pub fn remove_block(&mut self, commands: &mut Commands, pos: IVec2) {
        if let Some(block) = self.blocks.remove(&pos) {
            match block {
                TileBlock::Entity(entity) => {
                    commands.entity(entity).despawn();
                }
                TileBlock::Static(_) => {}
            }
        }
    }
    pub fn spawn_block_entity(&mut self, mut commands: EntityCommands, pos: IVec2, typ: BlockType) {
        if self.is_tile_occupied(pos) { return }
        let entity = commands.id();
        commands.commands().run_system_cached_with(spawn_block_entity_system, (pos, typ, entity));
    }
}
fn spawn_block_entity_system(
    In((pos, block_type, cell_entity)): In<(IVec2, BlockType, Entity)>,
    mut commands: Commands,
    animations: Res<BlockAtlas>,
    defs: Res<BlockCatalog>,
    atlases: Res<Assets<AnimatedSpriteAtlas>>,
    mut chunks: Query<(&TilemapChunk, &mut Cell)>,
) {
    let Some(def) = defs.get(block_type) else {
        error!("Trying to spawn undefined block");
        return;
    };

    let Some(animations) = atlases.get(&animations.0) else {
        error!("Unable to get animations for animated sprite atlas");
        return;
    };
    
    let Some(anim_id) = def.animations.get(0) else {
        warn!("Tried to spawn block without animation!");
        return;
    };
    let Some(sprite) = animations.sprite(anim_id) else {
        warn!("Tried to spawn block with unknown animation!");
        return;
    };

    let Ok((chunk, mut cell)) = chunks.get_mut(cell_entity) else {
        warn!("Tried to spawn block on an entity without a tilemap chunk!");
        return;
    };
    let tile = UVec2::new(pos.x as u32, pos.y as u32);
    let mut transform = chunk.calculate_tile_transform(tile);
    transform.translation.z = 1.;

    let child = commands.spawn((
        sprite,
        AnimateSprite::new(anim_id.clone()),
        BlockState::WORKING,
        transform,
    )).id();
    commands.entity(cell_entity).add_child(child);
    cell.add_block(pos, TileBlock::Entity(child));
}
pub fn create_block_entity(
    commands: &mut Commands,
    block_type: BlockType,
) -> Entity {
    let mut entity = commands.spawn(
        Visibility::Hidden
    );
    entity.queue(move |mut e_world: EntityWorldMut| {
        let Some(def) = e_world.resource::<BlockCatalog>().get(block_type) else {
            error!("Trying to spawn undefined block");
            return;
        };

        let Some(animations) = e_world.resource::<Assets<AnimatedSpriteAtlas>>().get(&e_world.resource::<BlockAtlas>().0) else {
            error!("Unable to get animations for animated sprite atlas");
            return;
        };

        let Some(anim_id) = def.animations.get(0) else {
            warn!("Tried to spawn block without animation!");
            return;
        };
        let Some(sprite) = animations.sprite(anim_id) else {
            warn!("Tried to spawn block with unknown animation!");
            return;
        };
        e_world.insert((
            sprite,
            AnimateSprite::new(anim_id.clone()),
            BlockState::GHOST
        ));
    });
    entity.id()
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
        let data = (0..size)
            .flat_map(|y| (0..size).map(move |x| (x, y)))
            .map(|(x, y)| {
                let mut tile = TileData::from_tileset_index(0);

                tile.color = if (x + y) % 2 == 0 {
                    Color::srgb(0.3, 0.7, 0.3)
                } else {
                    Color::srgb(0.15, 0.4, 0.15)
                };

                Some(tile)
            })
            .collect();

        // Generate rows top-down (Y-down) and let Bevy flip them to its Y-up storage.
        TilemapChunkTileData::from_y_down_tiles(UVec2::splat(size), data)
    }

    pub fn on_click_start(
        event: On<PointerPress>,
        mut cells: Query<(&TilemapChunk, &mut Cell, &GlobalTransform)>,
        camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
        mut commands: Commands,
    ) {
        if event.button != PointerButton::Primary {
            return;
        }

        let (tilemap, mut cell, g_trans) = cells.get_mut(event.entity).unwrap();

        let Ok(world_pos) = camera.0.viewport_to_world_2d(camera.1, event.pointer.position) else {
            error!("Couldn't get camera projection");
            return;
        };

        let grid = TileGrid::new(tilemap, g_trans);
        let tile_pos = grid.world_to_tile(world_pos);

        cell.spawn_block_entity(commands.entity(event.entity), tile_pos, BlockType::Drill)
    }

    pub fn on_drag_start(
        event: On<PointerDragStart>,
        camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
        mut selection: ResMut<CellSelection>,
        mut drag_start_pos: ResMut<DragStartPos>,
        mut commands: Commands,
    ) {
        let Ok(world_pos) = camera.0.viewport_to_world_2d(camera.1, event.pointer.position) else {
            error!("Couldn't get camera projection");
            return;
        };
        *drag_start_pos.get_mut(event.button) = Some(world_pos);
        selection.delete_zone(&mut commands);

        // if event.button != PointerButton::Secondary {
        //     return;
        // }
    }

    pub fn on_drag(
        event: On<PointerDrag>,
        cells: Query<(&TilemapChunk, &GlobalTransform, &Cell)>,
        camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
        mut selection: ResMut<CellSelection>,
        mut commands: Commands,
        mut drag_start_pos: Res<DragStartPos>,
        mut zones: Query<(&mut Sprite, &mut Transform, &mut RectOutline)>,
        mut store: ResMut<RepresenterStore>,
    ) {
        if event.button == PointerButton::Middle { return; }
        let Some(start_world) = drag_start_pos.get(event.button) else {
            return;
        };
        let Ok((tilemap, cell_transform, cell)) = cells.get(event.entity) else {
            return;
        };
        let Ok(pointer_world) = camera.0.viewport_to_world_2d(camera.1, event.pointer.position) else {
            error!("Couldn't get camera projection");
            return;
        };
        match event.button {
            PointerButton::Primary => {
                let grid = TileGrid::new(tilemap, cell_transform);
                let start_tile = grid.world_to_tile(*start_world);
                let current_tile = grid.world_to_tile(pointer_world);
                let direction = Direction::from_vec(current_tile - start_tile);
                let anchor = match direction {
                    Direction::RIGHT | Direction::UP => store.first().min(),
                    Direction::LEFT | Direction::DOWN => store.first().max(),
                } + start_tile;
                let delta = current_tile - anchor;
                let dir_vec: IVec2 = direction.into();
                let projection_len = delta.dot(dir_vec).max(0);
                let rep_size = store.first().size(direction);
                let needed = if rep_size > 0 {
                    (((projection_len) / rep_size) + 1).max(1) as usize
                } else {
                    1
                };
                store.extend(needed, &mut commands);
                store.place(&mut commands, tilemap, cell, event.entity, start_tile, direction);
            }
            PointerButton::Secondary => {
                let grid = TileGrid::new(tilemap, cell_transform);
                let start_tile = grid.world_to_tile(*start_world);
                let current_tile = grid.world_to_tile(pointer_world);

                let local_rect = grid.tile_rect(TileArea::between(start_tile, current_tile));
                selection.show_zone(&mut commands, event.entity, &mut zones, local_rect, RED_SELECTION);
            }
            _ => { unreachable!() }
        }
    }

    pub fn on_drag_end(
        event: On<PointerDragEnd>,
        mut selection: ResMut<CellSelection>,
        mut commands: Commands,
        mut cells: Query<(&TilemapChunk, &GlobalTransform, &mut Cell)>,
        mut drag_start_pos: ResMut<DragStartPos>,
        camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    ) {
        if event.button != PointerButton::Secondary {
            *drag_start_pos.get_mut(event.button) = None;
            return;
        }

        if let Ok(pointer_world) = camera.0.viewport_to_world_2d(camera.1, event.pointer.position) {
            if let Some(start_world) = drag_start_pos.get(event.button) && let Ok((tilemap, transform, mut cell)) = cells.get_mut(event.entity) {
                let grid = TileGrid::new(tilemap, transform);
                let start_tile = grid.world_to_tile(*start_world);
                let current_tile = grid.world_to_tile(pointer_world);
                for pos in TileArea::between(start_tile, current_tile).iter() {
                    cell.remove_block(&mut commands, pos);
                }
            }
        } else {
            error!("Couldn't get camera projection");
        };

        selection.delete_zone(&mut commands);
        *drag_start_pos.get_mut(event.button) = None;

    }
    pub fn on_hover(
        event: On<PointerMove>,
        store: Res<RepresenterStore>,
        chunks: Query<(&TilemapChunk, &GlobalTransform, &Cell)>,
        mut drag_start_pos: Res<DragStartPos>,
        camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
        mut commands: Commands,
    ) {
        let cell_entity = event.entity;

        let Ok((chunk, global_transform, cell)) = chunks.get(cell_entity) else {
            error!("Cell entity has no TilemapChunk");
            return;
        };
        let Ok(pointer_world) = camera.0.viewport_to_world_2d(camera.1, event.pointer.position) else {
            error!("Couldn't get camera projection");
            return;
        };

        // TODO: delta -> direction
        if drag_start_pos.get(PointerButton::Primary).is_some() { return; }
        let grid = TileGrid::new(chunk, global_transform);
        store.place(&mut commands, chunk, cell, cell_entity, grid.world_to_tile(pointer_world), Direction::RIGHT);
    }
}

#[derive(Resource, Default)]
pub struct DragStartPos {
    drag_start_world: [Option<Vec2>; 3],
}
impl DragStartPos {
    pub fn get_mut(&mut self, button: PointerButton) -> &mut Option<Vec2> {
        &mut self.drag_start_world[button as usize]
    }
    pub fn get(&self, button: PointerButton) -> &Option<Vec2> {
        &self.drag_start_world[button as usize]
    }
}