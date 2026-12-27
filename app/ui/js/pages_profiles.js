const PROFILES_KIND_LABELS = { personal: 'Pribadi', work: 'Kerja', child: 'Anak', parent: 'Orang tua' };
const PROFILES_KIND_ICONS = { personal: 'user', work: 'cpu', child: 'child', parent: 'users' };
const PROFILES_DEFAULT_KIND = 'personal';

const PROFILES_PAGE = {
  name: 'profiles',
  group: 'system',
  icon: 'users',
  title: 'Profil',
  description: 'Pisahkan memori, skill, dan pengaturan untuk pribadi, kerja, atau anak.',
  editing: null,
  creating: false,
  switching: null,
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.list, this.buildForm());
  },
  buildForm() {
    this.formCard = pgCard('Profil baru', 'Setiap profil punya data sendiri.');
    this.idInput = pgInput('text', 'mis. kerja-kantor');
    this.nameInput = pgInput('text', 'Nama tampilan');
    this.kindSelect = pgEl('select', 'pg-input');
    Object.entries(PROFILES_KIND_LABELS).forEach(([value, label]) => {
      const option = pgEl('option', '', label);
      option.value = value;
      this.kindSelect.append(option);
    });
    this.idField = pgField('ID', this.idInput, 'Huruf kecil, angka, - atau _.');
    this.submit = pgButton('Buat profil', 'primary', () => this.save(), 'plus');
    this.cancel = pgButton('Batal', 'ghost', () => this.startCreate());
    const actions = pgEl('div', 'pg-actions');
    actions.append(this.submit, this.cancel);
    this.formCard.append(this.idField, pgField('Nama', this.nameInput), pgField('Jenis', this.kindSelect), actions);
    this.startCreate();
    return this.formCard;
  },
  startCreate() {
    this.editing = null;
    this.idInput.value = '';
    this.nameInput.value = '';
    this.kindSelect.value = PROFILES_DEFAULT_KIND;
    this.idField.hidden = false;
    this.cancel.hidden = true;
    this.formCard.querySelector('.pg-card-title').textContent = 'Profil baru';
    pgButtonContent(this.submit, 'Buat profil', 'plus');
  },
  startEdit(profile) {
    this.editing = profile;
    this.nameInput.value = profile.display_name;
    this.kindSelect.value = profile.kind;
    this.idField.hidden = true;
    this.cancel.hidden = false;
    this.formCard.querySelector('.pg-card-title').textContent = 'Ubah ' + profile.display_name;
    pgButtonContent(this.submit, 'Simpan perubahan', 'check');
    this.nameInput.focus();
  },
  save() {
    const name = this.nameInput.value.trim();
    if (!name) return pgToast('Isi nama profil dulu.', 'danger');
    if (this.editing) return this.saveEdit(name);
    const id = this.idInput.value.trim();
    if (!id) return pgToast('Isi ID profil dulu.', 'danger');
    this.creating = true;
    send({ op: 'createProfile', id, name, kind: this.kindSelect.value });
  },
  saveEdit(name) {
    const { id, display_name: current, kind } = this.editing;
    if (name !== current) send({ op: 'renameProfile', id, name });
    if (this.kindSelect.value !== kind) send({ op: 'changeProfileKind', id, kind: this.kindSelect.value });
    this.startCreate();
  },
  open() { send({ op: 'listProfiles' }); }
};

function profilesRow(profile, active) {
  const isActive = profile.id === active;
  const actions = [];
  if (isActive) actions.push(pgBadge('Aktif', 'ok'));
  else actions.push(pgButton('Aktifkan', 'secondary small', () => profilesSwitch(profile)));
  actions.push(pgIconButton('edit', 'Ubah profil', () => PROFILES_PAGE.startEdit(profile)));
  if (!isActive) {
    actions.push(pgIconButton('trash', 'Hapus profil', () => pgConfirm(
      'Hapus profil ' + profile.display_name + '?',
      'Semua data profil ini ikut terhapus dan tidak bisa dikembalikan.',
      'Hapus',
      () => send({ op: 'deleteProfile', id: profile.id })
    ), 'danger'));
  }
  const meta = PROFILES_KIND_LABELS[profile.kind] + ' · ' + profile.id;
  return pgRow(profile.display_name, meta, actions, PROFILES_KIND_ICONS[profile.kind]);
}

function profilesSwitch(profile) {
  PROFILES_PAGE.switching = profile;
  send({ op: 'switchProfile', id: profile.id });
}

function profilesAnnounceSwitch(active) {
  const switched = PROFILES_PAGE.switching;
  PROFILES_PAGE.switching = null;
  if (switched?.id === active) pgToast('Profil aktif: ' + switched.display_name, 'ok');
}

function profilesRender(result) {
  const wasCreating = PROFILES_PAGE.creating;
  PROFILES_PAGE.creating = false;
  if (!result || result.ok === false) {
    PROFILES_PAGE.switching = null;
    pgToast(String(result?.error || 'Gagal memproses profil.'), 'danger');
    return;
  }
  if (wasCreating) PROFILES_PAGE.startCreate();
  profilesAnnounceSwitch(result.active);
  if (!result.profiles.length) {
    PROFILES_PAGE.list.replaceChildren(pgEmpty('Belum ada profil', 'Buat profil pertama di bawah.', 'users'));
    return;
  }
  const card = pgCard('Profil Anda');
  card.append(...result.profiles.map(profile => profilesRow(profile, result.active)));
  PROFILES_PAGE.list.replaceChildren(card);
}

pgRegister(PROFILES_PAGE);
pgListen('profiles', profilesRender);
