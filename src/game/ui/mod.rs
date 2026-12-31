pub mod inventory;

use bevy::prelude::*;

use crate::game::game_plugin::LoadState;
use crate::game::ui::inventory::{InventoryUiAssets, spawn_inventory_hotbar};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryUiAssets>()
            .add_systems(Startup, load_ui_assets)
            .add_systems(OnEnter(LoadState::GameLoad), spawn_inventory_hotbar);
    }
}

fn load_ui_assets(asset_server: Res<AssetServer>, mut assets: ResMut<InventoryUiAssets>) {
    assets.load(&asset_server);
}
