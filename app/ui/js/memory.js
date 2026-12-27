const MEMORY_LIST_PAGE = {
  name: 'memory',
  group: 'knowledge',
  icon: 'brain',
  title: 'Memori',
  description: 'Fakta dan preferensi yang diingat agent di semua chat.',
  items: [],
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Cari memori tersimpan…', query => { this.query = query.toLowerCase(); this.render(); });
    view.head.after(search.bar);
    this.clearButton = pgButton('Hapus semua', 'danger small', () => {
      pgConfirm('Hapus semua memori?', 'Semua memori tersimpan akan dihapus permanen.', 'Hapus', () => send({ op: 'memClear' }));
    }, 'trash');
    view.actions.append(this.clearButton);
  },
  open() { send({ op: 'memList' }); },
  render() {
    this.clearButton.disabled = !this.items.length;
    const shown = this.items
      .map((text, index) => ({ text: String(text), index }))
      .filter(item => !this.query || item.text.toLowerCase().includes(this.query));
    if (!shown.length) {
      const filtered = this.items.length > 0;
      this.view.body.replaceChildren(pgEmpty(
        filtered ? 'Tidak ada memori yang cocok' : 'Belum ada memori',
        filtered ? 'Coba kata kunci lain.' : 'Minta agent mengingat preferensi, catatan, atau fakta.',
        'brain'
      ));
      return;
    }
    this.view.body.replaceChildren(pgSection('Tersimpan', this.items.length), ...shown.map(memoryRow));
  }
};

function memoryRow(item) {
  const remove = pgIconButton('x', 'Hapus memori', () => send({ op: 'memDel', i: item.index }), 'danger');
  const row = pgRow(item.text, null, [remove], 'bookmark');
  row.classList.add('mem-card');
  return row;
}

window.memRender = function (list) {
  MEMORY_LIST_PAGE.items = Array.isArray(list) ? list : [];
  MEMORY_LIST_PAGE.render();
};

document.getElementById('agentSaveSkill').onclick = () => send({ op: 'agentSaveSessionSkill' });
pgRegister(MEMORY_LIST_PAGE);
