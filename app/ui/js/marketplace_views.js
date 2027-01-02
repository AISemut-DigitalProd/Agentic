const MK_DEFAULT_SIZES = [12, 24, 48];
const MK_SRC_LABELS = {
  antigravity: 'Antigravity',
  codex: 'Codex',
  'mcp-registry': 'MCP Registry'
};

function mkMonogram(name) {
  const parts = String(name || 'PL').replace(/[^a-zA-Z0-9\s-]/g, ' ').split(/[\s-]+/).filter(Boolean);
  if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase();
  return String(parts[0] || 'PL').slice(0, 2).toUpperCase();
}

function mkStatusPill(label, tone) {
  return pgEl('span', 'mk-status' + (tone ? ' ' + tone : ''), label);
}

function mkChip(text, cls) {
  const el = pgEl('span', 'mk-chip' + (cls ? ' ' + cls : ''), text);
  el.title = text;
  return el;
}

function mkLinkButton(label, url, icon) {
  const btn = pgEl('button', 'mk-link-btn');
  btn.type = 'button';
  btn.title = url;
  btn.innerHTML = uiIcon(icon, 12);
  btn.append(pgEl('span', '', label));
  btn.onclick = () => send({ op: 'marketplaceOpenExternal', url });
  return btn;
}

function mkCard(title, subtitle, sourceClass, statusText, statusTone, desc, chips, leftNodes, rightButtons) {
  const card = pgEl('article', 'mk-card' + (sourceClass ? ' src-' + sourceClass : ''));
  const top = pgEl('div', 'mk-card-top');
  const avatar = pgEl('span', 'mk-avatar' + (sourceClass ? ' src-' + sourceClass : ''), mkMonogram(title));
  const titleWrap = pgEl('div', 'mk-title-wrap');
  const tEl = pgEl('h4', 'mk-card-title', title);
  tEl.title = title;
  titleWrap.append(tEl);
  if (subtitle) {
    const sEl = pgEl('span', 'mk-card-sub', subtitle);
    sEl.title = subtitle;
    titleWrap.append(sEl);
  }
  top.append(avatar, titleWrap, mkStatusPill(statusText, statusTone));

  const descEl = pgEl('div', 'mk-card-desc', desc || 'No description provided.');
  descEl.title = desc || '';
  const metaRow = pgEl('div', 'mk-meta-row');
  (chips || []).forEach(c => metaRow.append(c));

  const foot = pgEl('div', 'mk-card-foot');
  const links = pgEl('div', 'mk-links');
  (leftNodes || []).forEach(n => links.append(n));
  const acts = pgEl('div', 'pg-actions');
  (rightButtons || []).forEach(b => acts.append(b));
  foot.append(links, acts);

  card.append(top, descEl);
  if (chips && chips.length) card.append(metaRow);
  card.append(foot);
  return card;
}

function mkPluginMatches(p, q, source, state) {
  if (source !== 'all' && p.source !== source) return false;
  const installable = p.compat === 'compatible' || p.compat === 'needs-auth' || p.compat === 'open-source';
  if (state === 'installed' && !p.installed) return false;
  if (state === 'missing' && p.installed) return false;
  if (state === 'installable' && !installable) return false;
  if (state === 'oss' && !['MIT', 'Apache-2.0', 'BSD-2-Clause', 'BSD-3-Clause', 'MCP Registry'].includes(p.license)) return false;
  if (!q) return true;
  const hay = [p.displayName, p.name, p.author, p.description, p.license, p.category, p.source, ...(p.keywords || [])].join(' ').toLowerCase();
  return hay.includes(q);
}

function mkPluginStatus(p, mcpInstalled) {
  if (p.compat === 'runtime-only') return ['Runtime only', 'warn'];
  if (p.installed || mcpInstalled) return ['Installed', 'ok'];
  if (p.needsAuth) return ['Needs Auth', 'warn'];
  if (p.compat === 'compatible') return ['Compatible', 'ok'];
  if (p.compat === 'open-source') return ['Open Source', 'info'];
  return ['External', ''];
}

function mkRenderPlugins(host, plugins, localMcps, query, source, state, pager) {
  const q = query.toLowerCase();
  const filtered = (plugins || []).filter(p => mkPluginMatches(p, q, source, state));
  if (!filtered.length) {
    host.replaceChildren(pgEmpty('No matching plugins', 'Try another filter, keyword, or click Sync Online.', 'layers'));
    return;
  }
  const localNames = new Set((localMcps || []).map(m => String(m.name || '').toLowerCase()));
  const slice = pgPageSlice(filtered, pager.page, pager.pageSize);
  const grid = pgEl('div', 'mk-grid');
  slice.items.forEach(p => {
    const mcpInstalled = p.source === 'mcp-registry' && localNames.has(String(p.name || '').toLowerCase());
    const [stLabel, stTone] = mkPluginStatus(p, mcpInstalled);
    const subParts = [p.author || MK_SRC_LABELS[p.source] || p.source];
    if (p.version) subParts.push('v' + p.version);
    const chips = [mkChip(MK_SRC_LABELS[p.source] || p.source, 'src')];
    if (p.license) chips.push(mkChip(p.license, 'lic'));
    if (p.skillCount > 0) chips.push(mkChip(p.skillCount + ' skill' + (p.skillCount > 1 ? 's' : '')));
    if (p.mcpCount > 0) chips.push(mkChip(p.mcpCount + ' MCP'));
    if (p.category) chips.push(mkChip(p.category));

    const links = [];
    if (p.repoUrl) links.push(mkLinkButton('Repo', p.repoUrl, 'link'));
    if (p.homepage && p.homepage !== p.repoUrl) links.push(mkLinkButton('Docs', p.homepage, 'globe'));

    const btns = [];
    if (p.compat === 'runtime-only') {
      btns.push(mkChip('Codex only'));
    } else if (p.source === 'mcp-registry' && (p.remoteMcpUrl || p.mcpCommand)) {
      if (mcpInstalled) btns.push(pgBadge('Active MCP', 'ok'));
      else {
        btns.push(pgButton('Add MCP', 'primary small', () => send({
          op: 'marketplaceInstallMcp',
          name: p.name,
          command: p.mcpCommand,
          args: p.mcpArgs || [],
          url: p.remoteMcpUrl
        }), 'plus'));
      }
    } else if (p.localPath && p.skillCount > 0) {
      btns.push(pgButton('Import Skills', 'primary small', () => send({
        op: 'marketplaceInstallPlugin',
        name: p.name,
        localPath: p.localPath
      }), 'download'));
      if (p.remoteMcpUrl || p.mcpCommand) {
        const already = localNames.has(String(p.name || '').toLowerCase());
        btns.push(already
          ? pgBadge('MCP On', 'ok')
          : pgButton('+ MCP', 'secondary small', () => send({
            op: 'marketplaceInstallMcp',
            name: p.name,
            command: p.mcpCommand,
            args: p.mcpArgs || [],
            url: p.remoteMcpUrl
          })));
      }
    } else if (p.rawSkillUrl) {
      if (p.installed) btns.push(pgBadge('Installed', 'ok'));
      else {
        btns.push(pgButton('Install Skill', 'primary small', () => send({
          op: 'marketplaceInstallPlugin',
          name: p.name,
          rawSkillUrl: p.rawSkillUrl
        }), 'plus'));
      }
    } else if (p.repoUrl && p.compat === 'open-source') {
      btns.push(pgButton('Try Import', 'secondary small', () => send({
        op: 'marketplaceInstallPlugin',
        name: p.name,
        repoUrl: p.repoUrl
      }), 'download'));
    } else if (p.remoteMcpUrl || p.mcpCommand) {
      btns.push(pgButton('Add MCP', 'secondary small', () => send({
        op: 'marketplaceInstallMcp',
        name: p.name,
        command: p.mcpCommand,
        args: p.mcpArgs || [],
        url: p.remoteMcpUrl
      }), 'plus'));
    }
    grid.append(mkCard(p.displayName || p.name, subParts.join(' · '), p.source, stLabel, stTone, p.description, chips, links, btns));
  });
  host.replaceChildren(grid, pgPagerBar(slice, pager.onPage, pager.onSize, MK_DEFAULT_SIZES));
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
    const chips = [mkChip(s.source || 'obsidian', 'src')];
    if (s.category) chips.push(mkChip(s.category));
    grid.append(mkCard(s.name, s.source || 'Obsidian Hub', s.source === 'hermes-ops' ? 'antigravity' : '', s.installed ? 'Installed' : 'Skill', s.installed ? 'ok' : 'info', s.description, chips, [], btns));
  });
  host.replaceChildren(grid, pgPagerBar(slice, pager.onPage, pager.onSize, MK_DEFAULT_SIZES));
}

function mkRenderInstalled(host, skills, query, pager) {
  const q = query.toLowerCase();
  const filtered = (skills || []).filter(s => !q || s.name.toLowerCase().includes(q) || (s.description || '').toLowerCase().includes(q));
  if (!filtered.length) {
    host.replaceChildren(pgEmpty('No installed skills yet', 'Install skills in 1 click from Plugins Catalog or Discover.', 'star'));
    return;
  }
  const slice = pgPageSlice(filtered, pager.page, pager.pageSize);
  const grid = pgEl('div', 'mk-grid');
  slice.items.forEach(s => {
    const btns = [
      pgButton('Edit', 'secondary small', () => send({ op: 'marketplacePreviewSkill', name: s.name, path: '' }), 'edit'),
      pgIconButton('trash', 'Delete skill', () => pgConfirm('Delete skill?', 'Remove "' + s.name + '"?', 'Delete', () => send({ op: 'marketplaceDeleteSkill', name: s.name })), 'danger')
    ];
    const chips = [mkChip(s.provenance || 'local', 'src')];
    if (s.importedFrom) chips.push(mkChip(s.importedFrom));
    grid.append(mkCard(s.name, s.importedFrom || 'MochiAgent', 'codex', 'Active', 'ok', s.description, chips, [], btns));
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
    const label = m.installed ? (m.enabled ? 'Active' : 'Disabled') : (m.category || 'MCP');
    const transport = m.url ? 'HTTP MCP' : ('stdio · ' + (m.command || ''));
    const chips = [mkChip(transport, 'lic')];
    if (m.category) chips.push(mkChip(m.category));
    grid.append(mkCard(m.name, m.url || ('stdio · ' + (m.command || 'local')), 'mcp-registry', label, tone, m.description, chips, [], btns));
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
