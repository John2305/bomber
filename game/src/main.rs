#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use bevy::{
    prelude::*,
    window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode},
};
use bomber_game::{DisplayPlugin, session::Session};
use std::{num::NonZeroU32, path::PathBuf};
mod meter;

fn mode(fullscreen: bool) -> WindowMode {
    if fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}
/// Follow the settings, and leave when asked to.
fn window(
    s: Res<Session>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    if s.quit {
        exit.write(AppExit::Success);
    }
    for mut w in &mut windows {
        if w.title != s.language["title"] {
            w.title.clone_from(&s.language["title"])
        }
        let wanted = mode(s.settings.fullscreen);
        if w.mode != wanted {
            w.mode = wanted;
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let file = args
        .windows(2)
        .find(|a| a[0] == "--replay")
        .map(|v| PathBuf::from(&v[1]));
    let mut state = Session::new(file.as_deref());
    if file.is_none()
        && let Some(pair) = args.windows(2).find(|a| a[0] == "--map")
    {
        let id = pair[1].to_string_lossy();
        if let Err(e) = state.select_map(&id, args.iter().any(|a| a == "--wide")) {
            bomber_protocol::report(&e);
            state.error = Some("error");
        }
    }
    let timing = args.iter().any(|a| a == "--frame-times");
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: state.language["title"].clone(),
                resolution: (1280, 720).into(),
                mode: mode(state.settings.fullscreen),
                present_mode: PresentMode::AutoVsync,
                desired_maximum_frame_latency: NonZeroU32::new(1),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(state)
        .add_plugins(DisplayPlugin)
        .insert_resource(meter::Meter::new(timing))
        .add_systems(Last, (window, meter::record))
        .run();
}
