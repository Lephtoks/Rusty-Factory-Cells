//! Reusable rectangular outlines for 2D entities.

use bevy::prelude::*;

const OUTLINE_EDGE_Z: f32 = 0.1;

pub struct RectOutlinePlugin;

impl Plugin for RectOutlinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync_rect_outlines);
    }
}

/// Rectangular outline drawn around an entity's local origin using four thin sprites.
///
/// Add this component to any entity with a `Transform`. The plugin automatically
/// creates the edge sprites as children and keeps them in sync when `size`,
/// `color`, or `thickness` changes.
///
/// ```ignore
/// commands.spawn((
///     RectOutline::new(Vec2::new(96.0, 64.0), Color::srgb(1.0, 0.0, 0.0), 2.0),
///     Transform::default(),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug)]
pub struct RectOutline {
    /// Full width and height of the outlined rectangle in local units.
    pub size: Vec2,
    /// Outline color.
    pub color: Color,
    /// Outline thickness in local units.
    pub thickness: f32,
}

impl RectOutline {
    pub fn new(size: Vec2, color: impl Into<Color>, thickness: f32) -> Self {
        Self {
            size,
            color: color.into(),
            thickness,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum RectOutlineEdge {
    Top,
    Bottom,
    Left,
    Right,
}

impl RectOutlineEdge {
    const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    /// Returns the edge sprite size and its local translation for the given outline.
    fn layout(self, outline: &RectOutline) -> (Vec2, Vec2) {
        let size = outline.size.max(Vec2::ZERO);
        let thickness = outline.thickness.max(0.0).min(size.x).min(size.y);

        match self {
            Self::Top => (
                Vec2::new(size.x, thickness),
                Vec2::new(0.0, size.y / 2.0 - thickness / 2.0),
            ),
            Self::Bottom => (
                Vec2::new(size.x, thickness),
                Vec2::new(0.0, -size.y / 2.0 + thickness / 2.0),
            ),
            Self::Left => (
                Vec2::new(thickness, size.y),
                Vec2::new(-size.x / 2.0 + thickness / 2.0, 0.0),
            ),
            Self::Right => (
                Vec2::new(thickness, size.y),
                Vec2::new(size.x / 2.0 - thickness / 2.0, 0.0),
            ),
        }
    }

    fn bundle(self, outline: &RectOutline) -> impl Bundle {
        let (size, position) = self.layout(outline);
        (
            self,
            Sprite::from_color(outline.color, size),
            Transform::from_xyz(position.x, position.y, OUTLINE_EDGE_Z),
            Pickable::IGNORE,
        )
    }
}

fn sync_rect_outlines(
    mut commands: Commands,
    outlines: Query<
        (Entity, &RectOutline, Option<&Children>),
        Or<(Added<RectOutline>, Changed<RectOutline>)>,
    >,
    mut edges: Query<(&RectOutlineEdge, &mut Sprite, &mut Transform)>,
) {
    for (entity, outline, children) in &outlines {
        let mut present = [false; 4];

        if let Some(children) = children {
            for &child in children {
                let Ok((edge, mut sprite, mut transform)) = edges.get_mut(child) else {
                    continue;
                };
                let (size, position) = edge.layout(outline);
                sprite.color = outline.color;
                sprite.custom_size = Some(size);
                transform.translation = Vec3::new(position.x, position.y, OUTLINE_EDGE_Z);
                let index = RectOutlineEdge::ALL
                    .iter()
                    .position(|side| *side == *edge)
                    .unwrap();
                present[index] = true;
            }
        }

        for (index, edge) in RectOutlineEdge::ALL.into_iter().enumerate() {
            if present[index] {
                continue;
            }
            let child = commands.spawn(edge.bundle(outline)).id();
            commands.entity(entity).add_child(child);
        }
    }
}
