use std::sync::Mutex;

use gtk::glib;
use gtk::prelude::*;
use tauri::{LogicalSize, Manager, PhysicalSize, Window};

use crate::state::AppState;

use super::apply_layout;

const UNALLOCATED_EDGE: i32 = 1;

#[derive(Default)]
pub struct ContentRoom(Mutex<Option<LogicalSize<f64>>>);

impl ContentRoom {
    pub fn physical(&self, scale: f64) -> Option<PhysicalSize<u32>> {
        let room = *self.0.lock().ok()?;
        room.map(|room| room.to_physical(scale))
    }

    fn replace(&self, room: LogicalSize<f64>) -> bool {
        let Ok(mut slot) = self.0.lock() else {
            return false;
        };
        let changed = *slot != Some(room);
        *slot = Some(room);
        changed
    }
}

pub fn track_content_room(window: &Window) -> tauri::Result<()> {
    let Some(container) = window.default_vbox()?.children().into_iter().last() else {
        return Ok(());
    };
    let window = window.clone();
    container.connect_size_allocate(move |_, allocation| {
        let Some(room) = allocated_room(allocation) else {
            return;
        };
        if window.state::<ContentRoom>().replace(room) {
            relayout_when_idle(window.clone());
        }
    });
    Ok(())
}

fn allocated_room(allocation: &gtk::Allocation) -> Option<LogicalSize<f64>> {
    let allocated = allocation.width() > UNALLOCATED_EDGE && allocation.height() > UNALLOCATED_EDGE;
    allocated.then(|| LogicalSize::new(allocation.width().into(), allocation.height().into()))
}

fn relayout_when_idle(window: Window) {
    glib::idle_add_local_once(move || {
        let mode = window.state::<AppState>().panel_mode();
        let _ = apply_layout(&window, mode);
    });
}
