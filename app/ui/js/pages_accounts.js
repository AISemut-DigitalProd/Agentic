const ACCOUNTS_PAGE = {
  name: 'accounts',
  group: 'safety',
  icon: 'key',
  title: 'Signed-in accounts',
  description: 'Sites where you are signed in. Risky actions on these sites always ask permission.',
  sites: [],
  query: '',
  page: 1,
  pageSize: 10,
  setup(view) {
    this.view = view;
    this.search = pgInput('search', 'Search signed-in sites…');
    this.search.oninput = () => { this.query = this.search.value.trim().toLowerCase(); this.page = 1; accountsDraw(); };
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildAddCard(), this.search, this.list);
  },
  buildAddCard() {
    const card = pgCard('Add site', 'Enter a hostname like mail.google.com or its full URL.');
    this.site = pgInput('text', 'example.com');
    card.append(
      pgField('Site', this.site),
      pgButton('Add site', 'primary', () => this.add(), 'plus')
    );
    return card;
  },
  add() {
    const site = this.site.value.trim();
    if (!site) return pgToast('Enter a site name first.', 'danger');
    this.pendingSite = site;
    send({ op: 'accountsAdd', site });
  },
  open() { send({ op: 'accountsList' }); }
};

function accountsRow(site) {
  const remove = pgIconButton('trash', 'Remove site', () => pgConfirm(
    'Remove ' + site + '?',
    'This site will no longer be treated as a signed-in account.',
    'Remove',
    () => send({ op: 'accountsRemove', site })
  ), 'danger');
  return pgRow(site, 'Risky actions always ask permission', [remove], 'globe');
}

function accountsSettleDraft(failed) {
  if (!failed && ACCOUNTS_PAGE.pendingSite === ACCOUNTS_PAGE.site.value.trim()) ACCOUNTS_PAGE.site.value = '';
  ACCOUNTS_PAGE.pendingSite = null;
}

function accountsDraw() {
  const sites = ACCOUNTS_PAGE.sites || [];
  if (!sites.length) {
    ACCOUNTS_PAGE.list.replaceChildren(pgEmpty('No sites yet', 'Add sites where you are signed in.', 'key'));
    return;
  }
  const q = ACCOUNTS_PAGE.query || '';
  const filtered = sites.filter(s => !q || String(s).toLowerCase().includes(q));
  if (!filtered.length) {
    ACCOUNTS_PAGE.list.replaceChildren(pgEmpty('No matching sites', 'Try another keyword.', 'search'));
    return;
  }
  const slice = pgPageSlice(filtered, ACCOUNTS_PAGE.page, ACCOUNTS_PAGE.pageSize);
  ACCOUNTS_PAGE.page = slice.page;
  const card = pgCard();
  card.append(pgSection('Signed-in sites', filtered.length), ...slice.items.map(accountsRow));
  card.append(pgPagerBar(slice, p => { ACCOUNTS_PAGE.page = p; accountsDraw(); }, n => { ACCOUNTS_PAGE.pageSize = n; ACCOUNTS_PAGE.page = 1; accountsDraw(); }, [10, 20, 50]));
  ACCOUNTS_PAGE.list.replaceChildren(card);
}

function accountsRender(result) {
  const failed = result?.ok === false;
  if (failed) pgToast(String(result.error || 'Failed to update account.'), 'danger');
  accountsSettleDraft(failed);
  ACCOUNTS_PAGE.sites = Array.isArray(result?.sites) ? result.sites : [];
  accountsDraw();
}

pgRegister(ACCOUNTS_PAGE);
pgListen('accounts', accountsRender);
