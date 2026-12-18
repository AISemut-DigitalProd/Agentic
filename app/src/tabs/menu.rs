use agentic_core::hot_bookmarks::{BookmarkEdit, HotBookmarkData};
use tauri::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, Window, Wry};

use crate::agent_host::ops_bookmarks::{apply_edit, categories, show_manager};
use crate::state::AppState;
use crate::window::MAIN_WINDOW;

const HOT_BOOKMARKS_LABEL: &str = "Hot Bookmarks";
const EMPTY_LABEL: &str = "No categories yet";
const MANAGE_LABEL: &str = "Manage Hot Bookmarks…";
const ADD_ID_PREFIX: &str = "hotbm-add:";
const MANAGE_ID: &str = "hotbm-manage";
const EMPTY_ID: &str = "hotbm-empty";
const ID_SEPARATOR: char = ':';
const NO_ACCELERATOR: Option<&str> = None;

pub fn show_tab_menu(app: &AppHandle, tab_id: u64) -> tauri::Result<()> {
    let window = app
        .get_window(MAIN_WINDOW)
        .ok_or(tauri::Error::WindowNotFound)?;
    let hot = hot_bookmarks_submenu(app, tab_id, &categories(app))?;
    let menu = Menu::with_items(app, &[&hot])?;
    window.on_menu_event(on_menu_event);
    window.popup_menu(&menu)
}

fn hot_bookmarks_submenu(
    app: &AppHandle,
    tab_id: u64,
    data: &HotBookmarkData,
) -> tauri::Result<Submenu<Wry>> {
    let mut entries: Vec<MenuItem<Wry>> = data
        .categories
        .iter()
        .map(|category| {
            let id = format!("{ADD_ID_PREFIX}{tab_id}{ID_SEPARATOR}{}", category.id);
            MenuItem::with_id(app, id, &category.name, true, NO_ACCELERATOR)
        })
        .collect::<tauri::Result<_>>()?;
    if entries.is_empty() {
        entries.push(MenuItem::with_id(
            app,
            EMPTY_ID,
            EMPTY_LABEL,
            false,
            NO_ACCELERATOR,
        )?);
    }
    let separator = PredefinedMenuItem::separator(app)?;
    let manage = MenuItem::with_id(app, MANAGE_ID, MANAGE_LABEL, true, NO_ACCELERATOR)?;
    let mut items: Vec<&dyn IsMenuItem<Wry>> = entries
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    items.push(&separator);
    items.push(&manage);
    Submenu::with_items(app, HOT_BOOKMARKS_LABEL, true, &items)
}

fn on_menu_event(window: &Window, event: MenuEvent) {
    let app = window.app_handle();
    let id = event.id().as_ref();
    if id == MANAGE_ID {
        show_manager(app);
        return;
    }
    let Some((tab_id, category)) = id
        .strip_prefix(ADD_ID_PREFIX)
        .and_then(|rest| rest.split_once(ID_SEPARATOR))
    else {
        return;
    };
    if let Ok(tab_id) = tab_id.parse() {
        add_tab_to_category(app, tab_id, category);
    }
}

fn add_tab_to_category(app: &AppHandle, tab_id: u64, category: &str) {
    let tab = app
        .state::<AppState>()
        .registry()
        .tabs()
        .iter()
        .find(|tab| tab.id == tab_id)
        .cloned();
    let Some(tab) = tab else {
        return;
    };
    apply_edit(
        app,
        &BookmarkEdit::AddItem {
            category: category.to_string(),
            url: tab.url,
            title: tab.title,
        },
    );
}
