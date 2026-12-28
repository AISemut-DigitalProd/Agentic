const SHELL_THEME_KEY = 'aisemut.theme';
const SHELL_THEME_LIGHT = 'light';
const SHELL_THEME_DARK = 'dark';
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

function shellRailButton(group) {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'shell-rail-btn';
  button.title = group.title;
  button.setAttribute('aria-label', group.title);
  button.classList.toggle('on', Shell.group === group.id);
  button.innerHTML = uiIcon(group.icon, 20) + '<span class="shell-rail-label"></span>';
  button.querySelector('.shell-rail-label').textContent = group.title;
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
  row.querySelector('.shell-page-title').textContent = page.title;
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
  title.textContent = shellGroup(Shell.group).title;
  if (!isChat) pages.replaceChildren(...shellPagesIn(Shell.group).map(shellPageRow));
}

function shellRender() {
  shellRenderRail();
  shellRenderContext();
}

function shellStoredTheme() {
  try { return localStorage.getItem(SHELL_THEME_KEY); } catch { return null; }
}

function shellEffectiveTheme() {
  const stored = shellStoredTheme();
  if (stored) return stored;
  return window.matchMedia(SHELL_LIGHT_QUERY).matches ? SHELL_THEME_LIGHT : SHELL_THEME_DARK;
}

function shellApplyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  const toggle = document.getElementById('shellTheme');
  if (toggle) toggle.innerHTML = uiIcon(theme === SHELL_THEME_LIGHT ? 'moon' : 'sun', 18);
}

function shellToggleTheme() {
  const next = shellEffectiveTheme() === SHELL_THEME_LIGHT ? SHELL_THEME_DARK : SHELL_THEME_LIGHT;
  shellApplyTheme(next);
  try { localStorage.setItem(SHELL_THEME_KEY, next); } catch { return; }
}

document.getElementById('shellTheme').onclick = shellToggleTheme;
document.getElementById('shellBrand').onclick = () => window.plPane(SHELL_AGENT_PANE);
shellApplyTheme(shellEffectiveTheme());
shellRender();
