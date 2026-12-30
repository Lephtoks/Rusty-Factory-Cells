use bevy::ecs::error::info;
use bevy::log::tracing_subscriber::filter::combinator::And;
use bevy::math::ops::sin;
use crate::game::world::cell::{create_block_entity, Cell, TileBlock, DragStartPos};
use bevy::prelude::*;
use crate::game::data::atlas::{AnimatedSpriteAtlas, BlockAtlas};
use crate::game::game_plugin::LoadState;
use crate::game::data::blocks::{BlockCatalog};
use crate::game::world::blocks::{AnimateSprite, BlockState, BlockType, WrongBlockMarker};
use crate::game::world::outline::RectOutlinePlugin;
use crate::game::world::representer::{Representer, RepresenterStore};
use crate::game::world::selection::CellSelection;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellSelection>()
            .init_resource::<RepresenterStore>()
            .init_resource::<DragStartPos>()
            .add_systems(OnEnter(LoadState::GameLoad), init_representer)
            .add_plugins(RectOutlinePlugin)
            .add_systems(Update, animate_sprites
                .run_if(in_state(LoadState::GameLoad)))
            .add_systems(Update, (process_block_state, animate_wrong_block, reset_state_of_wrong_block));
    }
}
fn init_representer(
    mut commands: Commands,
    mut store: ResMut<RepresenterStore>,
) {
    let mut representer = Representer::one(TileBlock::Entity(create_block_entity(&mut commands, BlockType::Drill)));
    representer.insert(IVec2::ONE, TileBlock::Entity(create_block_entity(&mut commands, BlockType::CellAnchor)));
    representer.insert(-IVec2::ONE, TileBlock::Entity(create_block_entity(&mut commands, BlockType::CellAnchor)));
    store.set(representer);
}
fn process_block_state(
    blocks: Query<(&mut Sprite, &BlockState), Changed<BlockState>>,
) {
    for (mut sprite, state) in blocks {
        match state {
            BlockState::GHOST => {
                sprite.color.set_alpha(0.8);
            }
            BlockState::WORKING => {
                sprite.color.set_alpha(1.);
            }
        }
    }
}
fn animate_wrong_block(
    blocks: Query<(&mut Sprite), With<WrongBlockMarker>>,
    time: Res<Time>,
) {
    let sin = sin(time.elapsed_secs_wrapped()*4.) * 0.15 + 0.45;
    for mut sprite in blocks {
        let alpha = sprite.color.alpha();
        sprite.color = Color::srgba(1., 1. - sin, 1.-sin, alpha);
    }
}
fn reset_state_of_wrong_block(
    mut blocks: Query<(&mut Sprite, &BlockState)>,
    mut removed: RemovedComponents<WrongBlockMarker>,
) {
    for removed in removed.read() {
        if let Ok((mut sprite, state)) = blocks.get_mut(removed) {
            match state {
                BlockState::GHOST => {
                    sprite.color = Color::srgba(1., 1., 1., 0.8);
                }
                BlockState::WORKING => {
                    sprite.color = Color::srgba(1., 1., 1., 1.);
                }
            }
        }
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
pub struct WorldTestingPlugin;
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
        Cell::new(),
        tilemap.0,
        tilemap.1,
        Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
    )).observe(Cell::on_click_start)
        .observe(Cell::on_drag_start)
        .observe(Cell::on_drag)
        .observe(Cell::on_drag_end)
        .observe(Cell::on_hover);
}

fn spawn_animation_preview(
    mut commands: Commands,
    defs: Res<BlockCatalog>,
    mut cells: Query<(Entity, &mut Cell)>,
    mut spawned: Local<bool>,
) {
    if *spawned {
        return;
    }

    for (cell_entity, mut cell) in cells.iter_mut() {
        for (i, (typ, _def)) in defs.iter().enumerate() {
            *spawned = true;
            cell.spawn_block_entity(commands.entity(cell_entity), IVec2::new((i % 5) as i32, (i / 5) as i32), *typ);
        }
    }
}