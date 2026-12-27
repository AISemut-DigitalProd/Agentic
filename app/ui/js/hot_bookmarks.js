const HB_EMPTY_TEXT = 'Klik kanan tab lalu pilih Hot Bookmarks, atau buat kategori di atas lalu tambahkan URL.';
const HB_INPUT_REQUIRED = 'Isi kolomnya dulu.';
const HB_NEW_CATEGORY_KEY = 'new-category';

const HOT_BOOKMARKS_PAGE = {
  name: 'hotbm',
  group: 'knowledge',
  icon: 'flame',
  title: 'Bookmark',
  description: 'Situs favorit yang bisa langsung dibuka agent, dikelompokkan per kategori.',
  data: { categories: [] },
  draft: null,
  submittedDraft: null,
  setup(view) {
    this.view = view;
    const add = hbInputRow(HB_NEW_CATEGORY_KEY, 'Nama kategori baru…', 'Tambah kategori', name => send({ op: 'hbAddCategory', name }));
    add.classList.add('subp-searchbar');
    view.head.after(add);
  },
  open() { send({ op: 'hbGet' }); },
  render() {
    const categories = this.data.categories || [];
    const total = categories.reduce((sum, category) => sum + category.items.length, 0);
    const blocks = categories.map(hbCategoryBlock);
    if (!total) blocks.push(pgEmpty('Belum ada bookmark', HB_EMPTY_TEXT, 'flame'));
    this.view.body.replaceChildren(...blocks);
  }
};

function hbInputRow(key, placeholder, buttonLabel, onSubmit) {
  const row = pgEl('form', 'hb-add');
  const input = pgInput('text', placeholder);
  input.dataset.hbKey = key;
  const button = pgEl('button', 'pg-btn secondary', buttonLabel);
  button.type = 'submit';
  row.append(input, button);
  row.onsubmit = event => {
    event.preventDefault();
    const value = input.value.trim();
    if (!value) return pgToast(HB_INPUT_REQUIRED, 'danger');
    HOT_BOOKMARKS_PAGE.draft = { key, value };
    input.value = '';
    onSubmit(value);
  };
  return row;
}

function hbItemRow(category, item) {
  const remove = pgIconButton('x', 'Hapus bookmark', () => send({ op: 'hbDelItem', category: category.id, url: item.url }), 'danger');
  const row = pgRow(item.title || item.url, item.url, [remove], 'link');
  row.classList.add('pg-click');
  row.title = item.url;
  row.querySelector('.pg-item-text').onclick = () => send({ op: 'hbOpenUrl', url: item.url });
  return row;
}

function hbCategoryBlock(category) {
  const card = pgCard();
  const head = pgEl('div', 'hb-cat-head');
  head.append(pgSection(category.name, category.items.length));
  head.append(pgButton('Hapus', 'ghost small', () => {
    pgConfirm('Hapus kategori ' + category.name + '?', 'Semua bookmark di kategori ini ikut terhapus.', 'Hapus', () => send({ op: 'hbDelCategory', id: category.id }));
  }, 'trash'));
  card.append(head, ...category.items.map(item => hbItemRow(category, item)));
  card.append(hbInputRow(category.id, 'Tambah URL…', 'Tambah', url => send({ op: 'hbAddItem', category: category.id, url })));
  return card;
}

pgRegister(HOT_BOOKMARKS_PAGE);
function hbRestoreDraft() {
  const draft = HOT_BOOKMARKS_PAGE.submittedDraft;
  HOT_BOOKMARKS_PAGE.submittedDraft = null;
  if (!draft) return;
  const input = document.querySelector('[data-hb-key="' + CSS.escape(String(draft.key)) + '"]');
  if (input) input.value = draft.value;
}

pgListen('hbSet', payload => {
  HOT_BOOKMARKS_PAGE.submittedDraft = HOT_BOOKMARKS_PAGE.draft;
  HOT_BOOKMARKS_PAGE.draft = null;
  HOT_BOOKMARKS_PAGE.data = payload || { categories: [] };
  HOT_BOOKMARKS_PAGE.render();
});
pgListen('hbError', payload => {
  hbRestoreDraft();
  if (payload?.message) pgToast(payload.message, 'danger');
});
pgListen('hbOpen', () => pgOpen(HOT_BOOKMARKS_PAGE));
