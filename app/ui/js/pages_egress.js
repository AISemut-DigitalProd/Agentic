const EGRESS_HOST_SEPARATOR = /[\s,]+/;
const EGRESS_HOST_JOINER = ', ';

const EGRESS_PAGE = {
  name: 'egress',
  group: 'safety',
  icon: 'globe',
  title: 'Egress',
  description: 'Restrict which sites are allowed to receive each secret (API key).',
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildAddCard(), this.list);
  },
  buildAddCard() {
    const card = pgCard('Add or edit rule', 'Secrets are only sent to listed hosts.');
    this.secret = pgInput('text', 'mis. OPENAI_API_KEY');
    this.hosts = pgInput('text', 'api.openai.com, example.com');
    card.append(
      pgField('Secret name', this.secret),
      pgField('Allowed hosts', this.hosts, 'Separate with commas.'),
      pgButton('Save rule', 'primary', () => this.save(), 'check')
    );
    return card;
  },
  save() {
    const secret = this.secret.value.trim();
    const hosts = egressParseHosts(this.hosts.value);
    if (!secret || !hosts.length) return pgToast('Enter a secret name and at least one host.', 'danger');
    send({ op: 'egressSet', secret, hosts });
    this.secret.value = '';
    this.hosts.value = '';
  },
  edit(secret, hosts) {
    this.secret.value = secret;
    this.hosts.value = hosts.join(EGRESS_HOST_JOINER);
    this.hosts.focus();
  },
  open() { send({ op: 'egressList' }); }
};

function egressParseHosts(text) {
  return text.split(EGRESS_HOST_SEPARATOR).filter(Boolean);
}

function egressRuleRow(secret, hosts) {
  const actions = [
    pgIconButton('edit', 'Edit rule', () => EGRESS_PAGE.edit(secret, hosts)),
    pgIconButton('trash', 'Revoke rule', () => pgConfirm(
      'Revoke rule ' + secret + '?',
      'This secret will no longer be restricted to specific hosts.',
      'Revoke',
      () => send({ op: 'egressRevoke', secret })
    ), 'danger')
  ];
  return pgRow(secret, hosts.join(EGRESS_HOST_JOINER), actions, 'key');
}

function egressRender(policy) {
  const entries = Object.entries(policy?.rules || {});
  if (!entries.length) {
    EGRESS_PAGE.list.replaceChildren(pgEmpty('No rules yet', 'Add rules so secrets are only sent to trusted sites.', 'globe'));
    return;
  }
  const card = pgCard('Active rules');
  card.append(...entries.map(([secret, hosts]) => egressRuleRow(secret, hosts)));
  EGRESS_PAGE.list.replaceChildren(card);
}

pgRegister(EGRESS_PAGE);
pgListen('egressPolicy', egressRender);
