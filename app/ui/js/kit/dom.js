const KIT_MILLIS_PER_SECOND = 1000;
const KIT_LOCALE = 'id-ID';
const KIT_BUTTON_CLASS = 'pg-btn';

function pgEl(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = String(text);
  return node;
}

function pgTime(seconds) {
  const loc = typeof i18nGetLocale === 'function' ? i18nGetLocale() : KIT_LOCALE;
  return seconds ? new Date(seconds * KIT_MILLIS_PER_SECOND).toLocaleString(loc) : '';
}

function pgButton(label, variant, onClick, icon) {
  const button = pgEl('button', KIT_BUTTON_CLASS + ' ' + (variant || 'secondary'));
  button.type = 'button';
  pgButtonContent(button, label, icon);
  button.onclick = onClick;
  return button;
}

function pgButtonContent(button, label, icon) {
  button.innerHTML = icon ? uiIcon(icon, 15) : '';
  if (label) button.append(pgEl('span', '', label));
}

function pgIconButton(icon, label, onClick, variant) {
  const button = pgEl('button', 'pg-icon-btn' + (variant ? ' ' + variant : ''));
  button.type = 'button';
  button.title = label;
  button.setAttribute('aria-label', label);
  button.innerHTML = uiIcon(icon, 15);
  button.onclick = onClick;
  return button;
}

function pgCard(title, description) {
  const card = pgEl('section', 'pg-card');
  if (!title) return card;
  const head = pgEl('header', 'pg-card-head');
  head.append(pgEl('h3', 'pg-card-title', title));
  if (description) head.append(pgEl('p', 'pg-card-desc', description));
  card.append(head);
  return card;
}

function pgField(label, control, hint) {
  const field = pgEl('label', 'pg-field');
  field.append(pgEl('span', 'pg-label', label), control);
  if (hint) field.append(pgEl('span', 'pg-hint', hint));
  return field;
}

function pgInput(type, placeholder, value) {
  const input = pgEl('input', 'pg-input');
  input.type = type || 'text';
  if (placeholder) input.placeholder = placeholder;
  if (value != null) input.value = String(value);
  return input;
}

function pgEmpty(title, sub, icon) {
  const box = pgEl('div', 'dl-empty');
  const art = pgEl('div', 'dl-empty-ico');
  art.innerHTML = uiIcon(icon || 'inbox', 22);
  box.append(art, pgEl('b', '', title), pgEl('span', '', sub));
  return box;
}

function pgSearchBar(placeholder, onInput) {
  const bar = pgEl('div', 'subp-searchbar pg-bar');
  const wrap = pgEl('div', 'dl-search-wrap');
  wrap.innerHTML = uiIcon('search', 16);
  const input = pgEl('input', 'dl-search');
  input.type = 'search';
  input.placeholder = placeholder;
  input.oninput = () => onInput(input.value.trim());
  wrap.append(input);
  bar.append(wrap);
  return { bar, input };
}

function pgListen(eventName, handler) {
  return window.__TAURI__.event.listen(eventName, event => handler(event.payload));
}
