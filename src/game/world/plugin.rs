use bevy::prelude::*;
use crate::game::world::cell::Cell;

pub struct WorldPlugin;
pub struct WorldTestingPlugin;


impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        // app.add_systems(Startup, );
    }
}



impl Plugin for WorldTestingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_cells);
    }
}
fn create_cells(
    asset_server: Res<AssetServer>,
    mut commands: Commands,
) {
    let tilemap = Cell::generate_tilemap(asset_server, 8);
    commands.spawn((
        tilemap.0,
        tilemap.1,
        Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
    ));
}

