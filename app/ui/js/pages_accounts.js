const ACCOUNTS_PAGE = {
  name: 'accounts',
  group: 'safety',
  icon: 'key',
  title: 'Signed-in accounts',
  description: 'Sites where you are signed in. Risky actions on these sites always ask permission.',
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildAddCard(), this.list);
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

function accountsRender(result) {
  const failed = result?.ok === false;
  if (failed) pgToast(String(result.error || 'Failed to update account.'), 'danger');
  accountsSettleDraft(failed);
  const sites = result?.sites || [];
  if (!sites.length) {
    ACCOUNTS_PAGE.list.replaceChildren(pgEmpty('No sites yet', 'Add sites where you are signed in.', 'key'));
    return;
  }
  const card = pgCard('Signed-in sites');
  card.append(...sites.map(accountsRow));
  ACCOUNTS_PAGE.list.replaceChildren(card);
}

pgRegister(ACCOUNTS_PAGE);
pgListen('accounts', accountsRender);
