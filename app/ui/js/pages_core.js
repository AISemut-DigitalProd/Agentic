const PAGES_BACK_LABEL = '‹ Kembali';
const PAGES_SETTINGS_NAME = 'settings';
const NAV_ROW_CLASS = 'cx-navrow';
const NAV_SETTINGS_CLASS = 'cx-settings';
const MILLIS_PER_SECOND = 1000;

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

function pgNavRow(page) {
  const row = pgEl('button', NAV_ROW_CLASS);
  row.type = 'button';
  row.innerHTML = navIconSvg(page.name);
  row.append(pgEl('span', '', page.title));
  row.onclick = () => pgOpen(page);
  return row;
}

function pgAddNavRow(page) {
  const nav = document.getElementById('cxNav');
  const row = pgNavRow(page);
  const settingsRow = nav.querySelector('.' + NAV_SETTINGS_CLASS);
  if (page.name === PAGES_SETTINGS_NAME) {
    row.classList.add(NAV_SETTINGS_CLASS);
    nav.append(row);
    return;
  }
  if (settingsRow) settingsRow.before(row);
  else nav.append(row);
}

function pgRegister(page) {
  const view = pgBuildPane(page);
  pgAddNavRow(page);
  page.setup(view);
  return view;
}

function pgOpen(page) {
  window.plPane(page.name);
  page.open();
}
