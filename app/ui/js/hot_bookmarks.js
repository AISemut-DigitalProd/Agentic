const HB_PANE_NAME = 'hotbm';
const HB_BUTTON_ICON = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3c1 4 5 5.5 5 10a5 5 0 0 1-10 0c0-2.5 1.5-4 2.5-5 .3 1.6 1.2 2.6 2.5 3-1-3 0-6 0-8Z"/></svg>';
const HB_TITLE = 'Hot Bookmarks';
const HB_NAV_LABEL = 'Bookmark';
const HB_BACK_HTML = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg><span>Kembali</span>';
const HB_EMPTY_TEXT = 'Belum ada bookmark. Klik kanan tab lalu pilih Hot Bookmarks, atau tambahkan URL di bawah.';

let hbData = { categories: [] };

function hbElement(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text !== undefined) el.textContent = text;
  return el;
}

function hbInputRow(placeholder, buttonLabel, onSubmit) {
  const row = hbElement('form', 'hb-add');
  const input = hbElement('input', 'dl-search hb-input');
  input.placeholder = placeholder;
  const button = hbElement('button', 'subp-back', buttonLabel);
  button.type = 'submit';
  row.append(input, button);
  row.onsubmit = (event) => {
    event.preventDefault();
    const value = input.value.trim();
    if (!value) return;
    onSubmit(value);
    input.value = '';
  };
  return row;
}

function hbItemRow(category, item) {
  const row = hbElement('div', 'mem-card hb-item');
  const text = hbElement('div', 'mem-txt');
  text.append(hbElement('b', 'hb-title', item.title || item.url), hbElement('div', 'hb-url', item.url));
  text.title = item.url;
  text.onclick = () => send({ op: 'hbOpenUrl', url: item.url });
  const del = hbElement('button', 'mem-del', '×');
  del.title = 'Hapus bookmark';
  del.onclick = () => send({ op: 'hbDelItem', category: category.id, url: item.url });
  row.append(text, del);
  return row;
}

function hbCategoryBlock(category) {
  const block = hbElement('section', 'hb-category');
  const head = hbElement('div', 'hb-cat-head');
  const name = hbElement('div', 'subp-l');
  name.append(hbElement('b', '', category.name), hbElement('span', 'subp-badge', String(category.items.length)));
  const del = hbElement('button', 'subp-danger', 'Hapus');
  del.onclick = () => send({ op: 'hbDelCategory', id: category.id });
  head.append(name, del);
  block.append(head);
  category.items.forEach((item) => block.append(hbItemRow(category, item)));
  block.append(hbInputRow('Tambah URL…', 'Tambah', (url) => send({ op: 'hbAddItem', category: category.id, url })));
  return block;
}

function hbRender() {
  const list = document.getElementById('hbList');
  const count = document.getElementById('hbCount');
  if (!list) return;
  const categories = hbData.categories || [];
  const total = categories.reduce((sum, category) => sum + category.items.length, 0);
  count.textContent = String(total);
  list.replaceChildren(...categories.map(hbCategoryBlock));
  if (!total) list.prepend(hbElement('div', 'hb-empty', HB_EMPTY_TEXT));
}

function hbBuildPane() {
  const memory = document.getElementById('pane-memory');
  const pane = hbElement('div', 'pane');
  pane.id = 'pane-' + HB_PANE_NAME;
  pane.hidden = true;
  const head = hbElement('div', 'subp-head');
  const left = hbElement('div', 'subp-l');
  const back = hbElement('button', 'subp-back');
  back.innerHTML = HB_BACK_HTML;
  back.onclick = () => window.plPane('agent');
  const count = hbElement('span', 'subp-badge', '0');
  count.id = 'hbCount';
  left.append(back, hbElement('b', '', HB_TITLE), count);
  head.append(left);
  const addCategory = hbInputRow('Nama kategori baru…', 'Tambah kategori', (name) => send({ op: 'hbAddCategory', name }));
  addCategory.classList.add('subp-searchbar');
  const list = hbElement('div', 'list');
  list.id = 'hbList';
  pane.append(head, addCategory, list);
  memory.after(pane);
}

function hbOpenPane() {
  window.plPane(HB_PANE_NAME);
  send({ op: 'hbGet' });
}

function hbAddHeaderButton() {
  const memoryButton = document.getElementById('agentMem');
  const button = hbElement('button', 'cx-navrow');
  button.type = 'button';
  button.id = 'agentHotBookmarks';
  button.title = HB_TITLE;
  button.innerHTML = HB_BUTTON_ICON;
  button.append(hbElement('span', '', HB_NAV_LABEL));
  button.onclick = hbOpenPane;
  memoryButton.after(button);
}

hbBuildPane();
hbAddHeaderButton();
window.__TAURI__.event.listen('hbSet', (event) => {
  hbData = event.payload || { categories: [] };
  hbRender();
});
window.__TAURI__.event.listen('hbOpen', () => window.plPane(HB_PANE_NAME));
