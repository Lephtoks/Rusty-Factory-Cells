use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub struct StaticBlock {
    def: &'static BlockDef,
    state: BlockState
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockDef {
    pub block_type: BlockType,
    pub health: f32,
    pub animations: Vec<SpriteAnimationId>,
}

#[derive(Component, Clone)]
pub enum BlockState {
    GHOST,
    WORKING,
}

#[derive(Component)]
pub struct WrongBlockMarker;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SpriteAnimationId(pub String);

impl From<&str> for SpriteAnimationId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for SpriteAnimationId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for SpriteAnimationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlockType {
    Drill,
    Furnace,
    Turret,
    Conveyor,
    CellAnchor,
    Rock
}

#[derive(Component, Clone)]
pub struct AnimateSprite {
    pub id: SpriteAnimationId,
    pub time: f32,
}

impl AnimateSprite {
    pub fn new(id: SpriteAnimationId) -> Self {
        AnimateSprite {
            id,
            time: 0.0,
        }
    }
}