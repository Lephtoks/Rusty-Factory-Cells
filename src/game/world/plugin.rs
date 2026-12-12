use crate::game::world::cell::Cell;
use bevy::prelude::*;
use crate::game::data::atlas::{AnimatedSpriteAtlas, BlockAtlas};
use crate::game::game_plugin::LoadState;
use crate::game::world::blocks::AnimateSprite;

pub struct WorldPlugin;
pub struct WorldTestingPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, animate_sprites
            .run_if(in_state(LoadState::GameLoad)));
    }
}
fn animate_sprites(
    block_animations: Res<BlockAtlas>,
    atlases: Res<Assets<AnimatedSpriteAtlas>>,
    time: Res<Time>,
    mut animated_sprites: Query<(&mut Sprite, &mut AnimateSprite)>,
) {
    for (mut sprite, mut anim_sprite) in &mut animated_sprites {
        let Some(anim) = atlases.get(&block_animations.0) else {
            continue;
        };
        let Some(anim) = anim.animation(&anim_sprite.id) else {
            warn!("Unable to use animation '{}'!", anim_sprite.id);
            continue;
        };

        let len = anim.sprites.len();
        if len == 0 || anim.fps <= 0.0 {
            continue;
        }

        let duration = len as f32 / anim.fps;
        anim_sprite.time = (anim_sprite.time + time.delta_secs()) % duration;

        let frame = ((anim_sprite.time * anim.fps) as usize).min(len - 1);

        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = anim.sprites[frame];
        }
    }
}

impl Plugin for WorldTestingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(LoadState::GameLoad), create_cells)
            .add_systems(Update, spawn_animation_preview.run_if(in_state(LoadState::GameLoad)));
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
    animations: Option<Res<BlockAtlas>>,
    atlases: Res<Assets<AnimatedSpriteAtlas>>,
    mut spawned: Local<bool>,
) {
    if *spawned {
        return;
    }

    let Some(animations) = animations else {
        return;
    };

    let Some(animations) = atlases.get(&animations.0) else {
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
            AnimateSprite::new(id.clone()),
            Transform::from_xyz(x, y, 10.0),
        ));
    }
}

