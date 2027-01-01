function sweBadgeClass(status) {
  if (status === 'needs_review' || status === 'merged' || status === 'completed') return 'ok';
  if (status === 'running' || status === 'queued') return 'acc';
  if (status === 'paused' || status === 'stagnated') return 'warn';
  return 'danger';
}

function sweRenderDiffBox(fileDiff) {
  if (!fileDiff) return '<div class="pg-meta">Click a changed file above to inspect its line-by-line Visual Diff.</div>';
  if (!fileDiff.ok) return '<div class="pg-badge danger">' + escHtml(fileDiff.error || 'Diff failed') + '</div>';
  const d = fileDiff.diff || { added: 0, removed: 0, lines: [] };
  const rows = (d.lines || []).slice(0, 500).map(l => {
    const cls = l.kind === 'add' ? 'add' : l.kind === 'del' ? 'del' : 'ctx';
    const sign = l.kind === 'add' ? '+' : l.kind === 'del' ? '-' : ' ';
    return '<div class="ide-diff-row ' + cls + '">' +
      '<span class="ln">' + (l.old_line || '') + '</span>' +
      '<span class="ln">' + (l.new_line || '') + '</span>' +
      '<span>' + sign + '</span><span>' + escHtml(l.text) + '</span></div>';
  }).join('');
  return '<div class="orc-row" style="justify-content:space-between;margin-bottom:6px">' +
    '<b>' + escHtml(fileDiff.path) + '</b>' +
    '<div><span class="pg-badge ok">+' + d.added + '</span> <span class="pg-badge danger">-' + d.removed + '</span></div>' +
  '</div><div class="swe-diff-box">' + (rows || '<div class="pg-meta" style="padding:12px">No diff lines.</div>') + '</div>';
}

function sweRenderDetail(state) {
  const detail = state.detail;
  const ledger = detail?.ledger || state.threads.find(t => t.id === state.selectedId);
  if (!ledger) {
    return '<div class="dl-empty"><b>Select or launch an Engineering Thread</b>' +
      '<span>Each thread runs an autonomous Edit -> Test -> Fix loop inside an isolated Git worktree with visual diff review, Squash Merge, and Pre-PR GitHub automation.</span></div>';
  }
  const pr = detail?.pr;
  const diff = pr?.diff;
  const tab = state.detailTab;
  const isRunning = ledger.status === 'running' || ledger.status === 'queued';

  const header = '<div class="pg-card">' +
    '<div class="orc-row" style="justify-content:space-between">' +
      '<div><div class="pg-card-title">' + escHtml(ledger.title) + '</div>' +
        '<div class="pg-meta">' + escHtml(ledger.branch ? (ledger.branch + ' → ' + ledger.base_branch) : ledger.workspace) +
        ' · Cycle ' + ledger.current_cycle + '/' + ledger.max_cycles + '</div></div>' +
      '<div class="orc-row">' +
        '<span class="pg-badge ' + sweBadgeClass(ledger.status) + '">' + escHtml(ledger.status) + '</span>' +
        (diff ? '<span class="pg-badge ok">+' + diff.total_added + '</span><span class="pg-badge danger">-' + diff.total_removed + '</span>' : '') +
      '</div>' +
    '</div>' +
    '<div class="pg-meta">' + escHtml(ledger.goal) + '</div>' +
    (ledger.last_error ? '<div class="pg-badge danger">' + escHtml(ledger.last_error) + '</div>' : '') +
    (ledger.pr_url ? '<div class="pg-badge ok">PR: ' + escHtml(ledger.pr_url) + '</div>' : '') +
    '<div class="orc-row">' +
      (isRunning
        ? '<button class="btn sm" id="swe-pause">Pause</button>'
        : '<button class="btn primary sm" id="swe-resume">Resume Loop</button>') +
      '<button class="btn sm" id="swe-reverify">Re-run Verify</button>' +
      '<button class="btn sm" id="swe-open-ide">Open in IDE</button>' +
      (ledger.branch ? '<button class="btn primary sm" id="swe-merge">Squash & Merge</button>' : '') +
      '<button class="btn sm" id="swe-discard">Discard & Prune</button>' +
    '</div>' +
    '<form class="orc-row" id="swe-followup-form">' +
      '<input id="swe-followup-input" style="flex:1" placeholder="Send follow-up revision on this worktree (e.g. add edge-case tests)..." />' +
      '<button class="btn sm" type="submit">Revise</button>' +
    '</form>' +
  '</div>';

  let body = '';
  if (tab === 'diff') {
    const files = diff?.files || [];
    const listHtml = files.length ? files.map(f =>
      '<div class="swe-file-row' + (state.fileDiff?.path === f.path ? ' active' : '') + '" data-swe-file="' + escHtml(f.path) + '">' +
        '<span class="pg-badge info">' + escHtml(f.status) + '</span>' +
        '<span style="flex:1">' + escHtml(f.path) + '</span>' +
        '<span class="pg-badge ok">+' + f.added + '</span><span class="pg-badge danger">-' + f.removed + '</span>' +
      '</div>'
    ).join('') : '<div class="pg-meta">No file diffs detected against base branch yet.</div>';
    body = '<div class="pg-stack-list">' + listHtml + sweRenderDiffBox(state.fileDiff) + '</div>';
  } else if (tab === 'cycles') {
    const cycles = (ledger.cycles || []).slice().reverse();
    body = cycles.length ? cycles.map(c =>
      '<div class="pg-item"><div class="pg-item-text">' +
        '<div><b>Cycle #' + c.cycle + '</b> <span class="pg-badge ' + (c.verify_ok ? 'ok' : 'danger') + '">' + (c.verify_ok ? 'PASS' : 'FAIL') + '</span> ' +
          '<span class="pg-meta">' + c.duration_ms + 'ms · ' + escHtml((c.files_touched || []).join(', ') || 'no edits') + '</span></div>' +
        '<div>' + escHtml(c.summary) + '</div>' +
        '<pre class="orc-pre pg-meta">' + escHtml(c.verify_digest) + '</pre>' +
      '</div></div>'
    ).join('') : '<div class="pg-meta">No verification cycles recorded yet.</div>';
  } else {
    const gateBadge = pr
      ? '<span class="pg-badge ' + (pr.ready ? 'ok' : 'danger') + '">' + (pr.ready ? 'Pre-PR Gate: READY' : 'Pre-PR Gate: BLOCKED') + '</span>' +
        '<span class="pg-badge ' + (pr.gh_authenticated ? 'ok' : 'warn') + '">gh CLI: ' + (pr.gh_authenticated ? 'Authenticated' : 'Not logged in') + '</span>'
      : '<span class="pg-badge warn">Worktree required for PR</span>';
    const warns = pr && (pr.secrets?.length || pr.forbidden_files?.length)
      ? '<div class="pg-badge danger">Blocked: ' + (pr.secrets?.length || 0) + ' secret(s), ' + (pr.forbidden_files?.length || 0) + ' forbidden file(s)</div>'
      : '';
    body = '<div class="swe-form">' +
      '<div class="orc-row">' + gateBadge + '</div>' + warns +
      '<input id="swe-pr-title" value="' + escHtml(state.prTitle || pr?.suggested_title || '') + '" placeholder="PR Title (Conventional Commit)" />' +
      '<textarea class="swe-pr-ta" id="swe-pr-body">' + escHtml(state.prBody || pr?.suggested_body || '') + '</textarea>' +
      '<div class="orc-row">' +
        '<button class="btn primary sm" id="swe-pr-draft"' + (pr && pr.ready ? '' : ' disabled') + '>Create Draft PR (gh)</button>' +
        '<button class="btn sm" id="swe-pr-ready"' + (pr && pr.ready ? '' : ' disabled') + '>Create Ready PR (gh)</button>' +
      '</div>' +
    '</div>';
  }

  return header + '<div class="pg-card">' +
    '<div class="orc-row">' +
      '<button class="btn sm' + (tab === 'diff' ? ' primary' : '') + '" data-swe-dtab="diff">Files & Diff (' + (diff?.files?.length || 0) + ')</button>' +
      '<button class="btn sm' + (tab === 'cycles' ? ' primary' : '') + '" data-swe-dtab="cycles">Verify Cycles (' + (ledger.cycles?.length || 0) + ')</button>' +
      '<button class="btn sm' + (tab === 'pr' ? ' primary' : '') + '" data-swe-dtab="pr">PR Pipeline</button>' +
    '</div>' + body + '</div>';
}
