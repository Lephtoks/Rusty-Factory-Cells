use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::game::data::atlas::BlockAtlasPlugin;
use crate::game::world::blocks::BlockDef;

pub const BLOCKS_PATH: &str = "data/blocks.ron";

#[derive(Asset, TypePath, Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockDefs(pub Vec<BlockDef>);

#[derive(Debug, thiserror::Error)]
pub enum BlockDefsLoaderError {
    #[error("failed to read block definitions: {0}")]
    Read(#[from] std::io::Error),
    #[error("failed to deserialize block definitions: {0}")]
    Ron(#[from] ron::error::SpannedError),
}

#[derive(Default, TypePath)]
pub struct BlockDefsLoader;

impl AssetLoader for BlockDefsLoader {
    type Asset = BlockDefs;
    type Settings = ();
    type Error = BlockDefsLoaderError;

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
        &["blocks.ron"]
    }
}

pub struct BlockDataPlugin;

impl Plugin for BlockDataPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<BlockDefs>()
            .register_asset_loader(BlockDefsLoader)
            .add_plugins(BlockAtlasPlugin);
    }
}