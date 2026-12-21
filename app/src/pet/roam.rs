use std::time::Duration;

use agentic_core::pet::SizeMode;
use agentic_core::pet::placement::{Point, home_to_point};
use agentic_core::pet::wander::{WANDER_RADIUS_PX, roll_target, step_toward};
use tauri::{AppHandle, Emitter, Manager};

use super::geometry::{scaled_distance, scaled_extent};
use super::host::{PetHost, PetRuntime};
use super::motion::{current_point, frame_of, place};
use super::window::PET_LABEL;

const ROAM_TICK: Duration = Duration::from_millis(60);
const ROAM_STEP_PX: f64 = 2.0;
const RETARGET_TICKS: u32 = 100;
const FLIP_EVENT: &str = "petFlip";

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(ROAM_TICK);
        loop {
            interval.tick().await;
            step(&app);
        }
    });
}

fn can_roam(runtime: &PetRuntime) -> bool {
    let compact = matches!(runtime.mode, SizeMode::Idle | SizeMode::Mini);
    runtime.prefs.roam
        && runtime.visible
        && compact
        && !runtime.state.sleeping
        && runtime.drag_origin.is_none()
}

fn step(app: &AppHandle) {
    let Some(window) = app.get_webview_window(PET_LABEL) else {
        return;
    };
    let host = app.state::<PetHost>();
    if !can_roam(&host.lock()) {
        return;
    }
    let (Some(frame), Some(position)) = (frame_of(&window), current_point(&window)) else {
        return;
    };
    let size_of = |mode: SizeMode| scaled_extent(mode.extent(), frame.scale);
    let mut runtime = host.lock();
    if !can_roam(&runtime) {
        return;
    }
    let size = size_of(runtime.mode);
    let Some(target) = runtime.wander_target else {
        pick_target(&mut runtime, frame.area, size);
        return;
    };
    let step_px = scaled_distance(ROAM_STEP_PX, frame.scale);
    let next = step_toward(position, target, step_px);
    if next == target {
        runtime.wander_target = None;
    }
    place(&window, next);
    announce_facing(app, &mut runtime, target.x < position.x);
}

fn pick_target(
    runtime: &mut PetRuntime,
    area: agentic_core::pet::placement::WorkArea,
    size: agentic_core::pet::placement::Extent,
) {
    runtime.idle_ticks += 1;
    if runtime.idle_ticks < RETARGET_TICKS {
        return;
    }
    runtime.idle_ticks = 0;
    let home: Point = home_to_point(runtime.prefs.home, area, size);
    let (seed, target) = roll_target(runtime.wander_seed, home, area, size, WANDER_RADIUS_PX);
    runtime.wander_seed = seed;
    runtime.wander_target = Some(target);
}

fn announce_facing(app: &AppHandle, runtime: &mut PetRuntime, facing_left: bool) {
    if runtime.facing_left == facing_left {
        return;
    }
    runtime.facing_left = facing_left;
    let _ = app.emit_to(PET_LABEL, FLIP_EVENT, facing_left);
}
