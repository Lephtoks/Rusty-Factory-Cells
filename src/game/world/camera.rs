use bevy::app::{App, Plugin};
use bevy::input::mouse::{MouseScrollPixelsPerLine, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

const ZOOM_PER_LINE: f32 = 0.2;
const MIN_SCALE: f32 = 0.05;
const MAX_SCALE: f32 = 2.0;
const ZOOM_TWEEN_SECS: f32 = 0.3;

#[derive(Component)]
pub struct MainCamera;

pub struct CameraMovementPlugin;

impl Plugin for CameraMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, camera_movement);
    }
}
#[derive(Component)]
struct CameraZoomTween {
    from_scale: f32,
    to_scale: f32,
    elapsed: f32,
}

fn camera_movement(
    time: Res<Time>,
    mut wheel: MessageReader<MouseWheel>,
    pixels_per_line: Res<MouseScrollPixelsPerLine>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(Entity, &Camera, &GlobalTransform, &mut Projection, &mut Transform, Option<&mut CameraZoomTween>), With<MainCamera>>,
    mut commands: Commands,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let cursor = window.cursor_position();

    let scroll: f32 = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / *pixels_per_line,
        })
        .sum();

    for (entity, camera, global_transform, mut projection, mut transform, mut tween) in &mut cameras
    {
        let Projection::Orthographic(ortho) = &mut *projection else {
            continue;
        };

        let cursor = cursor.filter(|cursor| {
            camera
                .logical_viewport_rect()
                .is_some_and(|viewport| viewport.contains(*cursor))
        });

        if scroll != 0.0 && cursor.is_some() {
            // Tween modification
            let current_target = tween
                .as_ref()
                .filter(|tween| tween.elapsed < ZOOM_TWEEN_SECS)
                .map_or(ortho.scale, |tween| tween.to_scale);
            let target_scale = (current_target * (-scroll * ZOOM_PER_LINE).exp()).clamp(MIN_SCALE, MAX_SCALE);
            let retargeted = CameraZoomTween {
                from_scale: ortho.scale,
                to_scale: target_scale,
                elapsed: 0.0,
            };

            match tween.as_deref_mut() {
                Some(tween) => *tween = retargeted,
                None => {
                    commands.entity(entity).insert(retargeted);
                }
            }
        }

        // Tween processing

        let Some(tween) = tween.as_deref_mut() else {
            continue;
        };
        if tween.elapsed >= ZOOM_TWEEN_SECS {
            continue;
        }

        tween.elapsed = (tween.elapsed + time.delta_secs()).min(ZOOM_TWEEN_SECS);
        let progress = tween.elapsed / ZOOM_TWEEN_SECS;
        let new_scale = tween.from_scale.lerp(
            tween.to_scale,
            EaseFunction::CubicOut.sample_clamped(progress),
        );

        if let Some(cursor) = cursor && let Ok(world_under_cursor) = camera.viewport_to_world_2d(global_transform, cursor)
        {
            let camera_position = transform.translation.truncate();
            let ratio = new_scale / ortho.scale;
            transform.translation += (world_under_cursor - camera_position).extend(0.0) * (1.0 - ratio);
        }

        ortho.scale = new_scale;
    }
}