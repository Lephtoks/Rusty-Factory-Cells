use std::collections::HashMap;
use std::mem;
use std::ops::Mul;
use bevy::color::Color;
use bevy::ecs::entity_disabling::Disabled;
use bevy::log::{error, info};
use bevy::math::IVec2;
use bevy::prelude::{ChildOf, Commands, Entity, EntityWorldMut, GlobalTransform, Resource, Visibility, World};
use bevy::sprite::Sprite;
use bevy::sprite_render::TilemapChunk;
use crate::game::data::direction::Direction;
use crate::game::world::blocks::WrongBlockMarker;
use crate::game::world::cell::{Cell, TileBlock};
use crate::game::world::grid::TileGrid;

#[derive(Default)]
pub struct Representer {
    map: HashMap<IVec2, TileBlock>,
    min: IVec2,
    max: IVec2,
}
impl Representer {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            min: IVec2::ZERO,
            max: IVec2::ZERO,
        }
    }
    pub fn one(block: TileBlock) -> Self {
        let mut s = Self::new();
        s.insert(IVec2::ZERO, block);
        s
    }
    pub fn insert(&mut self, pos: IVec2, block: TileBlock) {
        self.map.insert(pos, block);
        self.min = self.min.min(pos);
        self.max = self.max.max(pos);
    }
    pub fn remove(&mut self, pos: IVec2) -> Option<TileBlock> {
        let removed = self.map.remove(&pos)?;
        if self.map.is_empty() {
            self.min = IVec2::MAX;
            self.max = IVec2::MIN;
        } else if pos.x == self.min.x || pos.x == self.max.x || pos.y == self.min.y || pos.y == self.max.y {
            let (min, max) = self.map.keys().fold((IVec2::MAX, IVec2::MIN), |(min, max), &pos| {
                (min.min(pos), max.max(pos))
            });
            self.min = min;
            self.max = max;
        }
        Some(removed)
    }
    pub fn get(&self, pos: IVec2) -> Option<&TileBlock> {
        self.map.get(&pos)
    }
    pub fn min(&self) -> IVec2 {
        self.min
    }
    pub fn max(&self) -> IVec2 {
        self.max
    }
    pub fn size(&self, dir: Direction) -> i32 {
        if self.map.is_empty() {
            return 0;
        }
        match dir {
            Direction::UP | Direction::DOWN => self.max.y - self.min.y + 1,
            Direction::RIGHT | Direction::LEFT => self.max.x - self.min.x + 1,
        }
    }

    pub fn duplicate(&self, commands: &mut Commands) -> Self {
        let mut map = HashMap::with_capacity(self.map.len());
        for (&pos, block) in &self.map {
            let clone = match block {
                TileBlock::Entity(entity) => {
                    let cloned = commands.entity(*entity)
                        .clone_and_spawn_with_opt_out(|builder| {
                            builder.deny::<ChildOf>();
                            builder.deny::<WrongBlockMarker>();
                        })
                        .insert(Visibility::Hidden)
                        .queue(|mut entity: EntityWorldMut| {
                            let Some(mut sprite) = entity.get_mut::<Sprite>() else {
                                return;
                            };
                            sprite.color = Color::srgba(1., 1., 1., 1.);
                        })
                        .id();
                    TileBlock::Entity(cloned)
                }
                TileBlock::Static(_) => todo!(),
            };
            map.insert(pos, clone);
        }
        Self {
            map,
            min: self.min,
            max: self.max,
        }
    }

    pub fn despawn(&self, commands: &mut Commands) {
        for block in self.map.values() {
            if let TileBlock::Entity(entity) = block {
                commands.entity(*entity).despawn();
            }
        }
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
            transform.translation.z = 2.;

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
    pub fn first(&self) -> &Representer {
        match self { 
            RepresenterStore::One(rep) => &rep,
            RepresenterStore::Many(v) => &v[0],
        }
    }
    pub fn place(
        &self,
        commands: &mut Commands,
        chunk: &TilemapChunk,
        cell: &Cell,
        cell_entity: Entity,
        pos: IVec2,
        direction: Direction
    ) {
        match self {
            RepresenterStore::One(representer) => {
                representer.place(commands, chunk, cell, cell_entity, pos);
            }
            RepresenterStore::Many(representers) => {
                let mut shift = IVec2::ZERO;
                let dir_vec: IVec2 = direction.into();

                for representer in representers {
                    representer.place(commands, chunk, cell, cell_entity, pos + shift);
                    shift += dir_vec * representer.size(direction);
                }
            }
        }
    }
    pub fn set(&mut self, representer: Representer) {
        *self = RepresenterStore::One(representer);
    }
    pub fn extend(
        &mut self,
        len: usize,
        commands: &mut Commands,
    ) {
        if len == 0 {
            if let RepresenterStore::Many(representers) = self {
                for representer in mem::take(representers) {
                    representer.despawn(commands);
                }
            }
            *self = RepresenterStore::One(Representer::new());
            return;
        }
        if len == 1 {
            if let RepresenterStore::Many(representers) = self {
                let mut iter = mem::take(representers).into_iter();
                let first = iter.next().unwrap_or_else(Representer::new);
                for representer in iter {
                    representer.despawn(commands);
                }
                *self = RepresenterStore::One(first);
            }
            return;
        }

        let vec = {
            match self {
                RepresenterStore::One(representer) => {
                    *self = RepresenterStore::Many(vec![mem::take(representer)]);
                    if let RepresenterStore::Many(vec) = self {
                        vec
                    } else { unreachable!() }
                },
                RepresenterStore::Many(representers) => representers,
            }
        };

        if vec.len() < len {
            if vec.is_empty() {
                vec.resize_with(len, Representer::new);
            } else {
                let first = &vec[0];
                let mut copies = Vec::with_capacity(len - vec.len());
                for _ in vec.len()..len {
                    copies.push(first.duplicate(commands));
                }
                vec.extend(copies);
            }
        } else if vec.len() > len {
            for representer in vec.drain(len..) {
                representer.despawn(commands);
            }
        }
    }
}