use bevy::prelude::*;
use crate::game::world::outline::RectOutline;

type SelectionSettings = (Color, Color, f32);
//                       Fill    Outline Outline
pub const RED_SELECTION: &SelectionSettings = &(
    Color::srgba(1.0, 0.15, 0.15, 0.25),
    Color::srgb(1.0, 0.12, 0.12),
    2.0
);
const SELECTION_Z: f32 = 2.0;

#[derive(Resource, Default)]
pub struct CellSelection {
    drag_start_world: Option<Vec2>,
    zone: Option<SelectionZone>,
}

impl CellSelection {
    pub fn drag_start_world(&self) -> Option<Vec2> {
        self.drag_start_world
    }

    pub fn begin_drag(&mut self, commands: &mut Commands, world_pos: Vec2) {
        self.clear(commands);
        self.drag_start_world = Some(world_pos);
    }

    pub fn show_zone(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        zones: &mut Query<(&mut Sprite, &mut Transform, &mut RectOutline)>,
        local_rect: Rect,
        settings: &'static SelectionSettings
    ) {
        if let Some(zone) = self.zone && zone.update(zones, local_rect) {
            return;
        }

        self.zone = Some(SelectionZone::spawn(commands, parent, local_rect, settings));
    }

    pub fn clear(&mut self, commands: &mut Commands) {
        self.drag_start_world = None;
        if let Some(zone) = self.zone.take() {
            zone.despawn(commands);
        }
    }
    pub fn get_entity(&self) -> Option<Entity> {
        self.zone.map(|a| a.0)
    }
}

#[derive(Clone, Copy, Debug)]
struct SelectionZone(
    Entity,
    &'static SelectionSettings,
);

impl SelectionZone {
    fn spawn(commands: &mut Commands, parent: Entity, rect: Rect, settings: &'static SelectionSettings) -> Self {
        let center = rect.center();
        let size = rect.size();
        let entity = commands
            .spawn((
                Sprite::from_color(settings.0, size),
                RectOutline::new(size, settings.1, settings.2),
                Transform::from_xyz(center.x, center.y, SELECTION_Z),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(entity);
        Self(entity, settings)
    }

    fn update(&self, zones: &mut Query<(&mut Sprite, &mut Transform, &mut RectOutline)>, rect: Rect) -> bool {
        let Ok((mut sprite, mut transform, mut outline)) = zones.get_mut(self.0) else {
            return false;
        };

        let center = rect.center();
        let size = rect.size();
        sprite.custom_size = Some(size);
        transform.translation = center.extend(SELECTION_Z);
        *outline = RectOutline::new(size, self.1.1, self.1.2);
        true
    }

    fn despawn(self, commands: &mut Commands) {
        commands.entity(self.0).try_despawn();
    }
}
