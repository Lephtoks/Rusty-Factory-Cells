use std::collections::HashMap;

use bevy::asset::{LoadState, RenderAssetUsages};
use bevy::image::{ImageSampler, TextureAtlas, TextureAtlasLayout};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::game::data::animations::{
    ANIMATIONS_PATH, BlockAnimationDef, BlockAnimationDefs, BlockAnimationDefsLoader,
};
use crate::game::world::blocks::{BlockAnimation, BlockAnimationId};

pub const BLOCK_FRAME_SIZE: u32 = 32;

pub const ATLAS_COLUMNS: u32 = 8;

#[derive(Resource, Debug, Clone)]
pub struct BlockAnimations {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub animations: HashMap<BlockAnimationId, BlockAnimation>,
}

impl BlockAnimations {
    pub fn sprite(&self, id: &BlockAnimationId) -> Option<Sprite> {
        let animation = self.animations.get(id)?;
        let index = *animation.sprites.first()?;

        Some(Sprite::from_atlas_image(
            self.image.clone(),
            TextureAtlas {
                layout: self.layout.clone(),
                index,
            },
        ))
    }
}

#[derive(Component, Debug, Clone)]
pub struct BlockAnimationPlayer {
    pub animation: BlockAnimationId,
    pub frame: usize,
    pub elapsed: f32,
}

impl BlockAnimationPlayer {
    pub fn new(animation: impl Into<BlockAnimationId>) -> Self {
        Self {
            animation: animation.into(),
            frame: 0,
            elapsed: 0.0,
        }
    }
}

#[derive(Resource)]
struct BlockAtlasLoader {
    defs: Handle<BlockAnimationDefs>,
    strips: Vec<(BlockAnimationDef, Handle<Image>)>,
}

struct BuiltBlockAtlas {
    image: Image,
    layout: TextureAtlasLayout,
    animations: HashMap<BlockAnimationId, BlockAnimation>,
}

#[derive(Debug, thiserror::Error)]
enum BlockAtlasError {
    #[error("animation `{id}` strip is {width}x{height}, expected square {frame_size}px frames")]
    InvalidStripSize {
        id: BlockAnimationId,
        width: u32,
        height: u32,
        frame_size: u32,
    },
    #[error("animation `{id}` strip could not be converted to RGBA8")]
    UnsupportedFormat { id: BlockAnimationId },
}

pub struct BlockAtlasPlugin;

impl Plugin for BlockAtlasPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<BlockAnimationDefs>()
            .register_asset_loader(BlockAnimationDefsLoader)
            .add_systems(Startup, request_block_atlas)
            .add_systems(
                Update,
                build_block_atlas.run_if(resource_exists::<BlockAtlasLoader>),
            )
            .add_systems(
                Update,
                animate_block_sprites.run_if(resource_exists::<BlockAnimations>),
            );
    }
}

fn request_block_atlas(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(BlockAtlasLoader {
        defs: asset_server.load(ANIMATIONS_PATH),
        strips: Vec::new(),
    });
}

fn build_block_atlas(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    defs_assets: Res<Assets<BlockAnimationDefs>>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut loader: ResMut<BlockAtlasLoader>,
) {
    match asset_server.get_load_state(loader.defs.id()) {
        Some(LoadState::Loaded) => {}
        Some(LoadState::Failed(error)) => {
            error!("failed to load `{ANIMATIONS_PATH}`: {error}");
            commands.remove_resource::<BlockAtlasLoader>();
            return;
        }
        _ => return,
    }

    let Some(defs) = defs_assets.get(&loader.defs) else {
        return;
    };

    if defs.0.is_empty() {
        warn!("`{ANIMATIONS_PATH}` contains no block animations");
        commands.remove_resource::<BlockAtlasLoader>();
        return;
    }

    if loader.strips.is_empty() {
        loader.strips = defs.0.iter().cloned().map(|def| {
                let handle = asset_server.load(def.texture.clone());
                (def, handle)
            }).collect();
        return;
    }

    for (def, handle) in &loader.strips {
        match asset_server.get_load_state(handle.id()) {
            Some(LoadState::Loaded) => {}
            Some(LoadState::Failed(error)) => {
                error!(
                    "failed to load texture `{}` for animation `{}`: {error}",
                    def.texture, def.id.0
                );
                commands.remove_resource::<BlockAtlasLoader>();
                return;
            }
            _ => return,
        }
    }

    let strips: Vec<_> = loader
        .strips
        .iter()
        .filter_map(|(def, handle)| images.get(handle).map(|image| (def, image)))
        .collect();

    if strips.len() != loader.strips.len() {
        return;
    }

    match assemble_atlas(&strips) {
        Ok(built) => {
            info!(
                "built block atlas: {} animations, {} frames",
                built.animations.len(),
                built
                    .animations
                    .values()
                    .map(|animation| animation.sprites.len())
                    .sum::<usize>()
            );

            let image = images.add(built.image);
            let layout = layouts.add(built.layout);

            commands.insert_resource(BlockAnimations {
                image,
                layout,
                animations: built.animations,
            });
            commands.remove_resource::<BlockAtlasLoader>();
        }
        Err(error) => {
            error!("failed to build block atlas: {error}");
            commands.remove_resource::<BlockAtlasLoader>();
        }
    }
}

fn assemble_atlas(
    strips: &[(&BlockAnimationDef, &Image)],
) -> Result<BuiltBlockAtlas, BlockAtlasError> {
    let prepared = strips
        .iter()
        .map(|(def, image)| {
            let image = image
                .convert(TextureFormat::Rgba8UnormSrgb)
                .ok_or_else(|| BlockAtlasError::UnsupportedFormat { id: def.id.clone() })?;

            let width = image.width();
            let height = image.height();

            if width != BLOCK_FRAME_SIZE || height == 0 || height % BLOCK_FRAME_SIZE != 0 {
                return Err(BlockAtlasError::InvalidStripSize {
                    id: def.id.clone(),
                    width,
                    height,
                    frame_size: BLOCK_FRAME_SIZE,
                });
            }

            Ok((*def, image, height / BLOCK_FRAME_SIZE))
        })
        .collect::<Result<Vec<_>, BlockAtlasError>>()?;

    let total_frames: u32 = prepared.iter().map(|(_, _, frames)| *frames).sum();
    let columns = ATLAS_COLUMNS.min(total_frames.max(1));
    let rows = total_frames.div_ceil(columns).max(1);
    let atlas_size = UVec2::new(
        columns * BLOCK_FRAME_SIZE,
        rows * BLOCK_FRAME_SIZE,
    );

    let mut atlas = Image::new_fill(
        Extent3d {
            width: atlas_size.x,
            height: atlas_size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    atlas.sampler = ImageSampler::nearest();

    let mut next_frame = 0;
    let mut animations = HashMap::with_capacity(prepared.len());

    for (def, strip, frame_count) in &prepared {
        let first_frame = next_frame;

        for frame in 0..*frame_count {
            copy_frame(strip, frame, &mut atlas, atlas_size, columns, next_frame);
            next_frame += 1;
        }

        animations.insert(
            def.id.clone(),
            BlockAnimation {
                id: def.id.clone(),
                fps: def.fps,
                sprites: (first_frame as usize..next_frame as usize).collect(),
            },
        );
    }

    Ok(BuiltBlockAtlas {
        image: atlas,
        layout: TextureAtlasLayout::from_grid(
            UVec2::splat(BLOCK_FRAME_SIZE),
            columns,
            rows,
            None,
            None,
        ),
        animations,
    })
}

fn copy_frame(
    strip: &Image,
    frame: u32,
    atlas: &mut Image,
    atlas_size: UVec2,
    columns: u32,
    atlas_index: u32,
) {
    const PIXEL_SIZE: usize = 4;

    let frame_size = BLOCK_FRAME_SIZE as usize;
    let strip_width = strip.width() as usize;
    let source_y = frame as usize * frame_size;
    let target_x = (atlas_index % columns) as usize * frame_size;
    let target_y = (atlas_index / columns) as usize * frame_size;

    let source = strip
        .data
        .as_ref()
        .expect("converted strip image has pixel data");
    let target = atlas
        .data
        .as_mut()
        .expect("block atlas image has pixel data");

    for row in 0..frame_size {
        let source_start = ((source_y + row) * strip_width) * PIXEL_SIZE;
        let source_end = source_start + frame_size * PIXEL_SIZE;
        let target_start = ((target_y + row) * atlas_size.x as usize + target_x) * PIXEL_SIZE;

        target[target_start..target_start + frame_size * PIXEL_SIZE]
            .copy_from_slice(&source[source_start..source_end]);
    }
}

fn animate_block_sprites(
    time: Res<Time>,
    animations: Res<BlockAnimations>,
    mut query: Query<(&mut BlockAnimationPlayer, &mut Sprite)>,
) {
    for (mut player, mut sprite) in &mut query {
        let Some(animation) = animations.animations.get(&player.animation) else {
            continue;
        };

        let frame_count = animation.sprites.len();
        if frame_count == 0 || animation.fps <= 0.0 {
            continue;
        }

        if player.frame >= frame_count {
            player.frame = 0;
        }

        player.elapsed += time.delta_secs();
        let frame_duration = 1.0 / animation.fps;

        while player.elapsed >= frame_duration {
            player.elapsed -= frame_duration;
            player.frame = (player.frame + 1) % frame_count;
        }

        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = animation.sprites[player.frame];
        }
    }
}