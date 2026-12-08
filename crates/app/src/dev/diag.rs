//! `MINESWEPT_DIAG=1`: logs frame rate and frame time about once a second,
//! window focus changes, and the delay from each click to its first visible
//! change.

use bevy::diagnostic::{FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::window::WindowFocused;

use crate::ClickLatency;

pub fn plugin(app: &mut App) {
    if std::env::var_os("MINESWEPT_DIAG").is_none() {
        return;
    }
    app.add_plugins((
        FrameTimeDiagnosticsPlugin::default(),
        LogDiagnosticsPlugin::default(),
    ))
    .add_systems(Update, log_focus)
    .add_systems(PostUpdate, log_latency);
}

fn log_focus(mut focus: MessageReader<WindowFocused>) {
    for change in focus.read() {
        info!("window focused: {}", change.focused);
    }
}

fn log_latency(mut latency: ResMut<ClickLatency>) {
    if let Some((time, frames)) = latency.measured.take() {
        info!(
            "click latency: {:.1} ms, {frames} frame(s)",
            time.as_secs_f64() * 1000.0
        );
    }
}
