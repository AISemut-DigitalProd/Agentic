const SHELL_CHAT_GROUP = 'chat';
const SHELL_DEFAULT_GROUP = 'system';
const SHELL_AGENT_PANE = 'agent';
const SHELL_PANE_PREFIX = 'pane-';
const SHELL_GROUPS = [
  { id: SHELL_CHAT_GROUP, title: 'Chat', icon: 'chat' },
  { id: 'projects', title: 'Projects', icon: 'folder' },
  { id: 'motion', title: 'Motion', icon: 'film' },
  { id: 'automation', title: 'Automation', icon: 'zap' },
  { id: 'knowledge', title: 'Library', icon: 'brain' },
  { id: 'safety', title: 'Safety', icon: 'shield' },
  { id: SHELL_DEFAULT_GROUP, title: 'System', icon: 'sliders' }
];

const Shell = { pages: [], group: SHELL_CHAT_GROUP, active: SHELL_AGENT_PANE, lastInGroup: {}, badges: {} };

function shellGroup(id) {
  return SHELL_GROUPS.find(group => group.id === id) || SHELL_GROUPS[0];
}

function shellPage(name) {
  return Shell.pages.find(page => page.name === name) || null;
}

function shellPagesIn(groupId) {
  return Shell.pages.filter(page => page.group === groupId);
}

function shellRegister(page) {
  page.group = page.group || SHELL_DEFAULT_GROUP;
  page.icon = page.icon || page.name;
  Shell.pages.push(page);
  shellRender();
}

function shellShowPane(name) {
  const target = SHELL_PANE_PREFIX + name;
  document.querySelectorAll('.pane').forEach(pane => { pane.hidden = pane.id !== target; });
}

window.plPane = function (name) {
  if (name !== 'ide' && name !== SHELL_AGENT_PANE && document.body.classList.contains('ide-full') && typeof window.setPanelLayout === 'function') {
    window.setPanelLayout('full');
  }
  if (name === SHELL_AGENT_PANE && document.body.classList.contains('ide-full')) {
    document.body.classList.remove('ide-chat-hidden');
    if (typeof ideState !== 'undefined') ideState.aiOpen = true;
    document.getElementById('prompt')?.focus();
    if (typeof ideRenderPage === 'function') ideRenderPage();
    shellRender();
    return;
  }
  shellShowPane(name);
  Shell.active = name;
  const page = shellPage(name);
  Shell.group = page ? page.group : SHELL_CHAT_GROUP;
  if (page) Shell.lastInGroup[page.group] = name;
  shellRender();
};

function shellOpenPage(page) {
  window.plPane(page.name);
  if (page.open) page.open();
}

function shellOpenGroup(groupId) {
  if (groupId === SHELL_CHAT_GROUP) return window.plPane(SHELL_AGENT_PANE);
  const pages = shellPagesIn(groupId);
  const remembered = shellPage(Shell.lastInGroup[groupId]);
  const target = remembered || pages[0];
  if (target) shellOpenPage(target);
}

function shellOpenByName(name) {
  const page = shellPage(name);
  if (page) shellOpenPage(page);
}

function shellSetBadge(name, count) {
  Shell.badges[name] = Number(count) || 0;
  shellRender();
}
