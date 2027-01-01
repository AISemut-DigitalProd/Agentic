function mcpImportGroups(servers) {
  const groups = new Map();
  servers.forEach(server => {
    const names = groups.get(server.source) || [];
    names.push(server.name);
    groups.set(server.source, names);
  });
  return groups;
}

function mcpImportReview(servers) {
  const nodes = [];
  mcpImportGroups(servers).forEach((names, source) => {
    nodes.push(pgSection(source, names.length));
    nodes.push(...names.map(name => pgRow(name, null, [], 'plug')));
  });
  nodes.push(pgButton('Import ' + servers.length + ' server(s)', 'primary', () => {
    pgConfirm('Import MCP servers?', 'Servers above will be added to MochiAgent. Existing ones are skipped.', 'Import', () => send({ op: 'mcpImport' }), 'primary');
  }, 'download'));
  return nodes;
}

function mcpImportRenderDiscovered(payload) {
  const servers = Array.isArray(payload?.servers) ? payload.servers : [];
  if (!servers.length) {
    MCP_PAGE.importBox.replaceChildren(pgEmpty('No servers found', 'No MCP configs found in other agents.', 'search'));
    return;
  }
  MCP_PAGE.importBox.replaceChildren(...mcpImportReview(servers));
}

function mcpImportResultRow(title, names, tone) {
  return pgRow(title, names.join(', ') || '-', [pgBadge(String(names.length), tone)]);
}

function mcpImportRenderResult(result) {
  if (!result || result.ok === false) {
    MCP_PAGE.importBox.replaceChildren(pgEl('div', 'pg-status pg-error', 'Import failed.'));
    return;
  }
  MCP_PAGE.importBox.replaceChildren(
    mcpImportResultRow('Imported', result.imported, 'ok'),
    mcpImportResultRow('Skipped (existing)', result.skipped, 'info'),
    mcpImportResultRow('Failed', result.failed, 'danger')
  );
  MCP_PAGE.checkAll();
}

pgListen('mcpImportDiscovered', mcpImportRenderDiscovered);
pgListen('mcpImportResult', mcpImportRenderResult);
