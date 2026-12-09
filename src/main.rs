pub mod game;

use bevy::prelude::*;
use crate::game::data::atlas::BlockAtlasPlugin;
use crate::game::world::plugin::{WorldPlugin, WorldTestingPlugin};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()));
    app.add_systems(Startup, spawn_camera);
    app.add_plugins(BlockAtlasPlugin);
    app.add_plugins(WorldPlugin);
    app.add_plugins(WorldTestingPlugin);

    app.run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}