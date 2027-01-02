function idePaletteCommands(actions) {
  const isFull = document.body.classList.contains('ide-full');
  const cmds = [
    { label: 'Project: New Code Project…', hint: 'Scaffold Web / Node / Python / Rust', run: () => ideOpenNewProjectModal() },
    { label: 'View: Back to Home', hint: '', run: () => ideGoHome() },
    { label: isFull ? 'View: Exit Full IDE Mode' : 'View: Enter Full IDE Mode', hint: '⌘\\', run: () => isFull ? ideExitFullMode() : ideEnterFullMode() },
    { label: 'View: Toggle Explorer Sidebar', hint: '⌘B', run: () => { ideState.sidebarOpen = !ideState.sidebarOpen; ideRenderPage(); } },
    { label: 'View: Toggle Bottom Terminal Drawer', hint: '⌘J', run: () => { ideState.drawerOpen = !ideState.drawerOpen; ideRenderPage(); } },
    { label: 'View: Toggle Project Chat Panel', hint: '⌘⇧L', run: () => ideToggleChat() },
    { label: 'Search: Find in Files', hint: '⌘⇧F', run: () => { ideState.sidebarOpen = true; ideState.activity = 'search'; ideRenderPage(); setTimeout(() => document.getElementById('ide-search-input')?.focus(), 20); } },
    { label: 'Git: Source Control & Diff', hint: '⌘⇧G', run: () => { ideState.sidebarOpen = true; ideState.activity = 'git'; ideSend({ op: 'ideGitStatus' }); ideRenderPage(); } },
    { label: 'Go to Symbol in Workspace', hint: '⌘P', run: () => { ideState.sidebarOpen = true; ideState.activity = 'symbols'; ideSend({ op: 'ideSymbols', query: '' }); ideRenderPage(); } },
    { label: 'File: New File…', hint: '', run: () => idePromptModal({ title: 'New File', placeholder: 'src/app.js', okLabel: 'Create', onSubmit: p => ideSend({ op: 'ideCreateFile', path: p }) }) },
    { label: 'File: New Folder…', hint: '', run: () => idePromptModal({ title: 'New Folder', placeholder: 'src/components', okLabel: 'Create', onSubmit: p => ideSend({ op: 'ideCreateFolder', path: p }) }) },
    { label: 'File: Save Active File (Checkpoint)', hint: '⌘S', run: () => actions?.saveActive?.() },
    { label: 'File: Toggle Auto Save', hint: ideState.autoSave ? 'on' : 'off', run: () => ideToggleAutoSave() },
    { label: 'AI: Inline Edit Active File', hint: '⌘I', run: () => { ideState.inlineOpen = true; ideRenderPage(); setTimeout(() => document.getElementById('ide-inline-input')?.focus(), 20); } },
    { label: 'Run: Start Dev Server / Run Project', hint: '', run: () => actions?.runProject?.() },
    { label: 'Diagnostics: Run Workspace Check', hint: '', run: () => { ideState.drawerOpen = true; ideState.drawerTab = 'problems'; ideSend({ op: 'ideDiagnostics', path: '' }); ideRenderPage(); } },
    { label: 'View: Go to Line…', hint: '⌘G', run: () => actions?.goToLine?.() },
    { label: 'Explorer: Collapse All Folders', hint: '', run: () => actions?.collapseAll?.() },
    { label: 'Explorer: Refresh Workspace', hint: '', run: () => ideSend({ op: 'idePage' }) },
    { label: 'Shadow: Undo Last Checkpoint', hint: '', run: () => ideSend({ op: 'ideRollback', step: 0 }) },
    { label: 'Terminal: Open Integrated Terminal', hint: '⌘J', run: () => { ideState.drawerOpen = true; ideState.drawerTab = 'terminal'; ideRenderPage(); setTimeout(() => document.getElementById('ide-term-cmd')?.focus(), 20); } },
    { label: 'Browser: Open Preview URL in IDE Tab…', hint: 'localhost', run: () => document.getElementById('ide-preview-btn')?.click() },
    { label: 'Theme: Cycle Editor Color Theme', hint: ideGetThemeMeta(ideGetTheme()).label, run: () => ideCycleTheme() }
  ];
  IDE_THEMES.forEach(t => {
    cmds.push({
      label: 'Theme: ' + t.label,
      hint: t.id === ideGetTheme() ? 'active' : t.mode,
      run: () => ideSetTheme(t.id)
    });
  });
  (ideState.projects || []).forEach(p => {
    cmds.push({
      label: 'Switch Project: ' + p.name,
      hint: p.template,
      run: () => ideOpenProjectByPath(p.path, p.name, document.body.classList.contains('ide-full'))
    });
  });
  return cmds;
}

function ideOpenCommandPalette(actions) {
  document.getElementById('idePaletteScrim')?.remove();
  const commands = idePaletteCommands(actions);
  let activeIdx = 0;
  let filtered = commands;

  const scrim = document.createElement('div');
  scrim.id = 'idePaletteScrim';
  scrim.className = 'ide-palette-scrim';
  scrim.innerHTML =
    '<div class="ide-palette" role="dialog" aria-modal="true">' +
      '<input id="idePaletteInput" class="ide-palette-input" placeholder="Type a command or project name…" autocomplete="off" />' +
      '<div id="idePaletteList" class="ide-palette-list"></div>' +
    '</div>';
  document.body.appendChild(scrim);

  const listEl = scrim.querySelector('#idePaletteList');
  const input = scrim.querySelector('#idePaletteInput');
  const close = () => scrim.remove();

  const renderList = () => {
    if (!filtered.length) {
      listEl.innerHTML = '<div class="pg-meta" style="padding:12px">No matching commands.</div>';
      return;
    }
    activeIdx = Math.max(0, Math.min(activeIdx, filtered.length - 1));
    listEl.replaceChildren(...filtered.map((cmd, idx) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'ide-palette-item' + (idx === activeIdx ? ' on' : '');
      const lbl = document.createElement('span');
      lbl.textContent = cmd.label;
      const hint = document.createElement('kbd');
      hint.textContent = cmd.hint || '';
      btn.append(lbl, hint);
      btn.onclick = () => { close(); cmd.run(); };
      return btn;
    }));
  };

  input.addEventListener('input', () => {
    const q = input.value.trim().toLowerCase();
    filtered = commands.filter(c => !q || c.label.toLowerCase().includes(q) || c.hint.toLowerCase().includes(q));
    activeIdx = 0;
    renderList();
  });
  input.addEventListener('keydown', e => {
    if (e.key === 'Escape') { e.preventDefault(); close(); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); activeIdx++; renderList(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); activeIdx--; renderList(); }
    else if (e.key === 'Enter' && filtered[activeIdx]) {
      e.preventDefault();
      const cmd = filtered[activeIdx];
      close();
      cmd.run();
    }
  });
  scrim.addEventListener('click', e => { if (e.target === scrim) close(); });
  renderList();
  input.focus();
}
