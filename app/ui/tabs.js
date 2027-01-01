const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const tabsEl = document.getElementById('tabs');
const addrForm = document.getElementById('addr-form');
const addrInput = document.getElementById('addr-input');
const addrIco = document.getElementById('addr-ico');
const THEME_KEY = 'mochiagent.theme';
const LOCALE_KEY = 'mochiagent.locale';
const BLANK_URL = 'about:blank';
const DEFAULT_BLANK_TITLE = 'New Tab';
const SEARCH_ICON = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/></svg>';
const LOCK_ICON = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>';

const TAB_LABELS = {
  en: { newTab: 'New tab', closeTab: 'Close tab', renameHint: 'Double-click to rename', back: 'Back', forward: 'Forward', reload: 'Reload', home: 'Start page', addrPlaceholder: 'Search or enter URL (@g, @yt, @gh)…', dir: 'ltr' },
  id: { newTab: 'Tab baru', closeTab: 'Tutup tab', renameHint: 'Klik ganda untuk ubah nama', back: 'Kembali', forward: 'Maju', reload: 'Muat ulang', home: 'Halaman awal', addrPlaceholder: 'Cari atau ketik URL (@g, @yt, @gh)…', dir: 'ltr' },
  zh: { newTab: '新标签页', closeTab: '关闭标签页', renameHint: '双击重命名', back: '后退', forward: '前进', reload: '刷新', home: '起始页', addrPlaceholder: '搜索或输入网址 (@g, @yt, @gh)…', dir: 'ltr' },
  ja: { newTab: '新しいタブ', closeTab: 'タブを閉じる', renameHint: 'ダブルクリックで名前変更', back: '戻る', forward: '進む', reload: '再読み込み', home: 'スタートページ', addrPlaceholder: '検索または URL を入力 (@g, @yt, @gh)…', dir: 'ltr' },
  ko: { newTab: '새 탭', closeTab: '탭 닫기', renameHint: '두 번 클릭하여 이름 변경', back: '뒤로', forward: '앞으로', reload: '새로고침', home: '시작 페이지', addrPlaceholder: '검색 또는 URL 입력 (@g, @yt, @gh)…', dir: 'ltr' },
  es: { newTab: 'Nueva pestaña', closeTab: 'Cerrar pestaña', renameHint: 'Doble clic para renombrar', back: 'Atrás', forward: 'Adelante', reload: 'Recargar', home: 'Página inicial', addrPlaceholder: 'Buscar o escribir URL (@g, @yt, @gh)…', dir: 'ltr' },
  fr: { newTab: 'Nouvel onglet', closeTab: "Fermer l'onglet", renameHint: 'Double-cliquer pour renommer', back: 'Précédent', forward: 'Suivant', reload: 'Recharger', home: 'Page de démarrage', addrPlaceholder: 'Rechercher ou saisir une URL (@g, @yt, @gh)…', dir: 'ltr' },
  de: { newTab: 'Neuer Tab', closeTab: 'Tab schließen', renameHint: 'Doppelklick zum Umbenennen', back: 'Zurück', forward: 'Vorwärts', reload: 'Neu laden', home: 'Startseite', addrPlaceholder: 'Suchen oder URL eingeben (@g, @yt, @gh)…', dir: 'ltr' },
  pt: { newTab: 'Nova guia', closeTab: 'Fechar guia', renameHint: 'Clique duplo para renomear', back: 'Voltar', forward: 'Avançar', reload: 'Recarregar', home: 'Página inicial', addrPlaceholder: 'Pesquisar ou digitar URL (@g, @yt, @gh)…', dir: 'ltr' },
  ar: { newTab: 'تبويب جديد', closeTab: 'إغلاق التبويب', renameHint: 'انقر مرتين لإعادة التسمية', back: 'رجوع', forward: 'للأمام', reload: 'إعادة تحميل', home: 'الصفحة الرئيسية', addrPlaceholder: 'ابحث أو أدخل رابطًا (@g, @yt, @gh)…', dir: 'rtl' }
};
let tabLocale = 'en';
let lastSession = { tabs: [], active: null, mode: 'full' };
let editingTabId = null;
let pendingRender = false;
const CLOSE_ICON = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>';

const KNOWN_THEMES = ['light', 'dark', 'gundam', 'midnight', 'nord', 'sakura', 'emerald'];

function tabStrings() {
  return TAB_LABELS[tabLocale] || TAB_LABELS.en;
}

function isInternalBlankUrl(url) {
  const lower = String(url || '').trim().toLowerCase();
  return !lower || lower === BLANK_URL || lower.endsWith('/newtab.html');
}

function isDefaultBlankTab(tab) {
  return !tab.customTitle && isInternalBlankUrl(tab.url) && (!tab.title || tab.title === DEFAULT_BLANK_TITLE);
}

function displayTabTitle(tab) {
  const s = tabStrings();
  if (tab.customTitle) return tab.customTitle;
  if (isDefaultBlankTab(tab)) return s.newTab;
  return tab.tidyTitle || tab.title || tab.url || s.newTab;
}

function activeTab() {
  const tabs = lastSession.tabs || [];
  return tabs.find((tab) => tab.id === lastSession.active) || null;
}

function applyNavMode(mode) {
  const showBar = mode === 'side' || mode === 'split';
  document.body.classList.toggle('with-navbar', showBar);
}

function syncAddressBar() {
  if (!addrInput) return;
  const tab = activeTab();
  const url = tab && !isInternalBlankUrl(tab.url) ? tab.url : '';
  if (document.activeElement !== addrInput) addrInput.value = url;
  if (addrIco) {
    const secure = url.startsWith('https://');
    addrIco.innerHTML = secure ? LOCK_ICON : SEARCH_ICON;
    addrIco.classList.toggle('secure', secure);
  }
}

function applyTabLocale(locale) {
  const code = String(locale || 'en').trim().toLowerCase().split(/[-_.]/)[0];
  tabLocale = TAB_LABELS[code] ? code : 'en';
  const s = tabStrings();
  document.documentElement.lang = tabLocale;
  document.documentElement.dir = s.dir;
  const bind = (id, text) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.title = text;
    el.setAttribute('aria-label', text);
  };
  bind('new-tab', s.newTab);
  bind('nav-back', s.back);
  bind('nav-forward', s.forward);
  bind('nav-reload', s.reload);
  bind('nav-home', s.home);
  if (addrInput) addrInput.placeholder = s.addrPlaceholder;
  try { localStorage.setItem(LOCALE_KEY, tabLocale); } catch { void 0; }
  if (editingTabId == null) render(lastSession);
}

function applyTabTheme(theme) {
  const mode = KNOWN_THEMES.includes(theme) ? theme : 'system';
  if (mode === 'system') delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = mode;
  try { localStorage.setItem(THEME_KEY, mode); } catch { return; }
}

function finishRename() {
  editingTabId = null;
  if (pendingRender) {
    pendingRender = false;
    render(lastSession);
  }
}

function buildRenameInput(tab) {
  const input = document.createElement('input');
  input.type = 'text';
  input.className = 'tab-rename-input';
  input.maxLength = 80;
  input.value = tab.customTitle || (isDefaultBlankTab(tab) ? '' : (tab.tidyTitle || tab.title || ''));
  input.placeholder = tabStrings().newTab;
  input.setAttribute('aria-label', tabStrings().renameHint);
  let done = false;

  const cancel = () => {
    if (done) return;
    done = true;
    editingTabId = null;
    pendingRender = false;
    render(lastSession);
  };

  const commit = () => {
    if (done) return;
    done = true;
    const raw = input.value.trim();
    const next = raw.length ? raw : null;
    const prev = tab.customTitle || null;
    const unchanged = (!tab.customTitle && isDefaultBlankTab(tab) && !raw) || next === prev;
    finishRename();
    if (!unchanged) {
      invoke('tab_rename', { id: tab.id, title: next }).catch(() => render(lastSession));
    }
    render(lastSession);
  };

  input.addEventListener('click', (event) => event.stopPropagation());
  input.addEventListener('dblclick', (event) => event.stopPropagation());
  input.addEventListener('mousedown', (event) => event.stopPropagation());
  input.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      commit();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      cancel();
    }
  });
  input.addEventListener('blur', commit);
  queueMicrotask(() => {
    input.focus();
    input.select();
  });
  return input;
}

function startTabRename(id) {
  if (!lastSession.tabs || !lastSession.tabs.some((tab) => tab.id === id)) return;
  editingTabId = id;
  pendingRender = false;
  render(lastSession, true);
}

function tabButton(tab, activeId) {
  const s = tabStrings();
  const el = document.createElement('div');
  const shown = displayTabTitle(tab);
  el.className = tab.id === activeId ? 'tab active' : 'tab';
  if (tab.id === editingTabId) el.classList.add('editing');
  el.title = [shown, tab.group, !isInternalBlankUrl(tab.url) ? tab.url : '', s.renameHint].filter(Boolean).join('\n');
  if (tab.color) {
    el.classList.add('grouped');
    el.style.setProperty('--group-color', tab.color);
  }
  const body = tab.id === editingTabId
    ? buildRenameInput(tab)
    : (() => {
        const title = document.createElement('span');
        title.className = 'title';
        title.textContent = shown;
        return title;
      })();
  const close = document.createElement('button');
  close.className = 'close';
  close.type = 'button';
  close.title = s.closeTab;
  close.setAttribute('aria-label', s.closeTab);
  close.innerHTML = CLOSE_ICON;
  close.addEventListener('click', (event) => {
    event.stopPropagation();
    invoke('tab_close', { id: tab.id });
  });
  el.append(body, close);
  el.addEventListener('click', () => {
    if (editingTabId !== tab.id) invoke('tab_select', { id: tab.id });
  });
  el.addEventListener('dblclick', (event) => {
    if (event.target.closest('.close')) return;
    event.stopPropagation();
    startTabRename(tab.id);
  });
  el.addEventListener('contextmenu', (event) => {
    event.preventDefault();
    invoke('tab_menu', { id: tab.id });
  });
  return el;
}

function render(session, force) {
  lastSession = session || { tabs: [], active: null, mode: 'full' };
  if (lastSession.mode) applyNavMode(lastSession.mode);
  if (editingTabId != null && !force) {
    pendingRender = true;
    return;
  }
  const tabs = lastSession.tabs || [];
  if (editingTabId != null && !tabs.some((tab) => tab.id === editingTabId)) {
    editingTabId = null;
    pendingRender = false;
  }
  tabsEl.replaceChildren(...tabs.map((tab) => tabButton(tab, lastSession.active)));
  syncAddressBar();
}

function runNav(cmd) {
  const tab = activeTab();
  if (tab) invoke(cmd, { id: tab.id });
}

if (addrForm) {
  addrForm.addEventListener('submit', (event) => {
    event.preventDefault();
    const tab = activeTab();
    const raw = addrInput.value.trim();
    if (!tab || !raw) return;
    invoke('tab_navigate', { id: tab.id, input: raw });
    addrInput.blur();
  });
}

document.addEventListener('keydown', (event) => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'l' && document.body.classList.contains('with-navbar')) {
    event.preventDefault();
    addrInput?.focus();
    addrInput?.select();
  }
});

document.getElementById('nav-back')?.addEventListener('click', () => runNav('tab_back'));
document.getElementById('nav-forward')?.addEventListener('click', () => runNav('tab_forward'));
document.getElementById('nav-reload')?.addEventListener('click', () => runNav('tab_reload'));
document.getElementById('nav-home')?.addEventListener('click', () => runNav('tab_home'));
document.getElementById('new-tab').addEventListener('click', () => invoke('tab_new', {}));

try { applyTabTheme(localStorage.getItem(THEME_KEY) || 'system'); } catch { applyTabTheme('system'); }
try { applyTabLocale(localStorage.getItem(LOCALE_KEY) || 'en'); } catch { applyTabLocale('en'); }
listen('tabsChanged', (event) => render(event.payload));
listen('themeChanged', (event) => applyTabTheme(event.payload?.theme));
listen('localeChanged', (event) => applyTabLocale(event.payload?.locale));
listen('layoutChanged', (event) => applyNavMode(event.payload?.mode));
listen('tabRenameRequest', (event) => {
  const id = Number(event.payload?.id);
  if (Number.isFinite(id)) startTabRename(id);
});
invoke('tab_list').then(render);
