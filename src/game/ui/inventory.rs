use bevy::prelude::*;
pub const HOTBAR_SLOT_COUNT: usize = 6;
const SLOT_SIZE: f32 = 64.0;
const SLOT_LABEL_FONT_SIZE: f32 = 22.0;
const SLOT_LABEL_LEFT_MARGIN: f32 = 6.0;
const SLOT_LABEL_BOTTOM_MARGIN: f32 = 4.0;
const SLOT_LABEL_COLOR: Color = Color::srgb(0.36, 0.36, 0.36);

const MENU_FIRST_SLOT_DURATION: f32 = 0.12;
const MENU_SLOT_APPEAR_DELAY: f32 = 0.06;
const MENU_SLOT_APPEAR_DURATION: f32 = 0.18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Logistics,
    Resource,
    Power,
    Military,
}

impl Category {
    const ALL: [Category; 4] = [
        Category::Logistics,
        Category::Resource,
        Category::Power,
        Category::Military,
    ];
    const COUNT: usize = Self::ALL.len();

    const fn index(self) -> usize {
        self as usize
    }

    const fn icon_path(self) -> &'static str {
        match self {
            Category::Logistics => "textures/ui/logistic_icon.png",
            Category::Resource => "textures/ui/resource_icon.png",
            Category::Power => "textures/ui/power_icon.png",
            Category::Military => "textures/ui/military_icon.png",
        }
    }
}

#[derive(Resource, Default)]
pub struct InventoryUiAssets {
    pub slot_texture: Option<Handle<Image>>,
    category_icons: [Option<Handle<Image>>; Category::COUNT],
}

impl InventoryUiAssets {
    pub fn load(&mut self, asset_server: &AssetServer) {
        self.slot_texture = Some(asset_server.load("textures/ui/inventory_slot.png"));
        for category in Category::ALL {
            self.category_icons[category.index()] = Some(asset_server.load(category.icon_path()));
        }
    }

    pub fn is_loaded(&self, asset_server: &AssetServer) -> bool {
        self.slot_texture
            .as_ref()
            .is_some_and(|handle| asset_server.is_loaded_with_dependencies(handle))
            && self.category_icons.iter().all(|icon| {
                icon.as_ref()
                    .is_some_and(|handle| asset_server.is_loaded_with_dependencies(handle))
            })
    }

    fn category_icon(&self, category: Category) -> Option<Handle<Image>> {
        self.category_icons[category.index()].clone()
    }
}

#[derive(Component)]
pub struct InventoryHotbar;

#[derive(Component)]
pub struct InventorySlot {
    pub index: usize,
}

#[derive(Component, Default)]
pub struct SlotCategory(pub Option<Category>);

#[derive(Component)]
pub(super) struct HotbarMenu {
    host: Entity,
}

#[derive(Component)]
struct HotbarMenuSlot {
    host: Entity,
    category: Category,
}

#[derive(Component)]
pub(super) struct MenuSlotIcon;

#[derive(Component)]
pub(super) struct MenuSlotAppear {
    elapsed: f32,
    delay: f32,
    duration: f32,
    slide_x: f32,
    slide_y: f32,
}

pub fn spawn_inventory_hotbar(mut commands: Commands, assets: Res<InventoryUiAssets>) {
    let Some(slot_texture) = assets.slot_texture.clone() else {
        warn!("Inventory slot texture is not loaded");
        return;
    };

    commands
        .spawn((
            InventoryHotbar,
            Pickable::IGNORE,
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
                        SlotCategory::default(),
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
                    })
                    .observe(on_hotbar_slot_click);
            }
        });
}

fn on_hotbar_slot_click(
    click: On<PointerClick>,
    slots: Query<&InventorySlot>,
    menus: Query<(Entity, &HotbarMenu)>,
    assets: Res<InventoryUiAssets>,
    mut commands: Commands,
) {
    if slots.get(click.entity).is_err() {
        return;
    }

    let host = click.entity;
    let existing = menus.iter().find(|(_, menu)| menu.host == host).map(|(e, _)| e);
    for (entity, menu) in &menus {
        if menu.host != host {
            commands.entity(entity).try_despawn();
        }
    }

    if let Some(existing) = existing {
        commands.entity(existing).try_despawn();
        return;
    }

    let Some(slot_texture) = assets.slot_texture.clone() else {
        warn!("Inventory slot texture is not loaded");
        return;
    };

    commands.entity(host).with_children(|parent| {
        parent
            .spawn((
                HotbarMenu { host },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(SLOT_SIZE),
                    top: Val::Px(0.0),
                    width: Val::Px(SLOT_SIZE),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|menu| {
                for (index, category) in Category::ALL.into_iter().enumerate() {
                    let Some(icon_texture) = assets.category_icon(category) else {
                        warn!("Category icon texture is not loaded");
                        continue;
                    };
                    let (delay, duration, slide_x, slide_y) = if index == 0 {
                        (0.0, MENU_FIRST_SLOT_DURATION, -SLOT_SIZE, 0.0)
                    } else {
                        (
                            MENU_FIRST_SLOT_DURATION
                                + (index - 1) as f32 * MENU_SLOT_APPEAR_DELAY,
                            MENU_SLOT_APPEAR_DURATION,
                            0.0,
                            -(index as f32 * SLOT_SIZE),
                        )
                    };

                    menu.spawn((
                        HotbarMenuSlot { host, category },
                        ImageNode {
                            image: slot_texture.clone(),
                            color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                        Node {
                            position_type: PositionType::Relative,
                            left: Val::Px(slide_x),
                            top: Val::Px(slide_y),
                            width: Val::Px(SLOT_SIZE),
                            height: Val::Px(SLOT_SIZE),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        MenuSlotAppear {
                            elapsed: 0.0,
                            delay,
                            duration,
                            slide_x,
                            slide_y,
                        },
                    ))
                    .with_children(|slot| {
                        slot.spawn((
                            MenuSlotIcon,
                            ImageNode {
                                image: icon_texture,
                                color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                                image_mode: NodeImageMode::Stretch,
                                ..default()
                            },
                            Node {
                                width: Val::Px(SLOT_SIZE * 0.75),
                                height: Val::Px(SLOT_SIZE * 0.75),
                                ..default()
                            },
                        ));
                    })
                    .observe(on_menu_slot_click);
                }
            });
    });
}

fn on_menu_slot_click(
    mut click: On<PointerClick>,
    menu_slots: Query<&HotbarMenuSlot>,
    menus: Query<(Entity, &HotbarMenu)>,
    mut commands: Commands,
) {
    let Ok(menu_slot) = menu_slots.get(click.entity) else {
        return;
    };
    click.propagate(false);

    commands
        .entity(menu_slot.host)
        .insert(SlotCategory(Some(menu_slot.category)));

    for (entity, menu) in &menus {
        if menu.host == menu_slot.host {
            commands.entity(entity).try_despawn();
        }
    }
}

pub(super) fn close_menus_on_click_outside(
    click: On<PointerClick>,
    slots: Query<(), With<InventorySlot>>,
    parents: Query<&ChildOf>,
    menus: Query<Entity, With<HotbarMenu>>,
    mut commands: Commands,
) {
    let target = click.original_event_target();
    if click.entity != target || is_within_inventory_slot(target, &slots, &parents) {
        return;
    }

    for entity in &menus {
        commands.entity(entity).try_despawn();
    }
}

fn is_within_inventory_slot(
    mut entity: Entity,
    slots: &Query<(), With<InventorySlot>>,
    parents: &Query<&ChildOf>,
) -> bool {
    loop {
        if slots.contains(entity) {
            return true;
        }
        let Ok(child_of) = parents.get(entity) else {
            return false;
        };
        entity = child_of.parent();
    }
}

pub(super) fn animate_menu_slots(
    time: Res<Time>,
    mut commands: Commands,
    mut slots: Query<
        (Entity, &mut MenuSlotAppear, &mut Node, &mut ImageNode, &Children),
        Without<MenuSlotIcon>,
    >,
    mut icons: Query<&mut ImageNode, (With<MenuSlotIcon>, Without<MenuSlotAppear>)>,
) {
    for (entity, mut appear, mut node, mut image, children) in &mut slots {
        appear.elapsed += time.delta_secs();
        let progress = ((appear.elapsed - appear.delay) / appear.duration).clamp(0.0, 1.0);
        let eased = EaseFunction::CubicOut.sample_clamped(progress);

        node.left = Val::Px(appear.slide_x * (1.0 - eased));
        node.top = Val::Px(appear.slide_y * (1.0 - eased));
        image.color = image.color.with_alpha(eased);
        for child in children.iter() {
            if let Ok(mut icon) = icons.get_mut(child) {
                icon.color = icon.color.with_alpha(eased);
            }
        }

        if progress >= 1.0 {
            commands.entity(entity).remove::<MenuSlotAppear>();
        }
    }
}
