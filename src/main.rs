pub mod game;

use bevy::prelude::*;
use crate::game::data::blocks::BlockDataPlugin;
use crate::game::world::plugin::WorldTestingPlugin;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()));
    app.add_systems(Startup, spawn_camera);
    app.add_plugins(BlockDataPlugin);
    app.add_plugins(WorldTestingPlugin);

    app.run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}