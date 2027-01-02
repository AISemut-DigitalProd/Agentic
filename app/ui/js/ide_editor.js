let ideFimTimer = null;

function ideLineNumbers(text) {
  const count = Math.max(1, ideNormalizeText(text).split('\n').length);
  const out = [];
  for (let i = 1; i <= count; i++) out.push(i);
  return out.join('\n');
}

function ideLineCommentPrefix(lang) {
  if (['python', 'shell', 'toml', 'yaml'].includes(lang)) return '# ';
  if (lang === 'sql') return '-- ';
  return '// ';
}

function ideToggleLineComment(ta, lang) {
  if (!ta) return;
  const val = ta.value;
  const start = ta.selectionStart || 0;
  const end = ta.selectionEnd || 0;
  const lineStart = val.lastIndexOf('\n', Math.max(0, start - 1)) + 1;
  let lineEnd = val.indexOf('\n', end);
  if (lineEnd === -1) lineEnd = val.length;
  const prefix = ideLineCommentPrefix(lang);
  const trimmed = prefix.trim();
  const block = val.slice(lineStart, lineEnd);
  const lines = block.split('\n');
  const allCommented = lines.every(l => !l.trim() || l.trimStart().startsWith(trimmed));
  const updated = lines.map(l => {
    if (!l.trim()) return l;
    if (allCommented) {
      const idx = l.indexOf(prefix);
      if (idx !== -1 && !l.slice(0, idx).trim()) return l.slice(0, idx) + l.slice(idx + prefix.length);
      const tIdx = l.indexOf(trimmed);
      if (tIdx !== -1 && !l.slice(0, tIdx).trim()) return l.slice(0, tIdx) + l.slice(tIdx + trimmed.length);
      return l;
    }
    const lead = l.match(/^\s*/)[0];
    return lead + prefix + l.slice(lead.length);
  }).join('\n');
  ta.value = val.slice(0, lineStart) + updated + val.slice(lineEnd);
  ta.setSelectionRange(lineStart, lineStart + updated.length);
  ta.dispatchEvent(new Event('input'));
}

function ideRenderEditorArea(state) {
  const active = state.tabs.find(t => t.path === state.activePath);
  const tabsHtml = state.tabs.map(t => {
    const isPrev = t.kind === 'preview';
    const ico = isPrev ? '<span class="ide-ico py">' + ideIcon('globe', 13) + '</span>' : '<span class="ide-ico ' + ideFileIconClass(t.path, false) + '">' + ideFileIcon(t.path, false) + '</span>';
    const label = isPrev ? (t.title || 'Preview') : (t.path.split('/').pop() + (t.dirty ? ' •' : ''));
    return '<div class="ide-tab' + (t.path === state.activePath ? ' active' : '') + '" data-ide-tab="' + escHtml(t.path) + '">' +
      ico +
      '<span class="ide-tab-label">' + escHtml(label) + '</span>' +
      (t.streaming ? '<span class="ide-live-pill">LIVE</span>' : '') +
      '<button type="button" class="ide-tab-x" data-ide-close="' + escHtml(t.path) + '" title="Close">' + ideIcon('x', 12) + '</button>' +
    '</div>';
  }).join('');
  const isPreview = active && active.kind === 'preview';
  const breadcrumb = active && !isPreview
    ? '<div class="ide-breadcrumb">' +
        escHtml(ideProjectName(state.workspace)) + ' <span class="sep">›</span> ' +
        escHtml(active.path).replaceAll('/', ' <span class="sep">›</span> ') +
        '<span class="ide-bc-spacer"></span>' +
        '<span class="ide-bc-lang">' + escHtml(ideLangLabel(active.language)) + '</span>' +
        '<button type="button" class="ide-btn ghost sm" id="ide-bc-ask" title="Reference this file or selection in Chat">' + ideIcon('send', 12) + '<span>Ask in Chat</span></button>' +
      '</div>'
    : '';
  const inlineHtml = state.inlineOpen ? (
    '<form class="ide-inline-bar" id="ide-inline-form">' +
      '<span class="pg-badge acc">' + ideIcon('sparkles', 12) + ' ⌘I</span>' +
      '<input id="ide-inline-input" placeholder="Describe edit (e.g. add error handling, extract helper, fix bug)..." value="' + escHtml(state.inlineDraft) + '" />' +
      '<button class="ide-btn primary sm" type="submit"' + (state.busy ? ' disabled' : '') + '>Generate Diff</button>' +
      '<button class="ide-btn sm" type="button" id="ide-inline-cancel">Esc</button>' +
    '</form>'
  ) : '';
  const ghostHtml = state.ghost && active && state.ghost.path === active.path ? (
    '<div class="ide-ghost">' +
      '<pre>' + escHtml(state.ghost.suggestion) + '</pre>' +
      '<div class="ide-ghost-foot">' +
        '<span>Tab Supercomplete (' + escHtml(state.ghost.model || 'AI') + ')</span>' +
        '<div style="display:flex;gap:6px">' +
          '<button type="button" class="ide-btn primary sm" id="ide-ghost-accept">Tab: Accept</button>' +
          '<button type="button" class="ide-btn sm" id="ide-ghost-word">⌘→ Word</button>' +
          '<button type="button" class="ide-btn sm" id="ide-ghost-drop">Esc</button>' +
        '</div>' +
      '</div>' +
    '</div>'
  ) : '';
  const previewSandbox = /^https?:\/\/(localhost|127\.0\.0\.1)(:\d+)?(\/|$)/i.test(String(active?.url || ''))
    ? 'allow-scripts allow-same-origin allow-forms allow-downloads allow-popups'
    : 'allow-scripts allow-forms allow-downloads';
  const editorBody = isPreview ? (
    '<div class="ide-preview-wrap">' +
      '<form class="ide-preview-bar" id="ide-preview-form">' +
        '<span class="pg-badge acc">' + escHtml(active.badge || 'Preview') + '</span>' +
        '<input class="ide-preview-url" id="ide-preview-url" value="' + escHtml(active.url || '') + '" placeholder="http://localhost:5173" spellcheck="false" />' +
        '<button type="submit" class="ide-btn sm" title="Navigate">Go</button>' +
        '<button type="button" class="ide-btn icon sm" id="ide-preview-reload" title="Reload preview">' + ideIcon('refresh', 13) + '</button>' +
        '<button type="button" class="ide-btn icon sm" id="ide-preview-external" title="Open in Browser tab">' + ideIcon('external', 13) + '</button>' +
      '</form>' +
      '<iframe class="ide-preview-frame" id="ide-preview-frame" src="' + escHtml(active.url || '') + '" sandbox="' + previewSandbox + '"></iframe>' +
    '</div>'
  ) : active ? (
    '<div class="ide-code-wrap">' +
      '<pre class="ide-gutter" id="ide-gutter">' + ideLineNumbers(active.content) + '</pre>' +
      '<div class="ide-code-stage">' +
        '<pre class="ide-hl" id="ide-hl" aria-hidden="true">' + ideHighlightCode(active.content, active.language || 'text') + '</pre>' +
        '<textarea class="ide-ta" id="ide-ta" spellcheck="false" wrap="off"></textarea>' +
      '</div>' +
      ghostHtml +
    '</div>'
  ) : (
    '<div class="ide-welcome">' +
      '<div class="ide-welcome-card">' +
        '<h2>' + escHtml(ideProjectName(state.workspace)) + '</h2>' +
        '<p>Choose a project folder first, then chat with MochiAgent on the right — files and code stream live right here.</p>' +
        '<div class="ide-welcome-keys">' +
          '<button type="button" class="ide-wk-btn" data-ide-cmd="pickfolder"><kbd>Folder</kbd><span>Open Folder…</span></button>' +
          '<button type="button" class="ide-wk-btn" data-ide-cmd="newproj"><kbd>+ Proj</kbd><span>New Project</span></button>' +
          '<button type="button" class="ide-wk-btn" data-ide-cmd="palette"><kbd>⌘⇧P</kbd><span>Command Palette</span></button>' +
          '<button type="button" class="ide-wk-btn" data-ide-cmd="search"><kbd>⌘⇧F</kbd><span>Find in Files</span></button>' +
          '<button type="button" class="ide-wk-btn" data-ide-cmd="terminal"><kbd>⌘J</kbd><span>Terminal</span></button>' +
          '<button type="button" class="ide-wk-btn" data-ide-cmd="newfile"><kbd>+ File</kbd><span>New File</span></button>' +
        '</div>' +
      '</div>' +
    '</div>'
  );
  return '<div class="ide-tabs">' + (tabsHtml || '<span class="pg-meta" style="padding:7px 10px">No open tabs</span>') + '</div>' +
    breadcrumb +
    (state.closing ? '<div class="ide-inline-bar" role="alert"><span style="flex:1;overflow-wrap:anywhere">Save changes to ' +
      escHtml(state.closing) + '?</span><button type="button" class="ide-btn primary sm" id="ide-close-save">Save</button>' +
      '<button type="button" class="ide-btn sm" id="ide-close-discard">Discard</button><button type="button" class="ide-btn sm" id="ide-close-cancel">Cancel</button></div>' : '') +
    inlineHtml + editorBody + ideRenderDiffOverlay(state);
}

function ideCancelFim(state) {
  clearTimeout(ideFimTimer);
  state.fimSeq++;
  state.fimPending = false;
  state.ghost = null;
}

function ideSelectTab(state, path) {
  if (typeof ideFlushAutoSave === 'function' && state.activePath && state.activePath !== path) {
    ideFlushAutoSave();
  }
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
  const content = ta.value;
  const reqId = ++state.fimSeq;
  state.fimPending = { workspace: state.workspace, path: active.path, content, pos };
  ideSend({
    op: 'ideComplete',
    requestId: reqId,
    path: active.path,
    prefix: content.slice(0, pos),
    suffix: content.slice(pos)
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

function ideSyncEditorOverlay(ta, hl, gutter, lang) {
  if (!ta) return;
  if (hl) {
    hl.innerHTML = ideHighlightCode(ta.value, lang || 'text');
    hl.scrollTop = ta.scrollTop;
    hl.scrollLeft = ta.scrollLeft;
  }
  if (gutter) {
    gutter.textContent = ideLineNumbers(ta.value);
    gutter.scrollTop = ta.scrollTop;
  }
}

function ideUpdateStatusCursor(ta) {
  const pos = ideCursorPos(ta);
  ideState.cursorLine = pos.line;
  ideState.cursorCol = pos.col;
  const el = document.getElementById('ide-status-cursor');
  if (el) el.textContent = 'Ln ' + pos.line + ', Col ' + pos.col;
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
  root.querySelectorAll('[data-ide-cmd]').forEach(btn => {
    btn.addEventListener('click', () => {
      const cmd = btn.dataset.ideCmd;
      if (cmd === 'pickfolder') send({ op: 'idePickFolder', target: 'workspace', prompt: 'Choose project folder', openAfter: true, openFullIde: true });
      else if (cmd === 'palette') ideOpenCommandPalette(actions);
      else if (cmd === 'newfile') idePromptModal({ title: 'New File', placeholder: 'src/app.js', okLabel: 'Create', onSubmit: p => ideSend({ op: 'ideCreateFile', path: p }) });
      else if (cmd === 'search') { state.sidebarOpen = true; state.activity = 'search'; actions.render(); setTimeout(() => document.getElementById('ide-search-input')?.focus(), 20); }
      else if (cmd === 'terminal') { state.drawerOpen = true; state.drawerTab = 'terminal'; actions.render(); setTimeout(() => document.getElementById('ide-term-cmd')?.focus(), 20); }
      else if (cmd === 'newproj') ideOpenNewProjectModal();
    });
  });

  root.querySelector('#ide-preview-reload')?.addEventListener('click', () => {
    const cur = state.tabs.find(t => t.path === state.activePath);
    const frame = root.querySelector('#ide-preview-frame');
    if (cur && frame && cur.url) {
      const sep = cur.url.includes('?') ? '&' : '?';
      frame.src = cur.url + sep + 'r=' + Date.now();
    }
  });
  root.querySelector('#ide-preview-external')?.addEventListener('click', () => {
    const cur = state.tabs.find(t => t.path === state.activePath);
    if (!cur || !cur.url) return;
    send({ op: 'agentOpenOutput', id: cur.outId || '', title: String(cur.title || 'Preview'), kind: String(cur.outKind || 'html'), url: String(cur.url) });
  });
  root.querySelector('#ide-preview-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const cur = state.tabs.find(t => t.path === state.activePath);
    const raw = root.querySelector('#ide-preview-url')?.value.trim();
    if (!cur || !raw) return;
    cur.url = /^https?:\/\/|^agentic-artifact:\/\//i.test(raw) ? raw : 'http://' + raw;
    cur.title = cur.url.replace(/^https?:\/\//, '').slice(0, 28) || 'Preview';
    actions.render();
  });

  const ta = root.querySelector('#ide-ta');
  const hl = root.querySelector('#ide-hl');
  const gutter = root.querySelector('#ide-gutter');
  const active = state.tabs.find(t => t.path === state.activePath);
  if (ta) {
    if (state.pendingLine && state.pendingLine > 0) {
      const target = state.pendingLine;
      state.pendingLine = 0;
      const lines = ta.value.split('\n');
      let offset = 0;
      for (let i = 0; i < Math.min(target - 1, lines.length); i++) offset += lines[i].length + 1;
      const lh = parseFloat(window.getComputedStyle(ta).lineHeight) || 20;
      ta.focus();
      ta.setSelectionRange(offset, offset + (lines[target - 1]?.length || 0));
      ta.scrollTop = Math.max(0, (target - 5) * lh);
    }
    ideSyncEditorOverlay(ta, hl, gutter, active?.language);
    ideUpdateStatusCursor(ta);
    ta.addEventListener('scroll', () => {
      if (gutter) gutter.scrollTop = ta.scrollTop;
      if (hl) { hl.scrollTop = ta.scrollTop; hl.scrollLeft = ta.scrollLeft; }
    });
    ta.addEventListener('click', () => ideUpdateStatusCursor(ta));
    ta.addEventListener('keyup', () => ideUpdateStatusCursor(ta));
    ta.addEventListener('input', () => {
      const cur = state.tabs.find(t => t.path === state.activePath);
      if (!cur) return;
      cur.content = ta.value;
      cur.dirty = true;
      ideCancelFim(state);
      root.querySelector('.ide-ghost')?.remove();
      const label = root.querySelector('.ide-tab.active .ide-tab-label');
      if (label) label.textContent = cur.path.split('/').pop() + ' •';
      ideSyncEditorOverlay(ta, hl, gutter, cur.language);
      ideUpdateStatusCursor(ta);
      clearTimeout(ideFimTimer);
      if (typeof ideScheduleAutoSave === 'function') ideScheduleAutoSave(cur);
      if (state.fimAuto) ideFimTimer = setTimeout(() => ideTriggerFim(state, ta), 700);
    });
    ta.addEventListener('blur', () => {
      if (typeof ideFlushAutoSave === 'function') ideFlushAutoSave();
    });
    ta.addEventListener('keydown', ev => {
      const mod = ev.metaKey || ev.ctrlKey;
      if (ev.key === 'Tab' && state.ghost) {
        ev.preventDefault();
        if (ideInsertGhost(state, ta, false)) {
          const cur = state.tabs.find(t => t.path === state.activePath);
          if (typeof ideScheduleAutoSave === 'function') ideScheduleAutoSave(cur);
          actions.render();
        }
        return;
      }
      if (ev.key === 'Tab' && !ev.shiftKey && !mod) {
        ev.preventDefault();
        const start = ta.selectionStart || 0;
        const end = ta.selectionEnd || 0;
        ta.value = ta.value.slice(0, start) + '  ' + ta.value.slice(end);
        ta.selectionStart = ta.selectionEnd = start + 2;
        ta.dispatchEvent(new Event('input'));
        return;
      }
      if (ev.key === 'Enter' && !ev.shiftKey && !mod && !ev.altKey) {
        const start = ta.selectionStart || 0;
        const end = ta.selectionEnd || 0;
        const before = ta.value.slice(0, start);
        const lineStart = before.lastIndexOf('\n') + 1;
        const curLine = before.slice(lineStart);
        const indent = curLine.match(/^\s*/)?.[0] || '';
        const extra = /[{\[:(]\s*$/.test(curLine) ? '  ' : '';
        ev.preventDefault();
        const insert = '\n' + indent + extra;
        ta.value = ta.value.slice(0, start) + insert + ta.value.slice(end);
        ta.selectionStart = ta.selectionEnd = start + insert.length;
        ta.dispatchEvent(new Event('input'));
        return;
      }
      if (mod && ev.key === '/') {
        ev.preventDefault();
        const cur = state.tabs.find(t => t.path === state.activePath);
        ideToggleLineComment(ta, cur?.language || 'text');
        return;
      }
      if (mod && ev.key === 'ArrowRight' && state.ghost) {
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
      if (mod && ev.key.toLowerCase() === 's') { ev.preventDefault(); actions.saveActive(); return; }
      if (mod && ev.key.toLowerCase() === 'i') {
        ev.preventDefault();
        state.inlineOpen = !state.inlineOpen;
        actions.render();
        root.querySelector('#ide-inline-input')?.focus();
        return;
      }
      if (ev.ctrlKey && ev.code === 'Space') { ev.preventDefault(); ideTriggerFim(state, ta); }
    });
  }
  root.querySelector('#ide-ghost-accept')?.addEventListener('click', () => { if (ideInsertGhost(state, ta, false)) actions.render(); });
  root.querySelector('#ide-ghost-word')?.addEventListener('click', () => { if (ideInsertGhost(state, ta, true)) actions.render(); });
  root.querySelector('#ide-ghost-drop')?.addEventListener('click', () => { state.ghost = null; actions.render(); });
  root.querySelector('#ide-bc-ask')?.addEventListener('click', () => {
    const cur = state.tabs.find(t => t.path === state.activePath);
    if (!cur) return;
    const sel = ta && ta.selectionStart !== ta.selectionEnd ? ta.value.slice(ta.selectionStart, ta.selectionEnd) : '';
    const ref = '[Project: ' + state.workspace + ' | File: ' + cur.path + ']' +
      (sel ? '\n```\n' + sel.slice(0, 1500) + '\n```' : '') + '\n\n';
    if (document.body.classList.contains('ide-full')) {
      document.body.classList.remove('ide-chat-hidden');
      state.aiOpen = true;
    } else if (typeof ideEnterFullMode === 'function') {
      ideEnterFullMode();
    }
    const promptEl = document.getElementById('prompt');
    if (promptEl) {
      promptEl.value = ref + (promptEl.value || '');
      promptEl.dispatchEvent(new Event('input'));
      promptEl.focus();
      promptEl.setSelectionRange(promptEl.value.length, promptEl.value.length);
    }
  });
  root.querySelector('#ide-inline-cancel')?.addEventListener('click', () => { state.inlineOpen = false; actions.render(); });
  root.querySelector('#ide-inline-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const cur = state.tabs.find(t => t.path === state.activePath);
    const input = root.querySelector('#ide-inline-input');
    const instruction = input?.value.trim() || '';
    if (!cur || !instruction) return;
    state.inlineDraft = instruction;
    state.busy = true;
    const sel = ta && ta.selectionStart !== ta.selectionEnd ? cur.content.slice(ta.selectionStart, ta.selectionEnd) : '';
    actions.render();
    ideSend({ op: 'ideInlineEdit', path: cur.path, instruction, content: cur.content, selection: sel });
  });
}
