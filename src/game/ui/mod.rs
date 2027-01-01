pub mod inventory;

use bevy::prelude::*;

use crate::game::game_plugin::LoadState;
use crate::game::ui::inventory::{
    InventoryUiAssets, animate_menu_slots, close_menus_on_click_outside, spawn_inventory_hotbar,
};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryUiAssets>()
            .add_systems(Startup, load_ui_assets)
            .add_systems(OnEnter(LoadState::GameLoad), spawn_inventory_hotbar)
            .add_systems(Update, animate_menu_slots.run_if(in_state(LoadState::GameLoad)))
            .add_observer(close_menus_on_click_outside);
    }
}

fn load_ui_assets(asset_server: Res<AssetServer>, mut assets: ResMut<InventoryUiAssets>) {
    assets.load(&asset_server);
}
