use std::collections::HashMap;
use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, LoadDirectError, RenderAssetUsages};
use bevy::image::{
    ImageSampler, TextureAtlas, TextureAtlasBuilder, TextureAtlasBuilderError, TextureAtlasLayout,
};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crate::game::data::animations::{AtlasAnimationDef, AtlasManifest};
use crate::game::data::atlases::Atlas;
pub(crate) use crate::game::data::atlases::BlockAtlas;
use crate::game::world::blocks::SpriteAnimationId;

pub const BLOCKS_ATLAS_PATH: &str = "";

#[derive(Resource)]
pub(crate) struct AtlasRegistry(HashMap<Handle<AnimatedSpriteAtlas>, fn(&mut Commands, Handle<AnimatedSpriteAtlas>)>);
impl AtlasRegistry {
    pub(crate) fn is_loaded(&self, asset_server: &AssetServer) -> bool {
        !self.0.is_empty()
            && self
                .0
                .keys()
                .all(|handle| asset_server.is_loaded_with_dependencies(handle))
    }
}
pub struct AtlasPlugin;
impl AtlasPlugin {
    fn new() -> Self {
        AtlasPlugin {}
    }
}
impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<AnimatedSpriteAtlas>()
            .register_asset_loader(AtlasLoader);

        app.insert_resource(AtlasRegistry(HashMap::new()));

        app.add_systems(Startup, load_atlases)
            .add_systems(
                Update,
                apply_atlases.run_if(on_message::<AssetEvent<AnimatedSpriteAtlas>>),
            );
    }
}


#[derive(Asset, TypePath)]
pub struct AnimatedSpriteAtlas {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub animations: HashMap<SpriteAnimationId, SpriteAnimation>,
}

impl AnimatedSpriteAtlas {
    pub fn animation(&self, id: &SpriteAnimationId) -> Option<&SpriteAnimation> {
        self.animations.get(id)
    }

    pub fn sprite(&self, id: &SpriteAnimationId) -> Option<Sprite> {
        let animation = self.animation(id)?;
        Some(self.sprite_at(animation, 0))
    }

    pub fn sprite_at(&self, animation: &SpriteAnimation, frame: usize) -> Sprite {
        let index = animation.sprites.get(frame).copied().unwrap_or(0);
        let mut sprite = Sprite::from_atlas_image(
            self.image.clone(),
            TextureAtlas {
                layout: self.layout.clone(),
                index,
            },
        );
        sprite.custom_size = Some(Vec2::new(32., 32.));
        sprite
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpriteAnimation {
    pub id: SpriteAnimationId,
    pub fps: f32,
    pub sprites: Vec<usize>,
}



fn load_atlases(
    asset_server: Res<AssetServer>,
    mut registry: ResMut<AtlasRegistry>,
) {
    struct Shortcut<'a, 'b, 'c> {
        asset_server: &'a Res<'b, AssetServer>,
        registry: &'a mut ResMut<'c, AtlasRegistry>,
    }
    impl<'a, 'b, 'c> Shortcut<'a, 'b, 'c> {
        fn load_atlas<T: Atlas>(&mut self) {
            let handle = self.asset_server.load::<AnimatedSpriteAtlas>(T::PATH);
            self.registry.0.insert(handle.clone(), T::represent());
        }
    }
    let mut register = Shortcut {
        asset_server: &asset_server,
        registry: &mut registry
    };

    register.load_atlas::<BlockAtlas>();
}

fn apply_atlases(
    mut commands: Commands,
    mut events: MessageReader<AssetEvent<AnimatedSpriteAtlas>>,
    registry: Res<AtlasRegistry>,
    asset_server: Res<AssetServer>,
) {
    for event in events.read() {
        let id = match event {
            AssetEvent::Added { id } | AssetEvent::Modified { id } => *id,
            _ => continue,
        };
        
        let Some(handle) = asset_server.get_id_handle::<AnimatedSpriteAtlas>(id) else {
            continue;
        };

        if let Some(represent) = registry.0.get(&handle) {
            represent(&mut commands, handle);
        }
    }
}

#[derive(Default, TypePath)]
pub struct AtlasLoader;

impl AssetLoader for AtlasLoader {
    type Asset = AnimatedSpriteAtlas;
    type Settings = ();
    type Error = AtlasLoaderError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &Self::Settings,
        load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;

        let manifest: AtlasManifest = ron::de::from_bytes(&bytes)?;

        let mut strips = Vec::with_capacity(manifest.0.len());
        for def in manifest.0 {
            let image = load_context
                .load_builder()
                .load_value::<Image>(def.texture.clone())
                .await
                .map_err(|source| AtlasLoaderError::Texture {
                    id: def.id.clone(),
                    source,
                })?;

            strips.push((def, image.take()));
        }

        let built = assemble_atlas(&strips)?;
        let image = load_context.add_labeled_asset("image", built.image);
        let layout = load_context.add_labeled_asset("layout", built.layout);

        Ok(AnimatedSpriteAtlas {
            image,
            layout,
            animations: built.animations,
        })
    }

    fn extensions(&self) -> &[&str] {
        &["atlas.ron"]
    }
}

struct BuiltAtlas {
    image: Image,
    layout: TextureAtlasLayout,
    animations: HashMap<SpriteAnimationId, SpriteAnimation>,
}

#[derive(Debug, thiserror::Error)]
pub enum AtlasLoaderError {
    #[error("failed to read atlas manifest: {0}")]
    Read(#[from] std::io::Error),
    #[error("failed to deserialize atlas manifest: {0}")]
    Ron(#[from] ron::error::SpannedError),
    #[error("failed to load texture for animation `{id}`: {source}")]
    Texture {
        id: SpriteAnimationId,
        #[source]
        source: LoadDirectError,
    },
    #[error("animation `{id}` strip is {width}x{height}, expected square {frame_size}px frames")]
    InvalidStripSize {
        id: SpriteAnimationId,
        width: u32,
        height: u32,
        frame_size: u32,
    },
    #[error("animation `{id}` strip could not be converted to RGBA8")]
    UnsupportedFormat { id: SpriteAnimationId },
    #[error("failed to pack atlas: {0}")]
    Pack(#[from] TextureAtlasBuilderError),
}

fn assemble_atlas(
    strips: &[(AtlasAnimationDef, Image)],
) -> Result<BuiltAtlas, AtlasLoaderError> {
    let mut frames = Vec::new();
    let mut animations = HashMap::with_capacity(strips.len());

    for (def, strip) in strips {
        let strip = strip
            .convert(TextureFormat::Rgba8UnormSrgb)
            .ok_or_else(|| AtlasLoaderError::UnsupportedFormat { id: def.id.clone() })?;

        let width = strip.width();
        let height = strip.height();

        let frame_size = width;

        if width == 0 || height == 0 || height % frame_size != 0 {
            return Err(AtlasLoaderError::InvalidStripSize {
                id: def.id.clone(),
                width,
                height,
                frame_size,
            });
        }

        let first_frame = frames.len();

        for frame in 0..height / frame_size {
            frames.push(extract_frame(&strip, frame, frame_size));
        }

        animations.insert(
            def.id.clone(),
            SpriteAnimation {
                id: def.id.clone(),
                fps: def.fps,
                sprites: (first_frame..frames.len()).collect(),
            },
        );
    }

    let mut builder = TextureAtlasBuilder::default();
    builder
        .format(TextureFormat::Rgba8UnormSrgb)
        .padding(UVec2::ZERO);

    for frame in &frames {
        builder.add_texture(None, frame);
    }

    let (layout, _, mut image) = builder.build()?;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.sampler = ImageSampler::nearest();

    Ok(BuiltAtlas {
        image,
        layout,
        animations,
    })
}

fn extract_frame(strip: &Image, frame: u32, frame_size: u32) -> Image {
    const PIXEL_SIZE: usize = 4;

    let frame_size = frame_size as usize;
    let strip_width = strip.width() as usize;
    let source_y = frame as usize * frame_size;

    let source = strip
        .data
        .as_ref()
        .expect("converted strip image has pixel data");
    let mut data = vec![0; frame_size * frame_size * PIXEL_SIZE];

    for row in 0..frame_size {
        let source_start = ((source_y + row) * strip_width) * PIXEL_SIZE;
        let source_end = source_start + frame_size * PIXEL_SIZE;
        let target_start = row * frame_size * PIXEL_SIZE;

        data[target_start..target_start + frame_size * PIXEL_SIZE]
            .copy_from_slice(&source[source_start..source_end]);
    }

    Image::new(
        Extent3d {
            width: frame_size as u32,
            height: frame_size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD,
    )
}
