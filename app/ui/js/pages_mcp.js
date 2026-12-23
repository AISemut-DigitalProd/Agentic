const MCP_CHECKING_TEXT = 'Memeriksa server…';

const MCP_PAGE = {
  name: 'mcp',
  group: 'system',
  icon: 'plug',
  title: 'Server MCP',
  description: 'Status server MCP yang terhubung dan impor dari agen lain.',
  servers: new Map(),
  checkingAll: false,
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    this.importBox = pgEl('div', 'pg-stack-list');
    view.actions.append(pgButton('Periksa semua', 'primary small', () => this.checkAll(), 'refresh'));
    view.body.append(this.list, this.buildImportCard());
  },
  buildImportCard() {
    const card = pgCard('Impor dari agen lain', 'Temukan server MCP yang sudah Anda atur di agen lain, tinjau, lalu impor.');
    card.append(pgButton('Cari server', 'secondary', () => send({ op: 'mcpImportDiscover' }), 'search'), this.importBox);
    return card;
  },
  checkAll() {
    this.checkingAll = true;
    this.list.replaceChildren(pgEl('span', 'pg-meta', MCP_CHECKING_TEXT));
    send({ op: 'mcpCheck' });
  },
  checkOne(name) {
    this.checkingAll = false;
    send({ op: 'mcpCheck', name });
  },
  open() { this.checkAll(); }
};

function mcpCountsText(server) {
  const parts = [server.tools.length + ' alat', server.resources.length + ' sumber', server.prompts.length + ' prompt'];
  return parts.join(' · ');
}

function mcpServerRow(server) {
  const badge = pgBadge(server.ok ? 'Terhubung' : 'Gagal', server.ok ? 'ok' : 'danger');
  const recheck = pgIconButton('refresh', 'Periksa server ini', () => MCP_PAGE.checkOne(server.name));
  return pgRow(server.name, server.ok ? mcpCountsText(server) : server.detail, [badge, recheck], 'plug');
}

function mcpRenderStatus(payload) {
  const incoming = Array.isArray(payload?.servers) ? payload.servers : [];
  if (MCP_PAGE.checkingAll) MCP_PAGE.servers.clear();
  incoming.forEach(server => MCP_PAGE.servers.set(server.name, server));
  const servers = [...MCP_PAGE.servers.values()];
  if (!servers.length) {
    MCP_PAGE.list.replaceChildren(pgEmpty('Belum ada server MCP', 'Tambahkan server MCP atau impor dari agen lain di bawah.', 'plug'));
    return;
  }
  const card = pgCard('Server terpasang');
  card.append(...servers.map(mcpServerRow));
  MCP_PAGE.list.replaceChildren(card);
}

pgRegister(MCP_PAGE);
pgListen('mcpStatus', mcpRenderStatus);
