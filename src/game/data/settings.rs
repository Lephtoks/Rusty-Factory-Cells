use std::fs;
use std::path::PathBuf;
use bevy::ecs::error::info;
use bevy::platform::dirs;
use bevy::prelude::*;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

pub struct SettingsPlugin;

#[derive(Resource, Default, Clone, Debug, Serialize, Deserialize)]
pub struct GameSettings {
    vsync: bool,
}

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_settings);
    }
}
fn settings_path() -> Option<PathBuf> {
    ProjectDirs::from("ru", "Lephtoks", "FactoryCells").map(|pd| pd.data_dir().join("settings.ron"))
}
fn load_settings(
    mut commands: Commands,
) {
    let settings = create_settings();
    info!("{:?}", settings);
    commands.insert_resource(settings);
}
fn create_settings() -> GameSettings {
    if let Some(path) = settings_path() {
        let Some(parent) = path.parent() else {
            warn!("Parent directory does not exist. Settings set to default");
            return default_settings();
        };
        if !fs::exists(parent).unwrap_or(false) {
            if let Err(err) = fs::create_dir_all(parent) {
                warn!("Error: {}", err);
                warn!("Settings set to default.");
                return default_settings();
            };
        }
        info!("Created dirs at {:?}", parent);
        if fs::exists(&path).unwrap_or(false) {
            let Ok(str) = fs::read_to_string(&path) else {
                warn!("Unable to read the settings file. Set to default");
                return default_settings();
            };
            let Ok(parsed) = ron::de::from_str::<GameSettings>(&str) else {
                warn!("Unable to parse the settings file. Set to default");
                return default_settings();
            };
            info!("{}", parsed.vsync);
            return parsed;
        }
    }
    default_settings()
}
fn default_settings() -> GameSettings {
    info!("Creating default settings...");
    Default::default()
}