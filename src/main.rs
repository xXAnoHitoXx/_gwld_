mod ui;
mod initialize;

use std::{ fs::{self}, path::{PathBuf}, str::FromStr};
use bevy::prelude::*;
use dirs::{config_local_dir};
use serde::{Deserialize, Serialize};

use crate::ui::GwldUI;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(Gwld)
        .run();
}

struct Gwld;

#[derive(Serialize, Deserialize, Debug)]
struct GwldCfg {
    home: String
}

#[derive(Resource, Debug, Clone, PartialEq, Eq, Hash)]
enum AppState {
    Uninitialized,
    Ready{
        app_path: PathBuf,
    },
}

impl Default for AppState {
    fn default() -> Self {
        let home_path = Gwld::get_gwld_home_path();
        let Some(home_path) = (match home_path {
            Ok(path) => path,
            Err(e) => {
                error!(e);
                panic!();
            },
        }) else {
            return Self::Uninitialized;
        };

        Self::Ready { app_path: home_path }
    }
}

impl Gwld {
    fn get_gwld_home_path() -> Result<Option<PathBuf>, &'static str> {
        let cfg_dir = config_local_dir();

        let mut cfg_dir = match cfg_dir {
            Some(dir) => dir,
            None => return Err("unsupported system"),
        };

        cfg_dir.push("gwld/config.toml");

        let config_data = fs::read_to_string(cfg_dir.as_path());
        let config_data = match config_data {
            Ok(data) => toml::from_str::<GwldCfg>(&data),
            Err(_) => return Ok(None),
        };

        let config_data: GwldCfg = match config_data {
            Ok(config) => config,
            Err(_) => return Ok(None),
        };

        let home_path = PathBuf::from_str(&(config_data.home));

        match home_path {
            Ok(path) => Ok(Some(path)),
            Err(_) => Ok(None),
        }
    }
}

impl Plugin for Gwld {
    fn build(&self, app: &mut App) {
        app.add_plugins(GwldUI)
            .init_resource::<AppState>();
    }
}

