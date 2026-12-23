const PAGES_BACK_LABEL = 'Kembali';
const PAGES_SETTINGS_NAME = 'settings';
const NAV_ROW_CLASS = 'cx-navrow';
const NAV_SETTINGS_CLASS = 'cx-settings';
const MILLIS_PER_SECOND = 1000;
const ICON_ATTRIBUTES = 'viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"';
const ICON_BACK = '<path d="m15 18-6-6 6-6"/>';
const ICON_SEARCH = '<circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/>';
const ICON_INBOX = '<path d="M22 12h-6l-2 3h-4l-2-3H2"/><path d="M5.5 5.1 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.5-6.9A2 2 0 0 0 16.7 4H7.2a2 2 0 0 0-1.7 1.1z"/>';
const BUTTON_BASE_CLASS = 'pg-btn';

function pgEl(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = String(text);
  return node;
}

function pgIcon(paths, size) {
  return '<svg width="' + size + '" height="' + size + '" ' + ICON_ATTRIBUTES + '>' + paths + '</svg>';
}

function pgTime(seconds) {
  return seconds ? new Date(seconds * MILLIS_PER_SECOND).toLocaleString('id-ID') : '';
}

function pgButton(label, variant, onClick) {
  const button = pgEl('button', BUTTON_BASE_CLASS + ' ' + variant, label);
  button.type = 'button';
  button.onclick = onClick;
  return button;
}

function pgCard(title) {
  const card = pgEl('section', 'pg-card');
  if (title) card.append(pgEl('h3', 'pg-card-title', title));
  return card;
}

function pgField(label, control) {
  const field = pgEl('label', 'pg-field');
  field.append(pgEl('span', 'pg-label', label), control);
  return field;
}

function pgEmpty(title, sub) {
  const box = pgEl('div', 'dl-empty');
  const icon = pgEl('div', 'dl-empty-ico');
  icon.innerHTML = pgIcon(ICON_INBOX, 22);
  box.append(icon, pgEl('b', '', title), pgEl('span', '', sub));
  return box;
}

function pgSearchBar(placeholder, onInput) {
  const bar = pgEl('div', 'subp-searchbar pg-bar');
  const wrap = pgEl('div', 'dl-search-wrap');
  wrap.innerHTML = pgIcon(ICON_SEARCH, 16);
  const input = pgEl('input', 'dl-search');
  input.type = 'search';
  input.placeholder = placeholder;
  input.oninput = () => onInput(input.value.trim());
  wrap.append(input);
  bar.append(wrap);
  return { bar, input };
}

function pgBackButton() {
  const back = pgEl('button', 'subp-back');
  back.type = 'button';
  back.title = PAGES_BACK_LABEL;
  back.setAttribute('aria-label', PAGES_BACK_LABEL);
  back.innerHTML = pgIcon(ICON_BACK, 18);
  back.onclick = () => window.plPane('agent');
  return back;
}

function pgBuildPane(page) {
  const pane = pgEl('div', 'pane');
  pane.id = 'pane-' + page.name;
  pane.hidden = true;
  const head = pgEl('div', 'subp-head');
  const left = pgEl('div', 'subp-l');
  left.append(pgBackButton(), pgEl('b', '', page.title));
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
