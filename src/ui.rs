use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::AppState;

pub struct GwldUI;

impl Plugin for GwldUI {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(EguiPlugin::default());
        app.add_systems(EguiPrimaryContextPass, ui_example_system);
        app.add_systems(Startup, spawn_camera);
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn ui_example_system(mut contexts: EguiContexts, app_state: Res<AppState>) {
    let context_mut = contexts.ctx_mut();
    if let Ok(context_mut) = context_mut {
        egui::Window::new("Hello").show(context_mut, |ui| {
            ui.label("world");
        });
    }
}
