use std::fs;
use std::fs::File;
use std::path::PathBuf;
use bevy::app::OnAppExitSystems;
use bevy::log::tracing_subscriber::fmt::MakeWriter;
use bevy::prelude::*;
use directories::ProjectDirs;
use ron::Options;
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};

pub struct SettingsPlugin;

#[derive(Resource, Default, Clone, Debug, Serialize, Deserialize)]
pub struct GameSettings {
    vsync: bool,
}

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_settings);
        app.add_systems(Last, save_settings
                .in_set(OnAppExitSystems)
                .run_if(on_message::<AppExit>),
        );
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
fn save_settings(
    settings: Option<Res<GameSettings>>
) {
    let Some(settings) = settings else {
        return;
    };
    let Some(path) = settings_path() else {
        return;
    };

    let Some(parent) = path.parent() else {
        warn!("Parent directory does not exist.");
        return;
    };
    if !fs::exists(parent).unwrap_or(false) {
        if let Err(err) = fs::create_dir_all(parent) {
            warn!("Trying to save settings. Unable to create settings directory: {}", err);
            return;
        };
    }
    let file = File::create(path);
    match file {
        Ok(file) => {
            if let Err(err) = Options::default().to_io_writer_pretty(file.make_writer(), &*settings, PrettyConfig::default()) {
                warn!("Failed to save settings. Error: {}", err);
            }
        }
        Err(err) => {
            warn!("Failed to create settings file: {}", err);
        }
    }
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