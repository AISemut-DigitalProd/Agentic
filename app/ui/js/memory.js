const MEMORY_LIST_PAGE = {
  name: 'memory',
  group: 'knowledge',
  icon: 'brain',
  title: 'Memory',
  description: 'Facts and preferences the agent remembers across chats.',
  items: [],
  query: '',
  setup(view) {
    this.view = view;
    const search = pgSearchBar('Search saved memory…', query => { this.query = query.toLowerCase(); this.render(); });
    view.head.after(search.bar);
    this.clearButton = pgButton('Delete all', 'danger small', () => {
      pgConfirm('Delete all memories?', 'All saved memories will be permanently deleted.', 'Delete', () => send({ op: 'memClear' }));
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
        filtered ? 'No matching memories' : 'No memories yet',
        filtered ? 'Try another keyword.' : 'Ask the agent to remember preferences, notes, or facts.',
        'brain'
      ));
      return;
    }
    this.view.body.replaceChildren(pgSection('Saved', this.items.length), ...shown.map(memoryRow));
  }
};

function memoryRow(item) {
  const remove = pgIconButton('x', 'Delete memory', () => send({ op: 'memDel', i: item.index }), 'danger');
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
