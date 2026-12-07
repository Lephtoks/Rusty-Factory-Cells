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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlockType {
    Drill,
    Furnace,
    Turret,
    Conveyor,
    CellAnchor,
    Rock
}