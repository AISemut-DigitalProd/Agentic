const SHELL_THEME_KEY = 'mochiagent.theme';
const SHELL_THEME_SYSTEM = 'system';
const SHELL_THEME_LIGHT = 'light';
const SHELL_THEME_DARK = 'dark';
const SHELL_THEME_GUNDAM = 'gundam';
const SHELL_EXPLICIT_THEMES = [
  SHELL_THEME_DARK, SHELL_THEME_LIGHT, SHELL_THEME_GUNDAM,
  'midnight', 'nord', 'sakura', 'emerald'
];
const SHELL_LOGO_DEFAULT = 'img/logo.svg';
const SHELL_LOGO_GUNDAM = 'img/logo-gundam.svg';
const SHELL_LIGHT_QUERY = '(prefers-color-scheme: light)';

function shellGroupBadge(groupId) {
  return shellPagesIn(groupId).reduce((sum, page) => sum + (Shell.badges[page.name] || 0), 0);
}

function shellBadgeNode(count) {
  const badge = document.createElement('span');
  badge.className = 'shell-badge';
  badge.textContent = count > 99 ? '99+' : String(count);
  return badge;
}

function shellGroupLabel(group) {
  return typeof t === 'function' ? t('group.' + group.id) : group.title;
}

function shellPageTitle(page) {
  if (typeof t === 'function') {
    const key = 'page.' + page.name + '.title';
    const translated = t(key);
    if (translated !== key) return translated;
  }
  return page.title;
}

function shellPageDesc(page) {
  if (typeof t === 'function') {
    const key = 'page.' + page.name + '.desc';
    const translated = t(key);
    if (translated !== key) return translated;
  }
  return page.description || '';
}

function shellRailButton(group) {
  const label = shellGroupLabel(group);
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'shell-rail-btn';
  button.title = label;
  button.setAttribute('aria-label', label);
  button.classList.toggle('on', Shell.group === group.id);
  button.innerHTML = uiIcon(group.icon, 20) + '<span class="shell-rail-label"></span>';
  button.querySelector('.shell-rail-label').textContent = label;
  const count = shellGroupBadge(group.id);
  if (count) button.append(shellBadgeNode(count));
  button.onclick = () => shellOpenGroup(group.id);
  return button;
}

function shellRenderRail() {
  const rail = document.getElementById('shellRailGroups');
  if (!rail) return;
  const visible = SHELL_GROUPS.filter(group => group.id === SHELL_CHAT_GROUP || shellPagesIn(group.id).length);
  rail.replaceChildren(...visible.map(shellRailButton));
}

function shellPageRow(page) {
  const row = document.createElement('button');
  row.type = 'button';
  row.className = 'shell-page-row';
  row.classList.toggle('on', Shell.active === page.name);
  row.innerHTML = uiIcon(page.icon, 16) + '<span class="shell-page-title"></span>';
  row.querySelector('.shell-page-title').textContent = shellPageTitle(page);
  const count = Shell.badges[page.name] || 0;
  if (count) row.append(shellBadgeNode(count));
  row.onclick = () => { shellOpenPage(page); setSidebarOpen(false); };
  return row;
}

function shellRenderContext() {
  const isChat = Shell.group === SHELL_CHAT_GROUP;
  const chat = document.getElementById('shellChat');
  const pages = document.getElementById('shellPages');
  const title = document.getElementById('shellCtxTitle');
  if (!chat || !pages || !title) return;
  chat.hidden = !isChat;
  pages.hidden = isChat;
  title.textContent = shellGroupLabel(shellGroup(Shell.group));
  if (!isChat) pages.replaceChildren(...shellPagesIn(Shell.group).map(shellPageRow));
}

function shellRender() {
  shellRenderRail();
  shellRenderContext();
}

function shellNormalizeTheme(theme) {
  return SHELL_EXPLICIT_THEMES.includes(theme) ? theme : SHELL_THEME_SYSTEM;
}

function shellStoredTheme() {
  try { return shellNormalizeTheme(localStorage.getItem(SHELL_THEME_KEY)); } catch { return SHELL_THEME_SYSTEM; }
}

function shellResolvedTheme(mode) {
  if (SHELL_EXPLICIT_THEMES.includes(mode)) return mode;
  return window.matchMedia(SHELL_LIGHT_QUERY).matches ? SHELL_THEME_LIGHT : SHELL_THEME_DARK;
}

function shellApplyLogos(mode) {
  const src = mode === SHELL_THEME_GUNDAM ? SHELL_LOGO_GUNDAM : SHELL_LOGO_DEFAULT;
  document.querySelectorAll('#shellBrand img, .empty-logo').forEach(img => {
    if (img.getAttribute('src') !== src) img.setAttribute('src', src);
  });
}

function shellApplyTheme(theme) {
  const mode = shellNormalizeTheme(theme);
  if (mode === SHELL_THEME_SYSTEM) delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = mode;
  try { localStorage.setItem(SHELL_THEME_KEY, mode); } catch { void 0; }
  shellApplyLogos(mode);
  if (typeof settingsSyncThemeSwatches === 'function') settingsSyncThemeSwatches(mode);
  const resolved = shellResolvedTheme(mode);
  const toggle = document.getElementById('shellTheme');
  if (toggle) {
    const isLight = resolved === SHELL_THEME_LIGHT || resolved === 'sakura';
    const icon = mode === SHELL_THEME_GUNDAM ? 'gundam' : (isLight ? 'moon' : 'sun');
    toggle.innerHTML = uiIcon(icon, 18);
    const nextIndex = (SHELL_EXPLICIT_THEMES.indexOf(resolved) + 1) % SHELL_EXPLICIT_THEMES.length;
    const nextTheme = SHELL_EXPLICIT_THEMES[nextIndex];
    toggle.title = typeof t === 'function' ? t('nav.switchTheme', { theme: nextTheme }) : ('Switch theme (' + nextTheme + ')');
  }
}

function shellToggleTheme() {
  const current = shellResolvedTheme(shellStoredTheme());
  const nextIndex = (SHELL_EXPLICIT_THEMES.indexOf(current) + 1) % SHELL_EXPLICIT_THEMES.length;
  const next = SHELL_EXPLICIT_THEMES[nextIndex];
  shellApplyTheme(next);
  send({ op: 'themeSet', theme: next });
}

window.themeChanged = function (payload) {
  if (payload?.theme) shellApplyTheme(payload.theme);
};

window.matchMedia(SHELL_LIGHT_QUERY).addEventListener('change', () => {
  if (shellStoredTheme() === SHELL_THEME_SYSTEM) shellApplyTheme(SHELL_THEME_SYSTEM);
});

document.getElementById('shellTheme').onclick = shellToggleTheme;
document.getElementById('shellBrand').onclick = () => window.plPane(SHELL_AGENT_PANE);
if (typeof i18nOnChange === 'function') i18nOnChange(() => { shellRender(); shellApplyTheme(shellStoredTheme()); });
shellApplyTheme(shellStoredTheme());
shellRender();
