const PROFILES_KIND_LABELS = { personal: 'Personal', work: 'Work', child: 'Child', parent: 'Parent' };
const PROFILES_KIND_ICONS = { personal: 'user', work: 'cpu', child: 'child', parent: 'users' };
const PROFILES_DEFAULT_KIND = 'personal';

const PROFILES_PAGE = {
  name: 'profiles',
  group: 'system',
  icon: 'users',
  title: 'Profiles',
  description: 'Separate memories, skills, and settings for personal, work, or child use.',
  editing: null,
  creating: false,
  switching: null,
  profiles: [],
  active: '',
  query: '',
  page: 1,
  pageSize: 10,
  setup(view) {
    this.view = view;
    this.search = pgInput('search', 'Search profiles…');
    this.search.oninput = () => { this.query = this.search.value.trim().toLowerCase(); this.page = 1; profilesDraw(); };
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.search, this.list, this.buildForm());
  },
  buildForm() {
    this.formCard = pgCard('New profile', 'Each profile keeps its own data.');
    this.idInput = pgInput('text', 'e.g. work-office');
    this.nameInput = pgInput('text', 'Display name');
    this.kindSelect = pgEl('select', 'pg-input');
    Object.entries(PROFILES_KIND_LABELS).forEach(([value, label]) => {
      const option = pgEl('option', '', label);
      option.value = value;
      this.kindSelect.append(option);
    });
    this.idField = pgField('ID', this.idInput, 'Lowercase letters, numbers, - or _.');
    this.submit = pgButton('Create profile', 'primary', () => this.save(), 'plus');
    this.cancel = pgButton('Cancel', 'ghost', () => this.startCreate());
    const actions = pgEl('div', 'pg-actions');
    actions.append(this.submit, this.cancel);
    this.formCard.append(this.idField, pgField('Name', this.nameInput), pgField('Type', this.kindSelect), actions);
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
    this.formCard.querySelector('.pg-card-title').textContent = 'New profile';
    pgButtonContent(this.submit, 'Create profile', 'plus');
  },
  startEdit(profile) {
    this.editing = profile;
    this.nameInput.value = profile.display_name;
    this.kindSelect.value = profile.kind;
    this.idField.hidden = true;
    this.cancel.hidden = false;
    this.formCard.querySelector('.pg-card-title').textContent = 'Edit ' + profile.display_name;
    pgButtonContent(this.submit, 'Save changes', 'check');
    this.nameInput.focus();
  },
  save() {
    const name = this.nameInput.value.trim();
    if (!name) return pgToast('Enter a profile name first.', 'danger');
    if (this.editing) return this.saveEdit(name);
    const id = this.idInput.value.trim();
    if (!id) return pgToast('Enter a profile ID first.', 'danger');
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
  if (isActive) actions.push(pgBadge('Active', 'ok'));
  else actions.push(pgButton('Activate', 'secondary small', () => profilesSwitch(profile)));
  actions.push(pgIconButton('edit', 'Edit profile', () => PROFILES_PAGE.startEdit(profile)));
  if (!isActive) {
    actions.push(pgIconButton('trash', 'Delete profile', () => pgConfirm(
      'Delete profile ' + profile.display_name + '?',
      'All data in this profile will be permanently deleted.',
      'Delete',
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
  if (switched?.id === active) pgToast('Active profile: ' + switched.display_name, 'ok');
}

function profilesDraw() {
  const all = PROFILES_PAGE.profiles || [];
  if (!all.length) {
    PROFILES_PAGE.list.replaceChildren(pgEmpty('No profiles yet', 'Create your first profile below.', 'users'));
    return;
  }
  const q = PROFILES_PAGE.query || '';
  const filtered = all.filter(p =>
    !q || String(p.display_name || '').toLowerCase().includes(q) || String(p.id || '').toLowerCase().includes(q) || String(p.kind || '').toLowerCase().includes(q)
  );
  if (!filtered.length) {
    PROFILES_PAGE.list.replaceChildren(pgEmpty('No matching profiles', 'Try another keyword.', 'search'));
    return;
  }
  const slice = pgPageSlice(filtered, PROFILES_PAGE.page, PROFILES_PAGE.pageSize);
  PROFILES_PAGE.page = slice.page;
  const card = pgCard();
  card.append(pgSection('Your profiles', filtered.length), ...slice.items.map(profile => profilesRow(profile, PROFILES_PAGE.active)));
  card.append(pgPagerBar(slice, p => { PROFILES_PAGE.page = p; profilesDraw(); }, n => { PROFILES_PAGE.pageSize = n; PROFILES_PAGE.page = 1; profilesDraw(); }, [10, 20, 50]));
  PROFILES_PAGE.list.replaceChildren(card);
}

function profilesRender(result) {
  const wasCreating = PROFILES_PAGE.creating;
  PROFILES_PAGE.creating = false;
  if (!result || result.ok === false) {
    PROFILES_PAGE.switching = null;
    pgToast(String(result?.error || 'Failed to update profile.'), 'danger');
    return;
  }
  if (wasCreating) PROFILES_PAGE.startCreate();
  profilesAnnounceSwitch(result.active);
  PROFILES_PAGE.profiles = Array.isArray(result.profiles) ? result.profiles : [];
  PROFILES_PAGE.active = result.active || '';
  profilesDraw();
}

pgRegister(PROFILES_PAGE);
pgListen('profiles', profilesRender);
