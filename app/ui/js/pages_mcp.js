const MCP_CHECKING_TEXT = 'Checking servers…';
const MCP_CHECKING_BADGE = 'Checking…';
const MCP_DETAIL_TEXTS = { timeout: 'Server did not respond in time.' };

const MCP_PAGE = {
  name: 'mcp',
  group: 'system',
  icon: 'plug',
  title: 'MCP servers',
  description: 'Connected MCP server status and import from other agents.',
  servers: new Map(),
  setup(view) {
    this.view = view;
    this.list = pgEl('div', 'pg-stack-list');
    this.importBox = pgEl('div', 'pg-stack-list');
    view.actions.append(pgButton('Check all', 'primary small', () => this.checkAll(), 'refresh'));
    view.body.append(this.list, this.buildImportCard());
  },
  buildImportCard() {
    const card = pgCard('Import from other agents', 'Discover MCP servers configured in other agents, review, and import them.');
    card.append(pgButton('Scan servers', 'secondary', () => send({ op: 'mcpImportDiscover' }), 'search'), this.importBox);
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
  const parts = [server.tools.length + ' tools', server.resources.length + ' resources', server.prompts.length + ' prompts'];
  return parts.join(' · ');
}

function mcpDetailText(server) {
  if (server.ok) return mcpCountsText(server);
  return MCP_DETAIL_TEXTS[server.detail] || server.detail;
}

function mcpServerRow(server) {
  if (server.checking) return pgRow(server.name, MCP_CHECKING_TEXT, [pgBadge(MCP_CHECKING_BADGE, 'info')], 'plug');
  const badge = pgBadge(server.ok ? 'Connected' : 'Failed', server.ok ? 'ok' : 'danger');
  const recheck = pgIconButton('refresh', 'Check this server', () => MCP_PAGE.checkOne(server.name));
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
    MCP_PAGE.list.replaceChildren(pgEmpty('No MCP servers yet', 'Add an MCP server or import from another agent below.', 'plug'));
    return;
  }
  const card = pgCard('Installed servers');
  card.append(...servers.map(mcpServerRow));
  MCP_PAGE.list.replaceChildren(card);
}

pgRegister(MCP_PAGE);
pgListen('mcpPending', mcpRenderPending);
pgListen('mcpStatus', mcpRenderStatus);
