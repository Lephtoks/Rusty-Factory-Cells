use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub struct StaticBlock {
    def: &'static BlockDef
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockDef {
    pub block_type: BlockType,
    pub health: f32,
    pub animations: Vec<BlockAnimationId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockAnimationId(pub String);

impl From<&str> for BlockAnimationId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for BlockAnimationId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for BlockAnimationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockAnimation {
    pub id: BlockAnimationId,
    pub fps: f32,
    pub sprites: Vec<usize>,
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