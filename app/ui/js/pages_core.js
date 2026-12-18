const PAGES_BUTTON_ICON = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><path d="M4 6h16M4 12h16M4 18h10"/></svg>';
const PAGES_BACK_LABEL = '‹ Agent';
const MILLIS_PER_SECOND = 1000;
const agentPages = [];

function pgEl(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = String(text);
  return node;
}

function pgTime(seconds) {
  return seconds ? new Date(seconds * MILLIS_PER_SECOND).toLocaleString() : '';
}

function pgEmpty(title, sub) {
  const box = pgEl('div', 'dl-empty');
  box.append(pgEl('b', '', title), pgEl('span', '', sub));
  return box;
}

function pgSearchBar(placeholder, onInput) {
  const bar = pgEl('div', 'subp-searchbar pg-bar');
  const input = pgEl('input', 'dl-search pg-input');
  input.type = 'search';
  input.placeholder = placeholder;
  input.oninput = () => onInput(input.value.trim());
  bar.append(input);
  return { bar, input };
}

function pgBuildPane(page) {
  const pane = pgEl('div', 'pane');
  pane.id = 'pane-' + page.name;
  pane.hidden = true;
  const head = pgEl('div', 'subp-head');
  const left = pgEl('div', 'subp-l');
  const back = pgEl('button', 'subp-back', PAGES_BACK_LABEL);
  back.onclick = () => window.plPane('agent');
  left.append(back, pgEl('b', '', page.title));
  head.append(left);
  const body = pgEl('div', 'list');
  pane.append(head, body);
  document.getElementById('pane-agent').before(pane);
  return { pane, head, body };
}

function pgRegister(page) {
  const view = pgBuildPane(page);
  agentPages.push(page);
  page.setup(view);
  return view;
}

function pgOpen(page) {
  document.getElementById('pgMenu').hidden = true;
  window.plPane(page.name);
  page.open();
}

function pgBuildMenu() {
  const memoryButton = document.getElementById('agentMem');
  const holder = pgEl('div', 'pg-holder');
  const button = pgEl('button', 'ag-ico');
  button.id = 'agentPages';
  button.title = 'Agent pages';
  button.innerHTML = PAGES_BUTTON_ICON;
  const menu = pgEl('div', 'pg-menu');
  menu.id = 'pgMenu';
  menu.hidden = true;
  button.onclick = (event) => {
    event.stopPropagation();
    menu.replaceChildren(...agentPages.map(pgMenuItem));
    menu.hidden = !menu.hidden;
  };
  document.addEventListener('click', () => { menu.hidden = true; });
  holder.append(button, menu);
  memoryButton.after(holder);
}

function pgMenuItem(page) {
  const item = pgEl('button', 'pg-item', page.title);
  item.onclick = () => pgOpen(page);
  return item;
}

pgBuildMenu();
