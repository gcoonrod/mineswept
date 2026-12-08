//! Caps the frame rate when vsync is off (`MINESWEPT_FPS_CAP`, default 120),
//! so a no-vsync run does not spin at thousands of frames per second.
//!
//! Native only: browsers pace frames themselves. A sleep at the end of each
//! frame overshoots by the OS sleep granularity, which is fine for a
//! developer tool.

use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::window::PresentMode;

const DEFAULT_CAP: u32 = 120;

/// The shortest time a frame may take.
#[derive(Resource)]
struct FrameBudget(Duration);

pub fn plugin(app: &mut App, present_mode: PresentMode) {
    if waits_for_vsync(present_mode) {
        return;
    }
    let cap = match std::env::var("MINESWEPT_FPS_CAP") {
        Err(_) => DEFAULT_CAP,
        Ok(value) => parse_cap(&value).unwrap_or_else(|| {
            warn!("MINESWEPT_FPS_CAP={value:?} is not a positive number; using {DEFAULT_CAP}");
            DEFAULT_CAP
        }),
    };
    info!("frame rate capped at {cap} fps");
    app.insert_resource(FrameBudget(Duration::from_secs(1) / cap))
        .add_systems(Last, limit_frame_rate);
}

/// Whether presenting in this mode already blocks on the display refresh.
fn waits_for_vsync(mode: PresentMode) -> bool {
    matches!(
        mode,
        PresentMode::AutoVsync | PresentMode::Fifo | PresentMode::FifoRelaxed
    )
}

fn parse_cap(value: &str) -> Option<u32> {
    value.trim().parse().ok().filter(|&cap| cap > 0)
}

/// Sleeps until the next frame's slot. Slots are a fixed cadence, so sleep
/// overshoot does not accumulate; after a slow frame the cadence restarts.
fn limit_frame_rate(budget: Res<FrameBudget>, mut next_frame: Local<Option<Instant>>) {
    let now = Instant::now();
    let slot = match *next_frame {
        Some(slot) if slot > now => {
            std::thread::sleep(slot - now);
            slot
        }
        _ => now,
    };
    *next_frame = Some(slot + budget.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_non_vsync_modes_are_capped() {
        assert!(waits_for_vsync(PresentMode::AutoVsync));
        assert!(waits_for_vsync(PresentMode::Fifo));
        assert!(!waits_for_vsync(PresentMode::AutoNoVsync));
        assert!(!waits_for_vsync(PresentMode::Immediate));
        assert!(!waits_for_vsync(PresentMode::Mailbox));
    }

    #[test]
    fn cap_values() {
        assert_eq!(parse_cap("60"), Some(60));
        assert_eq!(parse_cap("0"), None);
        assert_eq!(parse_cap("fast"), None);
    }
}
