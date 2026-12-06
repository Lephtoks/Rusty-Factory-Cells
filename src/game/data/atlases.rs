use bevy::prelude::*;
use crate::game::data::atlas::AnimatedSpriteAtlas;

#[derive(Resource)]
pub struct BlockAtlas(pub Handle<AnimatedSpriteAtlas>);
impl Atlas for BlockAtlas {
    const PATH: &'static str = "data/blocks.atlas.ron";

    fn represent() -> fn(&mut Commands, handle: Handle<AnimatedSpriteAtlas>) {
        |commands, handle| { commands.insert_resource(BlockAtlas(handle)); }
    }
}
pub trait Atlas {
    const PATH: &'static str;
    fn represent() -> fn(&mut Commands, handle: Handle<AnimatedSpriteAtlas>);
}