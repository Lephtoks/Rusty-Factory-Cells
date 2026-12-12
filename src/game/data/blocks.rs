use bevy::asset::io::Reader;
use bevy::asset::{AssetEvent, AssetLoader, LoadContext};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::game::world::blocks::{BlockDef, BlockType};

const BLOCKS_PATH: &str = "data/blocks.ron";

#[derive(Asset, TypePath, Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct BlockDefs(pub Vec<BlockDef>);

#[derive(Resource, Debug, Default)]
pub struct BlockCatalog(HashMap<BlockType, BlockDef>);

impl BlockCatalog {
    pub fn get(&self, block_type: BlockType) -> Option<&BlockDef> {
        self.0.get(&block_type)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&BlockType, &BlockDef)> {
        self.0.iter()
    }

    pub fn is_loaded(&self) -> bool {
        !self.0.is_empty()
    }
}

impl From<Vec<BlockDef>> for BlockCatalog {
    fn from(defs: Vec<BlockDef>) -> Self {
        Self(defs.into_iter().map(|def| (def.block_type, def)).collect())
    }
}

#[derive(Resource)]
pub(crate) struct BlockDefsHandle(Handle<BlockDefs>);
impl BlockDefsHandle {
    pub(crate) fn is_loaded(&self, asset_server: &AssetServer) -> bool {
        asset_server.is_loaded_with_dependencies(&self.0)
    }
}

pub struct BlocksPlugin;

impl Plugin for BlocksPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<BlockDefs>()
            .register_asset_loader(BlockDefsLoader)
            .init_resource::<BlockCatalog>()
            .add_systems(Startup, load_block_defs)
            .add_systems(
                Update,
                sync_block_catalog.run_if(on_message::<AssetEvent<BlockDefs>>),
            );
    }
}

fn load_block_defs(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(BlockDefsHandle(asset_server.load(BLOCKS_PATH)));
}

fn sync_block_catalog(
    handle: Res<BlockDefsHandle>,
    defs: Res<Assets<BlockDefs>>,
    mut catalog: ResMut<BlockCatalog>,
    mut events: MessageReader<AssetEvent<BlockDefs>>,
) {
    let mut resync = false;
    for event in events.read() {
        match event {
            AssetEvent::Added { id }
            | AssetEvent::Modified { id }
            | AssetEvent::LoadedWithDependencies { id }
                if *id == handle.0.id() =>
            {
                resync = true;
            }
            AssetEvent::Removed { id } | AssetEvent::Unused { id } if *id == handle.0.id() => {
                catalog.0.clear();
            }
            _ => {}
        }
    }

    if resync {
        if let Some(defs) = defs.get(&handle.0) {
            *catalog = BlockCatalog::from(defs.0.clone());
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BlockDefsLoaderError {
    #[error("failed to read block definitions: {0}")]
    Read(#[from] std::io::Error),
    #[error("failed to deserialize block definitions: {0}")]
    Ron(#[from] ron::error::SpannedError),
}

#[derive(Default, TypePath)]
struct BlockDefsLoader;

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