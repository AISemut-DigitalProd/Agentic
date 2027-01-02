const MK_DEFAULT_SIZES = [12, 24, 48];

function mkCard(title, badgeText, badgeTone, desc, leftMeta, rightButtons) {
  const card = pgEl('div', 'mk-card');
  const head = pgEl('div', 'mk-card-head');
  head.append(pgEl('span', 'mk-card-title', title), pgBadge(badgeText, badgeTone));
  const foot = pgEl('div', 'mk-card-foot');
  const acts = pgEl('div', 'pg-actions');
  acts.append(...rightButtons);
  foot.append(pgEl('span', 'pg-meta', leftMeta), acts);
  card.append(head, pgEl('div', 'mk-card-desc', desc || 'No description.'), foot);
  return card;
}

function mkRenderDiscover(host, skills, query, category, pager) {
  const q = query.toLowerCase();
  const filtered = (skills || []).filter(s => {
    if (category !== 'All' && s.category !== category) return false;
    return !q || s.name.toLowerCase().includes(q) || (s.description || '').toLowerCase().includes(q);
  });
  if (!filtered.length) {
    host.replaceChildren(pgEmpty('No matching skills', 'Try another search keyword or category.', 'search'));
    return;
  }
  const slice = pgPageSlice(filtered, pager.page, pager.pageSize);
  const grid = pgEl('div', 'mk-grid');
  slice.items.forEach(s => {
    const btns = [
      pgButton('Preview', 'ghost small', () => send({ op: 'marketplacePreviewSkill', name: s.name, path: s.path }))
    ];
    if (s.installed) btns.push(pgBadge('Installed', 'ok'));
    else btns.push(pgButton('Install', 'primary small', () => send({ op: 'marketplaceInstallSkill', name: s.name, path: s.path }), 'plus'));
    grid.append(mkCard(s.name, s.category, 'info', s.description, s.source, btns));
  });
  host.replaceChildren(grid, pgPagerBar(slice, pager.onPage, pager.onSize, MK_DEFAULT_SIZES));
}

function mkRenderInstalled(host, skills, query, pager) {
  const q = query.toLowerCase();
  const filtered = (skills || []).filter(s => !q || s.name.toLowerCase().includes(q) || (s.description || '').toLowerCase().includes(q));
  if (!filtered.length) {
    host.replaceChildren(pgEmpty('No installed skills yet', 'Install skills in 1 click from the Discover tab.', 'star'));
    return;
  }
  const slice = pgPageSlice(filtered, pager.page, pager.pageSize);
  const grid = pgEl('div', 'mk-grid');
  slice.items.forEach(s => {
    const btns = [
      pgButton('Edit', 'secondary small', () => send({ op: 'marketplacePreviewSkill', name: s.name, path: '' }), 'edit'),
      pgIconButton('trash', 'Delete skill', () => pgConfirm('Delete skill?', 'Remove "' + s.name + '"?', 'Delete', () => send({ op: 'marketplaceDeleteSkill', name: s.name })), 'danger')
    ];
    grid.append(mkCard(s.name, s.provenance || 'local', 'acc', s.description, s.importedFrom || 'MochiAgent', btns));
  });
  host.replaceChildren(grid, pgPagerBar(slice, pager.onPage, pager.onSize, MK_DEFAULT_SIZES));
}

function mkRenderMemory(host, memories, query, pager) {
  const q = query.toLowerCase();
  const addCard = pgCard('Add memory entry', 'Store durable preferences or facts for MochiAgent and optionally sync to Obsidian Vault.');
  const target = pgEl('select', 'pg-input');
  target.replaceChildren(
    Object.assign(pgEl('option', '', 'Curated Memory (MEMORY.md)'), { value: 'memory' }),
    Object.assign(pgEl('option', '', 'User Profile (USER.md)'), { value: 'user' })
  );
  const input = pgInput('text', 'Fact, preference, or workflow rule...');
  const syncObs = pgToggle('Also save to Obsidian Vault', 'Writes a redacted shared memory note visible across all agents.');
  syncObs.input.checked = true;
  const row = pgEl('div', 'hb-add');
  row.append(input, pgButton('Add', 'primary', () => {
    const text = input.value.trim();
    if (!text) return pgToast('Enter memory text first.', 'danger');
    send({ op: 'marketplaceAddMemory', target: target.value, text, syncObsidian: syncObs.input.checked });
    input.value = '';
  }, 'plus'));
  addCard.append(pgField('Target', target), row, syncObs.row);
  const listCard = pgCard('Stored memories', 'Click remove to delete an entry.');
  const entries = [
    ...(memories?.memory || []).map(t => ({ target: 'memory', text: t })),
    ...(memories?.user || []).map(t => ({ target: 'user', text: t }))
  ].filter(e => !q || e.text.toLowerCase().includes(q));
  if (!entries.length) listCard.append(pgEmpty('No memory entries', 'Add a memory above or ask MochiAgent to remember.', 'brain'));
  else {
    const slice = pgPageSlice(entries, pager.page, pager.pageSize);
    slice.items.forEach(e => {
      listCard.append(pgRow(e.text, e.target === 'user' ? 'USER.md' : 'MEMORY.md', [
        pgBadge(e.target, e.target === 'user' ? 'info' : 'acc'),
        pgIconButton('trash', 'Remove', () => send({ op: 'marketplaceRemoveMemory', target: e.target, text: e.text }), 'danger')
      ], 'brain'));
    });
    listCard.append(pgPagerBar(slice, pager.onPage, pager.onSize, MK_DEFAULT_SIZES));
  }
  host.replaceChildren(addCard, listCard);
}

function mkRenderMcp(host, catalog, local, query, pager) {
  const q = query.toLowerCase();
  const filtered = (catalog || []).filter(m => !q || m.name.toLowerCase().includes(q) || (m.description || '').toLowerCase().includes(q));
  const slice = pgPageSlice(filtered, pager.page, pager.pageSize);
  const grid = pgEl('div', 'mk-grid');
  slice.items.forEach(m => {
    const btns = [];
    if (m.installed) {
      btns.push(pgButton(m.enabled ? 'Disable' : 'Enable', 'secondary small', () => send({ op: 'marketplaceToggleMcp', name: m.name, enabled: !m.enabled })));
      btns.push(pgIconButton('trash', 'Remove MCP', () => send({ op: 'marketplaceRemoveMcp', name: m.name }), 'danger'));
    } else {
      btns.push(pgButton('Install', 'primary small', () => send({ op: 'marketplaceInstallMcp', name: m.name, command: m.command, args: m.args, url: m.url }), 'plus'));
    }
    const tone = m.installed ? (m.enabled ? 'ok' : 'warn') : 'info';
    const label = m.installed ? (m.enabled ? 'Active' : 'Disabled') : m.category;
    grid.append(mkCard(m.name, label, tone, m.description, m.url ? 'HTTP MCP' : ('stdio · ' + (m.command || '')), btns));
  });
  const nodes = filtered.length
    ? [grid, pgPagerBar(slice, pager.onPage, pager.onSize, MK_DEFAULT_SIZES)]
    : [pgEmpty('No matching MCP servers', 'Try another keyword.', 'search')];
  const localOnly = (local || []).filter(s => !catalog.some(c => c.name.toLowerCase() === s.name.toLowerCase()) && (!q || s.name.toLowerCase().includes(q)));
  if (localOnly.length) {
    const card = pgCard('Other configured MCP servers', 'Active in MochiAgent mcp.json.');
    localOnly.forEach(s => card.append(pgRow(s.name, s.transport + ' · ' + s.target, [
      pgButton(s.enabled ? 'Disable' : 'Enable', 'secondary small', () => send({ op: 'marketplaceToggleMcp', name: s.name, enabled: !s.enabled })),
      pgIconButton('trash', 'Remove', () => send({ op: 'marketplaceRemoveMcp', name: s.name }), 'danger')
    ], 'plug')));
    nodes.push(card);
  }
  host.replaceChildren(...nodes);
}
