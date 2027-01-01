let ideFimTimer = null;

function ideLineNumbers(text) {
  const count = Math.max(1, String(text || '').split('\n').length);
  const out = [];
  for (let i = 1; i <= count; i++) out.push(i);
  return out.join('\n');
}

function ideRenderEditorArea(state) {
  const active = state.tabs.find(t => t.path === state.activePath);
  const tabsHtml = state.tabs.map(t =>
    '<div class="ide-tab' + (t.path === state.activePath ? ' active' : '') + '" data-ide-tab="' + escHtml(t.path) + '">' +
      '<span>' + escHtml(t.path.split('/').pop()) + (t.dirty ? ' •' : '') + '</span>' +
      '<button class="ide-tab-x" data-ide-close="' + escHtml(t.path) + '" title="Close">×</button>' +
    '</div>'
  ).join('');
  const inlineHtml = state.inlineOpen ? (
    '<form class="ide-inline-bar" id="ide-inline-form">' +
      '<span class="pg-badge acc">⌘I Inline</span>' +
      '<input id="ide-inline-input" placeholder="Describe edit (e.g. add error handling, extract helper, fix bug)..." value="' + escHtml(state.inlineDraft) + '" />' +
      '<button class="btn primary sm" type="submit"' + (state.busy ? ' disabled' : '') + '>Generate Diff</button>' +
      '<button class="btn sm" type="button" id="ide-inline-cancel">Esc</button>' +
    '</form>'
  ) : '';
  const ghostHtml = state.ghost && active && state.ghost.path === active.path ? (
    '<div class="ide-ghost">' +
      '<pre>' + escHtml(state.ghost.suggestion) + '</pre>' +
      '<div class="ide-ghost-foot">' +
        '<span>Tab Supercomplete (' + escHtml(state.ghost.model || 'AI') + ')</span>' +
        '<div style="display:flex;gap:6px">' +
          '<button class="btn primary sm" id="ide-ghost-accept">Tab: Accept</button>' +
          '<button class="btn sm" id="ide-ghost-word">⌘→ Word</button>' +
          '<button class="btn sm" id="ide-ghost-drop">Esc</button>' +
        '</div>' +
      '</div>' +
    '</div>'
  ) : '';
  const editorBody = active ? (
    '<div class="ide-code-wrap">' +
      '<pre class="ide-gutter" id="ide-gutter">' + ideLineNumbers(active.content) + '</pre>' +
      '<textarea class="ide-ta" id="ide-ta" spellcheck="false">' + escHtml(active.content) + '</textarea>' +
      ghostHtml +
    '</div>'
  ) : '<div class="dl-empty" style="margin:24px"><b>Select a file from the workspace tree</b><span>Supports Tab Supercomplete FIM, ⌘I Inline Command, Visual Diff, Diagnostic Auto-Fix, and Shadow Rollback.</span></div>';
  return '<div class="ide-tabs">' + (tabsHtml || '<span class="pg-meta" style="padding:6px">No open tabs</span>') + '</div>' +
    (state.closing ? '<div class="ide-inline-bar" role="alert"><span style="flex:1;overflow-wrap:anywhere">Save changes to ' +
      escHtml(state.closing) + '?</span><button class="btn primary sm" id="ide-close-save">Save</button>' +
      '<button class="btn sm" id="ide-close-discard">Discard</button><button class="btn sm" id="ide-close-cancel">Cancel</button></div>' : '') +
    inlineHtml + editorBody + ideRenderDiffOverlay(state);
}

function ideCancelFim(state) {
  clearTimeout(ideFimTimer);
  state.fimSeq++;
  state.fimPending = false;
  state.ghost = null;
}

function ideSelectTab(state, path) {
  ideCancelFim(state);
  Object.assign(state, { activePath: path, proposal: null, busy: false, inlineOpen: false, inlineDraft: '' });
}

function ideFimMatches(state, ta, request) {
  return ta && request && request.workspace === state.workspace && request.path === state.activePath &&
    request.content === ta.value && request.pos === ta.selectionStart && request.pos === ta.selectionEnd;
}

function ideTriggerFim(state, ta) {
  const active = state.tabs.find(t => t.path === state.activePath);
  if (!active || !ta || ta.isConnected === false || ta.selectionStart !== ta.selectionEnd) return;
  const pos = ta.selectionStart || 0;
  const reqId = ++state.fimSeq;
  state.fimPending = { workspace: state.workspace, path: active.path, content: active.content, pos };
  ideSend({
    op: 'ideComplete',
    requestId: reqId,
    path: active.path,
    prefix: active.content.slice(0, pos),
    suffix: active.content.slice(pos)
  });
}

function ideInsertGhost(state, ta, wordOnly) {
  const active = state.tabs.find(t => t.path === state.activePath);
  if (!active || !ideFimMatches(state, ta, state.ghost) || active.content !== ta.value) return false;
  const full = state.ghost.suggestion || '';
  if (!full) return false;
  const chunk = wordOnly ? (full.match(/^\s*\S+/)?.[0] || full) : full;
  const pos = ta.selectionStart || 0;
  active.content = active.content.slice(0, pos) + chunk + active.content.slice(pos);
  active.dirty = true;
  ta.value = active.content;
  ta.selectionStart = ta.selectionEnd = pos + chunk.length;
  if (wordOnly && chunk.length < full.length) {
    Object.assign(state.ghost, { suggestion: full.slice(chunk.length), content: ta.value, pos: ta.selectionStart });
  } else {
    state.ghost = null;
  }
  return true;
}

function ideWireEditor(root, state, actions) {
  root.querySelectorAll('[data-ide-tab]').forEach(el => {
    el.addEventListener('click', ev => {
      if (ev.target.dataset.ideClose) return;
      ideSelectTab(state, el.dataset.ideTab);
      actions.render();
    });
  });
  root.querySelectorAll('[data-ide-close]').forEach(btn => {
    btn.addEventListener('click', ev => {
      ev.stopPropagation();
      ideCloseTab(btn.dataset.ideClose);
    });
  });
  const ta = root.querySelector('#ide-ta');
  const gutter = root.querySelector('#ide-gutter');
  if (ta) {
    if (state.pendingLine && state.pendingLine > 0) {
      const target = state.pendingLine;
      state.pendingLine = 0;
      const lines = ta.value.split('\n');
      let offset = 0;
      for (let i = 0; i < Math.min(target - 1, lines.length); i++) offset += lines[i].length + 1;
      ta.focus();
      ta.setSelectionRange(offset, offset + (lines[target - 1]?.length || 0));
      ta.scrollTop = Math.max(0, (target - 5) * 19.4);
      if (gutter) gutter.scrollTop = ta.scrollTop;
    }
    ta.addEventListener('scroll', () => { if (gutter) gutter.scrollTop = ta.scrollTop; });
    ta.addEventListener('input', () => {
      const active = state.tabs.find(t => t.path === state.activePath);
      if (!active) return;
      active.content = ta.value;
      active.dirty = true;
      ideCancelFim(state);
      root.querySelector('.ide-ghost')?.remove();
      const label = root.querySelector('.ide-tab.active span');
      if (label) label.textContent = active.path.split('/').pop() + ' •';
      if (gutter) gutter.textContent = ideLineNumbers(ta.value);
      clearTimeout(ideFimTimer);
      if (state.fimAuto) ideFimTimer = setTimeout(() => ideTriggerFim(state, ta), 700);
    });
    ta.addEventListener('keydown', ev => {
      if (ev.key === 'Tab' && state.ghost) {
        ev.preventDefault();
        if (ideInsertGhost(state, ta, false)) actions.render();
        return;
      }
      if ((ev.metaKey || ev.ctrlKey) && ev.key === 'ArrowRight' && state.ghost) {
        ev.preventDefault();
        if (ideInsertGhost(state, ta, true)) actions.render();
        return;
      }
      if (ev.key === 'Escape' && (state.ghost || state.inlineOpen)) {
        state.ghost = null;
        state.inlineOpen = false;
        actions.render();
        return;
      }
      if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === 's') {
        ev.preventDefault();
        actions.saveActive();
        return;
      }
      if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === 'i') {
        ev.preventDefault();
        state.inlineOpen = !state.inlineOpen;
        actions.render();
        root.querySelector('#ide-inline-input')?.focus();
        return;
      }
      if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === 'p') {
        ev.preventDefault();
        state.symOpen = !state.symOpen;
        actions.render();
        if (state.symOpen) ideSend({ op: 'ideSymbols', query: state.symQuery || '' });
        root.querySelector('#ide-sym-input')?.focus();
        return;
      }
      if (ev.ctrlKey && ev.code === 'Space') {
        ev.preventDefault();
        ideTriggerFim(state, ta);
      }
    });
  }
  root.querySelector('#ide-ghost-accept')?.addEventListener('click', () => { if (ideInsertGhost(state, ta, false)) actions.render(); });
  root.querySelector('#ide-ghost-word')?.addEventListener('click', () => { if (ideInsertGhost(state, ta, true)) actions.render(); });
  root.querySelector('#ide-ghost-drop')?.addEventListener('click', () => { state.ghost = null; actions.render(); });
  root.querySelector('#ide-inline-cancel')?.addEventListener('click', () => { state.inlineOpen = false; actions.render(); });
  root.querySelector('#ide-inline-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const active = state.tabs.find(t => t.path === state.activePath);
    const input = root.querySelector('#ide-inline-input');
    const instruction = input?.value.trim() || '';
    if (!active || !instruction) return;
    state.inlineDraft = instruction;
    state.busy = true;
    const sel = ta && ta.selectionStart !== ta.selectionEnd ? active.content.slice(ta.selectionStart, ta.selectionEnd) : '';
    actions.render();
    ideSend({ op: 'ideInlineEdit', path: active.path, instruction, content: active.content, selection: sel });
  });
}
