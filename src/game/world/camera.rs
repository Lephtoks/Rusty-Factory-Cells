use bevy::app::{App, Plugin};
use bevy::prelude::*;

pub struct CameraMovementPlugin;

impl Plugin for CameraMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, camera_movement);
    }
}

fn camera_movement() {

}