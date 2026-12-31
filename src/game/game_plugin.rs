use bevy::prelude::*;

use crate::game::data::atlas::{AtlasRegistry, BlockAtlas};
use crate::game::data::blocks::{BlockCatalog, BlockDefsHandle};
use crate::game::ui::inventory::InventoryUiAssets;

pub struct GamePlugin;

#[derive(States, Default, Clone, Debug, Eq, Hash, PartialEq)]
pub enum LoadState {
    #[default]
    AssetLoad,
    GameLoad,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<LoadState>()
            .add_systems(Update, finish_asset_load.run_if(in_state(LoadState::AssetLoad)));
    }
}

fn finish_asset_load(
    asset_server: Res<AssetServer>,
    atlases: Res<AtlasRegistry>,
    blocks: Res<BlockDefsHandle>,
    block_atlas: Option<Res<BlockAtlas>>,
    block_catalog: Option<Res<BlockCatalog>>,
    ui_assets: Res<InventoryUiAssets>,

    mut next_state: ResMut<NextState<LoadState>>,
) {
    if atlases.is_loaded(&asset_server)
        && blocks.is_loaded(&asset_server)
        && ui_assets.is_loaded(&asset_server)
        && resource_exists::<BlockAtlas>(block_atlas)
        && resource_exists::<BlockCatalog>(block_catalog)
    {
        next_state.set(LoadState::GameLoad);
    }
}
