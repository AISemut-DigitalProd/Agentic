const ACCOUNTS_PAGE = {
  name: 'accounts',
  group: 'safety',
  icon: 'key',
  title: 'Akun login',
  description: 'Situs tempat Anda sudah login. Aksi berisiko di situs ini selalu minta izin.',
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildAddCard(), this.list);
  },
  buildAddCard() {
    const card = pgCard('Tambah situs', 'Cukup nama situs, mis. mail.google.com, atau alamat lengkapnya.');
    this.site = pgInput('text', 'contoh.com');
    card.append(
      pgField('Situs', this.site),
      pgButton('Tambah situs', 'primary', () => this.add(), 'plus')
    );
    return card;
  },
  add() {
    const site = this.site.value.trim();
    if (!site) return pgToast('Isi nama situs dulu.', 'danger');
    this.pendingSite = site;
    send({ op: 'accountsAdd', site });
  },
  open() { send({ op: 'accountsList' }); }
};

function accountsRow(site) {
  const remove = pgIconButton('trash', 'Hapus situs', () => pgConfirm(
    'Hapus ' + site + '?',
    'Situs ini tidak lagi dianggap akun yang sudah login.',
    'Hapus',
    () => send({ op: 'accountsRemove', site })
  ), 'danger');
  return pgRow(site, 'Aksi berisiko selalu minta izin', [remove], 'globe');
}

function accountsSettleDraft(failed) {
  if (!failed && ACCOUNTS_PAGE.pendingSite === ACCOUNTS_PAGE.site.value.trim()) ACCOUNTS_PAGE.site.value = '';
  ACCOUNTS_PAGE.pendingSite = null;
}

function accountsRender(result) {
  const failed = result?.ok === false;
  if (failed) pgToast(String(result.error || 'Gagal memproses akun.'), 'danger');
  accountsSettleDraft(failed);
  const sites = result?.sites || [];
  if (!sites.length) {
    ACCOUNTS_PAGE.list.replaceChildren(pgEmpty('Belum ada situs', 'Tambahkan situs tempat Anda sudah login.', 'key'));
    return;
  }
  const card = pgCard('Situs login');
  card.append(...sites.map(accountsRow));
  ACCOUNTS_PAGE.list.replaceChildren(card);
}

pgRegister(ACCOUNTS_PAGE);
pgListen('accounts', accountsRender);
