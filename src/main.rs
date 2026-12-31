pub mod game;

use bevy::prelude::*;
use crate::game::data::atlas::AtlasPlugin;
use crate::game::data::blocks::BlocksPlugin;
use crate::game::data::settings::SettingsPlugin;
use crate::game::game_plugin::GamePlugin;
use crate::game::ui::UiPlugin;
use crate::game::world::camera::{CameraMovementPlugin, MainCamera};
use crate::game::world::plugin::{WorldPlugin, WorldTestingPlugin};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()));
    app.add_systems(Startup, spawn_camera);
    app.add_plugins(GamePlugin);
    app.add_plugins(AtlasPlugin);
    app.add_plugins(BlocksPlugin);
    app.add_plugins(WorldPlugin);
    app.add_plugins(WorldTestingPlugin);
    app.add_plugins(CameraMovementPlugin);
    app.add_plugins(SettingsPlugin);
    app.add_plugins(UiPlugin);
    app.add_plugins(MeshPickingPlugin);
    
    app.run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, MainCamera));
}