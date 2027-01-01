use agentic_core::hot_bookmarks::{BookmarkEdit, HotBookmarkData};
use agentic_core::ui_text::{Locale, active_locale};
use serde_json::json;
use tauri::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, Window, Wry};

use crate::agent_host::ops_bookmarks::{apply_edit, categories, show_manager};
use crate::state::AppState;
use crate::window::{MAIN_WINDOW, TAB_STRIP_LABEL};

const HOT_BOOKMARKS_LABEL: &str = "Hot Bookmarks";
const EMPTY_LABEL: &str = "No categories yet";
const MANAGE_LABEL: &str = "Manage Hot Bookmarks…";
const RENAME_ID_PREFIX: &str = "tab-rename:";
const RESET_NAME_ID_PREFIX: &str = "tab-reset-name:";
const ADD_ID_PREFIX: &str = "hotbm-add:";
const MANAGE_ID: &str = "hotbm-manage";
const EMPTY_ID: &str = "hotbm-empty";
const ID_SEPARATOR: char = ':';
const NO_ACCELERATOR: Option<&str> = None;
const TAB_RENAME_EVENT: &str = "tabRenameRequest";

fn rename_labels() -> (&'static str, &'static str) {
    match active_locale() {
        Locale::Indonesian => ("Ubah nama tab…", "Reset nama tab"),
        Locale::Chinese => ("重命名标签页…", "重置标签页名称"),
        Locale::Japanese => ("タブ名を変更…", "タブ名をリセット"),
        Locale::Korean => ("탭 이름 바꾸기…", "탭 이름 초기화"),
        Locale::Spanish => ("Renombrar pestaña…", "Restablecer nombre"),
        Locale::French => ("Renommer l'onglet…", "Réinitialiser le nom"),
        Locale::German => ("Tab umbenennen…", "Tab-Namen zurücksetzen"),
        Locale::Portuguese => ("Renomear guia…", "Redefinir nome"),
        Locale::Arabic => ("إعادة تسمية التبويب…", "إعادة ضبط الاسم"),
        Locale::English => ("Rename tab…", "Reset tab name"),
    }
}

pub fn show_tab_menu(app: &AppHandle, tab_id: u64) -> tauri::Result<()> {
    let window = app
        .get_window(MAIN_WINDOW)
        .ok_or(tauri::Error::WindowNotFound)?;
    let (rename_label, reset_label) = rename_labels();
    let has_custom = app
        .state::<AppState>()
        .registry()
        .tabs()
        .iter()
        .find(|t| t.id == tab_id)
        .and_then(|t| t.custom_title.as_deref())
        .is_some();
    let rename = MenuItem::with_id(
        app,
        format!("{RENAME_ID_PREFIX}{tab_id}"),
        rename_label,
        true,
        NO_ACCELERATOR,
    )?;
    let reset = MenuItem::with_id(
        app,
        format!("{RESET_NAME_ID_PREFIX}{tab_id}"),
        reset_label,
        has_custom,
        NO_ACCELERATOR,
    )?;
    let sep = PredefinedMenuItem::separator(app)?;
    let hot = hot_bookmarks_submenu(app, tab_id, &categories(app))?;
    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&rename];
    if has_custom {
        items.push(&reset);
    }
    items.push(&sep);
    items.push(&hot);
    let menu = Menu::with_items(app, &items)?;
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
    if let Some(raw) = id.strip_prefix(RENAME_ID_PREFIX) {
        if let Ok(tab_id) = raw.parse::<u64>() {
            let _ = app.emit_to(TAB_STRIP_LABEL, TAB_RENAME_EVENT, json!({ "id": tab_id }));
        }
        return;
    }
    if let Some(raw) = id.strip_prefix(RESET_NAME_ID_PREFIX) {
        if let Ok(tab_id) = raw.parse::<u64>() {
            let _ = super::rename_tab(app, tab_id, None);
        }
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
    let title = tab.custom_title.unwrap_or(tab.title);
    apply_edit(
        app,
        &BookmarkEdit::AddItem {
            category: category.to_string(),
            url: tab.url,
            title,
        },
    );
}
