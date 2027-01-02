const SITE_NOTES_PAGE = {
  name: 'sitenotes',
  group: 'knowledge',
  icon: 'note',
  title: 'Site notes',
  description: 'Per-site notes read by the agent whenever it opens that site.',
  notes: [],
  query: '',
  page: 1,
  pageSize: 10,
  setup(view) {
    this.view = view;
    this.search = pgInput('search', 'Search site notes…');
    this.search.oninput = () => { this.query = this.search.value.trim().toLowerCase(); this.page = 1; siteNotesDraw(); };
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildForm(), this.search, this.list);
  },
  buildForm() {
    const card = pgCard('Write note', 'Applies to subdomains too, e.g. example.com also covers app.example.com.');
    this.host = pgInput('text', 'example.com');
    this.text = pgEl('textarea', 'pg-input');
    this.text.placeholder = 'Example: The Submit button is in the bottom-right corner.';
    card.append(
      pgField('Site', this.host),
      pgField('Note', this.text),
      pgButton('Save note', 'primary', () => this.save(), 'check')
    );
    return card;
  },
  save() {
    const host = this.host.value.trim();
    const text = this.text.value.trim();
    if (!host || !text) return pgToast('Enter both a site and note first.', 'danger');
    this.saving = true;
    send({ op: 'siteNotesSave', host, text });
  },
  edit(note) {
    this.host.value = note.host;
    this.text.value = note.text;
    this.text.focus();
  },
  open() { send({ op: 'siteNotesList' }); }
};

function siteNotesRow(note) {
  const actions = [
    pgIconButton('edit', 'Edit note', () => SITE_NOTES_PAGE.edit(note)),
    pgIconButton('trash', 'Delete note', () => pgConfirm(
      'Delete note for ' + note.host + '?',
      'The agent will no longer read this note.',
      'Delete',
      () => send({ op: 'siteNotesDelete', host: note.host })
    ), 'danger')
  ];
  return pgRow(note.host, note.text, actions, 'note');
}

function siteNotesSettleSave() {
  if (!SITE_NOTES_PAGE.saving) return;
  SITE_NOTES_PAGE.saving = false;
  SITE_NOTES_PAGE.host.value = '';
  SITE_NOTES_PAGE.text.value = '';
  pgToast('Note saved.', 'ok');
}

function siteNotesDraw() {
  const notes = SITE_NOTES_PAGE.notes || [];
  if (!notes.length) {
    SITE_NOTES_PAGE.list.replaceChildren(pgEmpty('No notes yet', 'Notes help the agent understand sites you visit often.', 'note'));
    return;
  }
  const q = SITE_NOTES_PAGE.query || '';
  const filtered = notes.filter(n => !q || String(n.host || '').toLowerCase().includes(q) || String(n.text || '').toLowerCase().includes(q));
  if (!filtered.length) {
    SITE_NOTES_PAGE.list.replaceChildren(pgEmpty('No matching notes', 'Try another keyword.', 'search'));
    return;
  }
  const slice = pgPageSlice(filtered, SITE_NOTES_PAGE.page, SITE_NOTES_PAGE.pageSize);
  SITE_NOTES_PAGE.page = slice.page;
  const card = pgCard();
  card.append(pgSection('Saved notes', filtered.length), ...slice.items.map(siteNotesRow));
  card.append(pgPagerBar(slice, p => { SITE_NOTES_PAGE.page = p; siteNotesDraw(); }, n => { SITE_NOTES_PAGE.pageSize = n; SITE_NOTES_PAGE.page = 1; siteNotesDraw(); }, [10, 20, 50]));
  SITE_NOTES_PAGE.list.replaceChildren(card);
}

function siteNotesRender(result) {
  if (result?.ok === false) {
    SITE_NOTES_PAGE.saving = false;
    pgToast(String(result.error || 'Failed to update note.'), 'danger');
  }
  siteNotesSettleSave();
  SITE_NOTES_PAGE.notes = Array.isArray(result?.notes) ? result.notes : [];
  siteNotesDraw();
}

pgRegister(SITE_NOTES_PAGE);
pgListen('siteNotes', siteNotesRender);
