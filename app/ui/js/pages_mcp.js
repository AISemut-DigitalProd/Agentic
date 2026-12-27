const MCP_CHECKING_TEXT = 'Memeriksa server…';
const MCP_CHECKING_BADGE = 'Memeriksa…';
const MCP_DETAIL_TEXTS = { timeout: 'Server tidak merespons tepat waktu.' };

const MCP_PAGE = {
  name: 'mcp',
  group: 'system',
  icon: 'plug',
  title: 'Server MCP',
  description: 'Status server MCP yang terhubung dan impor dari agen lain.',
  servers: new Map(),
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
    this.servers.clear();
    this.list.replaceChildren(pgEl('span', 'pg-meta', MCP_CHECKING_TEXT));
    send({ op: 'mcpCheck' });
  },
  checkOne(name) {
    this.servers.set(name, { name, checking: true });
    mcpRenderList();
    send({ op: 'mcpCheck', name });
  },
  open() { this.checkAll(); }
};

function mcpCountsText(server) {
  const parts = [server.tools.length + ' alat', server.resources.length + ' sumber', server.prompts.length + ' prompt'];
  return parts.join(' · ');
}

function mcpDetailText(server) {
  if (server.ok) return mcpCountsText(server);
  return MCP_DETAIL_TEXTS[server.detail] || server.detail;
}

function mcpServerRow(server) {
  if (server.checking) return pgRow(server.name, MCP_CHECKING_TEXT, [pgBadge(MCP_CHECKING_BADGE, 'info')], 'plug');
  const badge = pgBadge(server.ok ? 'Terhubung' : 'Gagal', server.ok ? 'ok' : 'danger');
  const recheck = pgIconButton('refresh', 'Periksa server ini', () => MCP_PAGE.checkOne(server.name));
  return pgRow(server.name, mcpDetailText(server), [badge, recheck], 'plug');
}

function mcpRenderPending(payload) {
  const names = Array.isArray(payload?.names) ? payload.names : [];
  MCP_PAGE.servers.clear();
  names.forEach(name => MCP_PAGE.servers.set(name, { name, checking: true }));
  mcpRenderList();
}

function mcpRenderStatus(payload) {
  const incoming = Array.isArray(payload?.servers) ? payload.servers : [];
  incoming.forEach(server => MCP_PAGE.servers.set(server.name, server));
  mcpRenderList();
}

function mcpRenderList() {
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
pgListen('mcpPending', mcpRenderPending);
pgListen('mcpStatus', mcpRenderStatus);
