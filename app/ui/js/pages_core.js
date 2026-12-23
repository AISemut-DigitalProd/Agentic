const PAGES_MENU_LABEL = 'Menu';

function pgMenuButton() {
  const menu = pgIconButton('menu', PAGES_MENU_LABEL, () => toggleSidebar());
  menu.classList.add('pg-menu-btn');
  return menu;
}

function pgBuildHead(page) {
  const head = pgEl('header', 'subp-head');
  const left = pgEl('div', 'subp-l');
  const titles = pgEl('div', 'subp-titles');
  titles.append(pgEl('h1', 'subp-title', page.title));
  if (page.description) titles.append(pgEl('p', 'subp-desc', page.description));
  left.append(pgMenuButton(), titles);
  const actions = pgEl('div', 'subp-actions');
  head.append(left, actions);
  return { head, actions };
}

function pgBuildPane(page) {
  const pane = pgEl('div', 'pane pg-pane');
  pane.id = SHELL_PANE_PREFIX + page.name;
  pane.hidden = true;
  const { head, actions } = pgBuildHead(page);
  const body = pgEl('div', 'list');
  pane.append(head, body);
  document.getElementById('pane-agent').before(pane);
  return { pane, head, actions, body };
}

function pgRegister(page) {
  const view = pgBuildPane(page);
  page.setup(view);
  shellRegister(page);
  return view;
}

function pgOpen(page) {
  shellOpenPage(page);
}
