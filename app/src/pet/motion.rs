use agentic_core::pet::SizeMode;
use agentic_core::pet::placement::{Extent, Point, WorkArea, clamp_point, point_to_home};
use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow};

use super::geometry::{anchored_origin, drag_target, scaled_extent, work_area_of};
use super::host::PetHost;

pub struct Frame {
    pub area: WorkArea,
    pub scale: f64,
}

pub fn frame_of(window: &WebviewWindow) -> Option<Frame> {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())?;
    let work_area = monitor.work_area();
    let position = Point {
        x: work_area.position.x,
        y: work_area.position.y,
    };
    let size = Extent {
        width: work_area.size.width,
        height: work_area.size.height,
    };
    Some(Frame {
        area: work_area_of(position, size),
        scale: monitor.scale_factor(),
    })
}

pub fn current_point(window: &WebviewWindow) -> Option<Point> {
    let position = window.outer_position().ok()?;
    Some(Point {
        x: position.x,
        y: position.y,
    })
}

pub fn place(window: &WebviewWindow, point: Point) {
    let _ = window.set_position(PhysicalPosition::new(point.x, point.y));
}

pub fn begin_drag(window: &WebviewWindow, host: &PetHost) {
    let origin = current_point(window);
    host.lock().drag_origin = origin;
}

pub fn drag_to(window: &WebviewWindow, host: &PetHost, dx: f64, dy: f64) {
    let Some(frame) = frame_of(window) else {
        return;
    };
    let (origin, mode) = {
        let runtime = host.lock();
        (runtime.drag_origin, runtime.mode)
    };
    let Some(origin) = origin else {
        return;
    };
    let size = scaled_extent(mode.extent(), frame.scale);
    let target = drag_target(origin, dx, dy, frame.scale);
    place(window, clamp_point(target, frame.area, size));
}

pub fn end_drag(window: &WebviewWindow, host: &PetHost) {
    let frame = frame_of(window);
    let point = current_point(window);
    let mut runtime = host.lock();
    runtime.drag_origin = None;
    runtime.wander_target = None;
    let (Some(frame), Some(point)) = (frame, point) else {
        return;
    };
    let size = scaled_extent(runtime.mode.extent(), frame.scale);
    runtime.prefs.home = point_to_home(point, frame.area, size);
    host.save_prefs(&runtime);
}

pub fn resize(window: &WebviewWindow, host: &PetHost, mode: SizeMode) {
    let Some(frame) = frame_of(window) else {
        return;
    };
    let previous = host.lock().mode;
    let old = scaled_extent(previous.extent(), frame.scale);
    let new = scaled_extent(mode.extent(), frame.scale);
    let origin = current_point(window).unwrap_or_default();
    let _ = window.set_size(PhysicalSize::new(new.width, new.height));
    place(
        window,
        clamp_point(anchored_origin(origin, old, new), frame.area, new),
    );
    let mut runtime = host.lock();
    runtime.mode = mode;
    runtime.wander_target = None;
}
