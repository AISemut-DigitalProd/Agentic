const MODELS_ROSTER_EVENT = 'modelRoster';
const MODELS_KEYS_EVENT = 'llmKeys';
const MODELS_CHAIN_HINT = 'Model teratas dipakai lebih dulu. Jika gagal atau kuota habis, agent otomatis beralih ke model berikutnya.';
const MODELS_PENDING_SAVE = 'save';
const MODELS_PENDING_CHANGE = 'change';

const MODELS_PAGE = {
  name: 'models',
  group: 'system',
  icon: 'cpu',
  title: 'Model AI',
  description: 'Penyedia, API key, dan model yang dipakai agent.',
  rows: [],
  providers: [],
  keys: new Map(),
  openKeys: new Set(),
  pending: '',
  wantAdd: false,
  returnToChat: false,
  setup(view) {
    view.actions.append(pgButton('Tambah model', 'primary', () => this.add(), 'plus'));
    this.list = pgEl('div', 'pg-stack-list');
    this.hint = pgEl('div', 'pg-status', MODELS_CHAIN_HINT);
    view.body.append(MODEL_EDITOR.build(entry => this.save(entry)), this.hint, this.list);
  },
  open() {
    send({ op: 'modelRoster' });
    send({ op: 'llmKeysList' });
  },
  startSetup() {
    this.wantAdd = true;
    this.returnToChat = true;
    pgOpen(this);
  },
  add() {
    MODEL_EDITOR.open(null, this.providers);
  },
  save(entry) {
    this.pending = MODELS_PENDING_SAVE;
    send({ op: 'modelSave', entry });
  },
  change(op, label) {
    this.pending = MODELS_PENDING_CHANGE;
    send({ op, label });
  },
  remove(row) {
    pgConfirm('Hapus model?', row.label + ' dan semua key-nya akan dihapus dari aplikasi.', 'Hapus', () => this.change('modelRemove', row.label), 'danger');
  },
  receiveRoster(payload) {
    const pending = this.pending;
    this.pending = '';
    this.rows = Array.isArray(payload.models) ? payload.models : [];
    this.providers = Array.isArray(payload.providers) ? payload.providers : [];
    this.render();
    if (pending === MODELS_PENDING_SAVE) return this.afterSave(payload);
    if (pending && payload.status) pgToast(payload.status, payload.ok === false ? 'danger' : 'ok');
    if (this.wantAdd || !this.rows.length) this.openAddOnce();
  },
  afterSave(payload) {
    if (payload.ok === false) return MODEL_EDITOR.showStatus(false, payload.status);
    MODEL_EDITOR.close();
    pgToast(payload.status, 'ok');
    send({ op: 'agentModels' });
    send({ op: 'llmKeysList' });
    if (!this.returnToChat) return;
    this.returnToChat = false;
    shellOpenGroup(SHELL_CHAT_GROUP);
  },
  openAddOnce() {
    this.wantAdd = false;
    if (!MODEL_EDITOR.isOpen()) this.add();
  },
  receiveKeys(payload) {
    if (payload.error) pgToast(payload.error, payload.ok ? '' : 'danger');
    this.keys = new Map((payload.models || []).map(model => [model.label, model]));
    this.render();
  },
  render() {
    this.hint.hidden = this.rows.length < 2;
    if (!this.rows.length) {
      this.list.replaceChildren(pgEmpty('Belum ada model', 'Tambahkan penyedia dan API key untuk mulai memakai agent.', 'cpu'));
      return;
    }
    this.list.replaceChildren(...this.rows.map(row => this.card(row)));
  },
  card(row) {
    const card = pgCard();
    const provider = MODEL_PROVIDER.matching(row.baseUrl);
    const meta = MODEL_PROVIDER.nameFor(row.baseUrl) + ' · ' + row.model;
    card.append(pgRow(row.label, meta, this.badges(row, provider).concat(this.actions(row)), 'cpu'));
    if (!provider || provider.needsKey) card.append(this.keysFor(row));
    return card;
  },
  badges(row, provider) {
    const badges = [];
    if (row.primary) badges.push(pgBadge('Utama', 'acc'));
    if (row.free) badges.push(pgBadge('Gratis', 'ok'));
    if (provider?.needsKey && !row.keySaved) badges.push(pgBadge('Tanpa key', 'warn'));
    return badges;
  },
  actions(row) {
    const actions = [];
    if (!row.primary) actions.push(pgIconButton('star', 'Jadikan utama', () => this.change('modelPromote', row.label)));
    actions.push(
      pgIconButton('edit', 'Ubah', () => MODEL_EDITOR.open(row, this.providers)),
      pgIconButton('trash', 'Hapus', () => this.remove(row), 'danger')
    );
    return actions;
  },
  keysFor(row) {
    const keyInfo = this.keys.get(row.label);
    const backups = (keyInfo?.keys || []).filter(key => key.reference !== MODEL_PRIMARY_KEY_REFERENCE).length;
    const section = modelKeysSection({ ...row, backupKeys: backups }, keyInfo, this.openKeys.has(row.label));
    section.addEventListener('toggle', () => {
      if (section.open) this.openKeys.add(row.label);
      else this.openKeys.delete(row.label);
    });
    return section;
  }
};

pgRegister(MODELS_PAGE);
pgListen(MODELS_ROSTER_EVENT, payload => { if (payload) MODELS_PAGE.receiveRoster(payload); });
pgListen(MODELS_KEYS_EVENT, payload => { if (payload) MODELS_PAGE.receiveKeys(payload); });
