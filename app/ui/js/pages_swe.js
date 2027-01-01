const sweState = {
  threads: [], workspace: '', defaultVerify: '', models: [],
  selectedId: '', detail: null, fileDiff: null, detailTab: 'diff',
  prTitle: '', prBody: '', notice: '', error: ''
};

const SWE_PAGE = {
  name: 'swe',
  group: 'automation',
  icon: 'layers',
  title: 'Engineering Queue',
  description: 'Autonomous multi-file Edit -> Test -> Fix threads on isolated Git Worktrees with per-thread diff review, Squash Merge, and PR pipeline.',
  setup(view) {
    this.badge = pgEl('span', 'pg-badge acc', '0 Threads');
    view.actions.append(this.badge, pgButton('Refresh', 'secondary small', () => this.open(), 'refresh'));
    this.host = pgEl('div', 'pg-stack-list');
    view.body.append(this.host);
  },
  open() { send({ op: 'swePage' }); }
};

function sweRender() {
  const host = SWE_PAGE.host;
  if (!host) return;
  const active = sweState.threads.filter(t => t.status === 'running' || t.status === 'queued').length;
  if (SWE_PAGE.badge) SWE_PAGE.badge.textContent = sweState.threads.length + ' Threads · ' + active + ' active';
  const banner = sweState.error
    ? '<div class="pg-badge danger">' + escHtml(sweState.error) + '</div>'
    : sweState.notice ? '<div class="pg-badge ok">' + escHtml(sweState.notice) + '</div>' : '';

  const modelOpts = '<option value="">Auto (9Router / Active Pool)</option>' +
    (sweState.models || []).map(m => '<option value="' + escHtml(m) + '">' + escHtml(m) + '</option>').join('');

  const listHtml = sweState.threads.length ? sweState.threads.map(t =>
    '<div class="swe-thread' + (t.id === sweState.selectedId ? ' active' : '') + '" data-swe-select="' + escHtml(t.id) + '">' +
      '<div class="orc-row" style="justify-content:space-between">' +
        '<b>' + escHtml(t.title) + '</b>' +
        '<span class="pg-badge ' + sweBadgeClass(t.status) + '">' + escHtml(t.status) + '</span>' +
      '</div>' +
      '<div class="pg-meta">' + escHtml(t.branch || 'direct workspace') + ' · Cycle ' + t.current_cycle + '/' + t.max_cycles + '</div>' +
    '</div>'
  ).join('') : '<div class="pg-meta">No engineering threads yet. Launch one above.</div>';

  host.innerHTML = banner + '<div class="swe-layout">' +
    '<div class="swe-col">' +
      '<div class="pg-card">' +
        '<div class="pg-card-title">New Autonomous Thread</div>' +
        '<form class="swe-form" id="swe-new-form">' +
          '<input id="swe-f-title" placeholder="Thread title (e.g. Refactor auth middleware)" />' +
          '<textarea id="swe-f-goal" placeholder="Detailed engineering goal, acceptance criteria, and edge cases..."></textarea>' +
          '<input id="swe-f-ws" value="' + escHtml(sweState.workspace) + '" placeholder="/path/to/git/repo" />' +
          '<div class="orc-row">' +
            '<input id="swe-f-base" placeholder="Base branch (default HEAD)" style="flex:1" />' +
            '<input id="swe-f-cycles" type="number" min="1" max="50" value="15" style="width:82px" title="Max cycles" />' +
          '</div>' +
          '<input id="swe-f-verify" value="' + escHtml(sweState.defaultVerify) + '" placeholder="Verify command (auto-detected if blank)" />' +
          '<select id="swe-f-model">' + modelOpts + '</select>' +
          '<label class="orc-row pg-meta"><input id="swe-f-wt" type="checkbox" checked style="width:auto" /> Isolate in dedicated Git Worktree (.worktrees/mochi-*)</label>' +
          '<button class="btn primary sm" type="submit">Start Autonomous Thread</button>' +
        '</form>' +
      '</div>' +
      '<div class="pg-card"><div class="pg-card-title">Review Queue (' + sweState.threads.length + ')</div>' + listHtml + '</div>' +
    '</div>' +
    '<div class="swe-col">' + sweRenderDetail(sweState) + '</div>' +
  '</div>';

  sweWire(host);
}

function sweWire(host) {
  host.querySelector('#swe-new-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    send({
      op: 'sweStart',
      title: host.querySelector('#swe-f-title')?.value.trim() || '',
      goal: host.querySelector('#swe-f-goal')?.value.trim() || '',
      workspace: host.querySelector('#swe-f-ws')?.value.trim() || '',
      baseBranch: host.querySelector('#swe-f-base')?.value.trim() || '',
      verifyCmd: host.querySelector('#swe-f-verify')?.value.trim() || '',
      maxCycles: Number(host.querySelector('#swe-f-cycles')?.value) || 15,
      model: host.querySelector('#swe-f-model')?.value || '',
      useWorktree: !!host.querySelector('#swe-f-wt')?.checked
    });
  });
  host.querySelectorAll('[data-swe-select]').forEach(el => {
    el.addEventListener('click', () => {
      sweState.selectedId = el.dataset.sweSelect;
      sweState.fileDiff = null;
      sweState.prTitle = '';
      sweState.prBody = '';
      send({ op: 'sweInspect', id: sweState.selectedId });
      sweRender();
    });
  });
  host.querySelectorAll('[data-swe-dtab]').forEach(btn => {
    btn.addEventListener('click', () => { sweState.detailTab = btn.dataset.sweDtab; sweRender(); });
  });
  host.querySelectorAll('[data-swe-file]').forEach(row => {
    row.addEventListener('click', () => send({ op: 'sweFileDiff', id: sweState.selectedId, path: row.dataset.sweFile }));
  });
  const id = sweState.selectedId;
  host.querySelector('#swe-pause')?.addEventListener('click', () => send({ op: 'swePause', id }));
  host.querySelector('#swe-resume')?.addEventListener('click', () => send({ op: 'sweResume', id }));
  host.querySelector('#swe-reverify')?.addEventListener('click', () => send({ op: 'sweReverify', id }));
  host.querySelector('#swe-open-ide')?.addEventListener('click', () => {
    send({ op: 'sweOpenIde', id });
    shellOpenByName('ide');
  });
  host.querySelector('#swe-merge')?.addEventListener('click', () => send({ op: 'sweSquashMerge', id }));
  host.querySelector('#swe-discard')?.addEventListener('click', () => {
    sweState.selectedId = '';
    sweState.detail = null;
    send({ op: 'sweDiscard', id });
  });
  host.querySelector('#swe-followup-form')?.addEventListener('submit', ev => {
    ev.preventDefault();
    const inp = host.querySelector('#swe-followup-input');
    const instruction = inp?.value.trim() || '';
    if (!instruction) return;
    inp.value = '';
    send({ op: 'sweFollowUp', id, instruction });
  });
  const firePr = draft => {
    const title = host.querySelector('#swe-pr-title')?.value.trim() || '';
    const body = host.querySelector('#swe-pr-body')?.value || '';
    sweState.prTitle = title;
    sweState.prBody = body;
    send({ op: 'sweCreatePr', id, title, body, draft });
  };
  host.querySelector('#swe-pr-draft')?.addEventListener('click', () => firePr(true));
  host.querySelector('#swe-pr-ready')?.addEventListener('click', () => firePr(false));
}

window.sweRender = function (p) {
  if (!p) return;
  sweState.threads = p.threads || [];
  sweState.workspace = p.workspace || sweState.workspace;
  sweState.defaultVerify = p.defaultVerify || sweState.defaultVerify;
  sweState.models = p.models || sweState.models;
  sweState.notice = p.notice || '';
  sweState.error = p.error || '';
  if (!sweState.selectedId && sweState.threads.length) {
    sweState.selectedId = sweState.threads[0].id;
    send({ op: 'sweInspect', id: sweState.selectedId });
  }
  sweRender();
};

window.sweThreadDetail = function (p) {
  if (p && p.ok) {
    sweState.detail = p;
    if (p.pr && !sweState.prTitle) {
      sweState.prTitle = p.pr.suggested_title || '';
      sweState.prBody = p.pr.suggested_body || '';
    }
  }
  sweRender();
};

window.sweFileDiffRender = function (p) {
  sweState.fileDiff = p;
  sweRender();
};

pgRegister(SWE_PAGE);
