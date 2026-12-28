use std::collections::HashMap;
use bevy::ecs::entity_disabling::Disabled;
use bevy::log::{error, info};
use bevy::math::IVec2;
use bevy::prelude::{ChildOf, Commands, Entity, EntityWorldMut, GlobalTransform, Resource, Visibility, World};
use bevy::sprite_render::TilemapChunk;
use crate::game::world::blocks::WrongBlockMarker;
use crate::game::world::cell::{Cell, TileBlock};
use crate::game::world::grid::TileGrid;

#[derive(Default)]
pub struct Representer {
    map: HashMap<IVec2, TileBlock>
}
impl Representer {
    pub fn new() -> Self {
        Self {
            map: HashMap::new()
        }
    }
    pub fn one(block: TileBlock) -> Self {
        let mut s = Self::new();
        s.insert(IVec2::ZERO, block);
        s
    }
    pub fn insert(&mut self, pos: IVec2, block: TileBlock) {
        self.map.insert(pos, block);
    }
    pub fn remove(&mut self, pos: IVec2) -> Option<TileBlock> {
        self.map.remove(&pos)
    }
    pub fn get(&self, pos: IVec2) -> Option<&TileBlock> {
        self.map.get(&pos)
    }

    pub fn place(
        &self,
        commands: &mut Commands,
        chunk: &TilemapChunk,
        cell: &Cell,
        cell_entity: Entity,
        pos: IVec2,
    ) {
        info!("pos: {:?}", pos);
        for (offset, block) in &self.map {
            let target = pos + *offset;
            let mut transform = chunk.calculate_tile_transform(target.as_uvec2());
            transform.translation.z = 1.;

            match block {
                TileBlock::Entity(entity) => {
                    commands.entity(*entity).insert((transform, Visibility::Inherited));
                    commands.entity(cell_entity).add_child(*entity);
                    if cell.is_tile_occupied(target) {
                        commands.entity(*entity).insert(WrongBlockMarker);
                    } else {
                        commands.entity(*entity).remove::<WrongBlockMarker>();
                    }
                }
                TileBlock::Static(_) => todo!(),
            }
        }
    }
}
#[derive(Resource)]
pub enum RepresenterStore {
    One(Representer),
    Many(Vec<Representer>),
}
impl Default for RepresenterStore {
    fn default() -> Self {
        Self::One(Representer::new())
    }
}
impl RepresenterStore {
    pub fn place(
        &self,
        commands: &mut Commands,
        chunk: &TilemapChunk,
        cell: &Cell,
        cell_entity: Entity,
        pos: IVec2,
    ) {
        match self {
            RepresenterStore::One(representer) => {
                representer.place(commands, chunk, cell, cell_entity, pos);
            }
            RepresenterStore::Many(representers) => {
            }
        }
    }
    pub fn set(&mut self, representer: Representer) {
        *self = RepresenterStore::One(representer);
    }
}