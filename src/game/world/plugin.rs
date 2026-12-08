use crate::game::data::atlas::{BlockAnimationPlayer, BlockAnimations};
use crate::game::world::cell::Cell;
use bevy::prelude::*;

pub struct WorldPlugin;
pub struct WorldTestingPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        // app.add_systems(Startup, );
    }
}

impl Plugin for WorldTestingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_cells)
            .add_systems(Update, spawn_animation_preview);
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

fn spawn_animation_preview(
    mut commands: Commands,
    animations: Option<Res<BlockAnimations>>,
    mut spawned: Local<bool>,
) {
    if *spawned {
        return;
    }

    let Some(animations) = animations else {
        return;
    };

    *spawned = true;

    let mut ids: Vec<_> = animations.animations.keys().cloned().collect();
    ids.sort_by(|a, b| a.0.cmp(&b.0));

    for (i, id) in ids.iter().enumerate() {
        let Some(sprite) = animations.sprite(id) else {
            continue;
        };

        let x = -120.0 + (i % 5) as f32 * 48.0;
        let y = 160.0 - (i / 5) as f32 * 48.0;

        commands.spawn((
            sprite,
            BlockAnimationPlayer::new(id.clone()),
            Transform::from_xyz(x, y, 10.0),
        ));
    }
}

