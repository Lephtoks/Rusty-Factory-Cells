use serde::{Deserialize, Serialize};

use crate::game::world::blocks::SpriteAnimationId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AtlasAnimationDef {
    pub id: SpriteAnimationId,
    pub texture: String,
    pub fps: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AtlasManifest(pub Vec<AtlasAnimationDef>);
