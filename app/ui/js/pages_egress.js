const EGRESS_HOST_SEPARATOR = /[\s,]+/;
const EGRESS_HOST_JOINER = ', ';

const EGRESS_PAGE = {
  name: 'egress',
  group: 'safety',
  icon: 'globe',
  title: 'Egress',
  description: 'Batasi situs mana yang boleh menerima setiap rahasia (API key).',
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    view.body.append(this.buildAddCard(), this.list);
  },
  buildAddCard() {
    const card = pgCard('Tambah atau ubah aturan', 'Rahasia hanya dikirim ke situs yang tercantum.');
    this.secret = pgInput('text', 'mis. OPENAI_API_KEY');
    this.hosts = pgInput('text', 'api.openai.com, example.com');
    card.append(
      pgField('Nama rahasia', this.secret),
      pgField('Situs yang diizinkan', this.hosts, 'Pisahkan dengan koma.'),
      pgButton('Simpan aturan', 'primary', () => this.save(), 'check')
    );
    return card;
  },
  save() {
    const secret = this.secret.value.trim();
    const hosts = egressParseHosts(this.hosts.value);
    if (!secret || !hosts.length) return pgToast('Isi nama rahasia dan minimal satu situs.', 'danger');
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
    pgIconButton('edit', 'Ubah aturan', () => EGRESS_PAGE.edit(secret, hosts)),
    pgIconButton('trash', 'Cabut aturan', () => pgConfirm(
      'Cabut aturan ' + secret + '?',
      'Rahasia ini tidak lagi dibatasi ke situs tertentu.',
      'Cabut',
      () => send({ op: 'egressRevoke', secret })
    ), 'danger')
  ];
  return pgRow(secret, hosts.join(EGRESS_HOST_JOINER), actions, 'key');
}

function egressRender(policy) {
  const entries = Object.entries(policy?.rules || {});
  if (!entries.length) {
    EGRESS_PAGE.list.replaceChildren(pgEmpty('Belum ada aturan', 'Tambahkan aturan agar rahasia hanya dikirim ke situs tepercaya.', 'globe'));
    return;
  }
  const card = pgCard('Aturan aktif');
  card.append(...entries.map(([secret, hosts]) => egressRuleRow(secret, hosts)));
  EGRESS_PAGE.list.replaceChildren(card);
}

pgRegister(EGRESS_PAGE);
pgListen('egressPolicy', egressRender);
