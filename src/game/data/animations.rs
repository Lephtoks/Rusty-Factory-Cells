use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::game::world::blocks::BlockAnimationId;

pub const ANIMATIONS_PATH: &str = "data/animations.ron";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockAnimationDef {
    pub id: BlockAnimationId,
    pub texture: String,
    pub fps: f32,
}

#[derive(Asset, TypePath, Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockAnimationDefs(pub Vec<BlockAnimationDef>);

#[derive(Debug, thiserror::Error)]
pub enum BlockAnimationDefsLoaderError {
    #[error("failed to read block animations: {0}")]
    Read(#[from] std::io::Error),
    #[error("failed to deserialize block animations: {0}")]
    Ron(#[from] ron::error::SpannedError),
}

#[derive(Default, TypePath)]
pub struct BlockAnimationDefsLoader;

impl AssetLoader for BlockAnimationDefsLoader {
    type Asset = BlockAnimationDefs;
    type Settings = ();
    type Error = BlockAnimationDefsLoaderError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &Self::Settings,
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;

        Ok(ron::de::from_bytes(&bytes)?)
    }

    fn extensions(&self) -> &[&str] {
        &["animations.ron"]
    }
}