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
  nodes.push(pgButton('Impor ' + servers.length + ' server', 'primary', () => {
    pgConfirm('Impor server MCP?', 'Server di atas ditambahkan ke konfigurasi AISemut. Yang sudah ada dilewati.', 'Impor', () => send({ op: 'mcpImport' }), 'primary');
  }, 'download'));
  return nodes;
}

function mcpImportRenderDiscovered(payload) {
  const servers = Array.isArray(payload?.servers) ? payload.servers : [];
  if (!servers.length) {
    MCP_PAGE.importBox.replaceChildren(pgEmpty('Tidak ada server ditemukan', 'Belum ada konfigurasi MCP di agen lain.', 'search'));
    return;
  }
  MCP_PAGE.importBox.replaceChildren(...mcpImportReview(servers));
}

function mcpImportResultRow(title, names, tone) {
  return pgRow(title, names.join(', ') || '-', [pgBadge(String(names.length), tone)]);
}

function mcpImportRenderResult(result) {
  if (!result || result.ok === false) {
    MCP_PAGE.importBox.replaceChildren(pgEl('div', 'pg-status pg-error', 'Impor gagal.'));
    return;
  }
  MCP_PAGE.importBox.replaceChildren(
    mcpImportResultRow('Berhasil diimpor', result.imported, 'ok'),
    mcpImportResultRow('Dilewati (sudah ada)', result.skipped, 'info'),
    mcpImportResultRow('Gagal', result.failed, 'danger')
  );
  MCP_PAGE.checkAll();
}

pgListen('mcpImportDiscovered', mcpImportRenderDiscovered);
pgListen('mcpImportResult', mcpImportRenderResult);
