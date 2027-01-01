const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const tabsEl = document.getElementById('tabs');
const THEME_KEY = 'mochiagent.theme';
const UNTITLED = 'New tab';
const CLOSE_LABEL = 'Close tab';
const CLOSE_ICON = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>';

const KNOWN_THEMES = ['light', 'dark', 'gundam', 'midnight', 'nord', 'sakura', 'emerald'];

function applyTabTheme(theme) {
  const mode = KNOWN_THEMES.includes(theme) ? theme : 'system';
  if (mode === 'system') delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = mode;
  try { localStorage.setItem(THEME_KEY, mode); } catch { return; }
}

function tabButton(tab, activeId) {
  const el = document.createElement('div');
  el.className = tab.id === activeId ? 'tab active' : 'tab';
  el.title = [tab.title, tab.group, tab.url].filter(Boolean).join('\n');
  if (tab.color) {
    el.classList.add('grouped');
    el.style.setProperty('--group-color', tab.color);
  }
  const title = document.createElement('span');
  title.className = 'title';
  title.textContent = tab.tidyTitle || tab.title || tab.url || UNTITLED;
  const close = document.createElement('button');
  close.className = 'close';
  close.type = 'button';
  close.title = CLOSE_LABEL;
  close.setAttribute('aria-label', CLOSE_LABEL);
  close.innerHTML = CLOSE_ICON;
  close.addEventListener('click', (event) => {
    event.stopPropagation();
    invoke('tab_close', { id: tab.id });
  });
  el.append(title, close);
  el.addEventListener('click', () => invoke('tab_select', { id: tab.id }));
  el.addEventListener('contextmenu', (event) => {
    event.preventDefault();
    invoke('tab_menu', { id: tab.id });
  });
  return el;
}

function render(session) {
  const tabs = session.tabs || [];
  tabsEl.replaceChildren(...tabs.map((tab) => tabButton(tab, session.active)));
}

try { applyTabTheme(localStorage.getItem(THEME_KEY) || 'system'); } catch { applyTabTheme('system'); }
document.getElementById('new-tab').addEventListener('click', () => invoke('tab_new', {}));
listen('tabsChanged', (event) => render(event.payload));
listen('themeChanged', (event) => applyTabTheme(event.payload?.theme));
invoke('tab_list').then(render);
