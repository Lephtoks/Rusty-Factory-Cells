use bevy::prelude::*;
pub const HOTBAR_SLOT_COUNT: usize = 6;
const SLOT_SIZE: f32 = 64.0;
const SLOT_LABEL_FONT_SIZE: f32 = 22.0;
const SLOT_LABEL_LEFT_MARGIN: f32 = 6.0;
const SLOT_LABEL_BOTTOM_MARGIN: f32 = 4.0;
const SLOT_LABEL_COLOR: Color = Color::srgb(0.36, 0.36, 0.36);

#[derive(Resource, Default)]
pub struct InventoryUiAssets {
    pub slot_texture: Option<Handle<Image>>,
}

impl InventoryUiAssets {
    pub fn load(&mut self, asset_server: &AssetServer) {
        self.slot_texture = Some(asset_server.load("textures/ui/inventory_slot.png"));
    }

    pub fn is_loaded(&self, asset_server: &AssetServer) -> bool {
        self.slot_texture
            .as_ref()
            .is_some_and(|handle| asset_server.is_loaded_with_dependencies(handle))
    }
}

#[derive(Component)]
pub struct InventoryHotbar;

#[derive(Component)]
pub struct InventorySlot {
    pub index: usize,
}

pub fn spawn_inventory_hotbar(mut commands: Commands, assets: Res<InventoryUiAssets>) {
    let Some(slot_texture) = assets.slot_texture.clone() else {
        warn!("Inventory slot texture is not loaded");
        return;
    };

    commands
        .spawn((
            InventoryHotbar,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|hotbar| {
            for index in 0..HOTBAR_SLOT_COUNT {
                hotbar
                    .spawn((
                        InventorySlot { index },
                        ImageNode {
                            image: slot_texture.clone(),
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                        Node {
                            width: Val::Px(SLOT_SIZE),
                            height: Val::Px(SLOT_SIZE),
                            justify_content: JustifyContent::FlexStart,
                            align_items: AlignItems::FlexEnd,
                            ..default()
                        },
                    ))
                    .with_children(|slot| {
                        slot.spawn((
                            Text::new((index + 1).to_string()),
                            TextFont::from_font_size(SLOT_LABEL_FONT_SIZE),
                            TextColor(SLOT_LABEL_COLOR),
                            Node {
                                margin: UiRect {
                                    left: Val::Px(SLOT_LABEL_LEFT_MARGIN),
                                    bottom: Val::Px(SLOT_LABEL_BOTTOM_MARGIN),
                                    ..default()
                                },
                                ..default()
                            },
                        ));
                    });
            }
        });
}
