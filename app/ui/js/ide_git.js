function ideGitSplitPath(fullPath) {
  const clean = String(fullPath || '');
  const idx = clean.lastIndexOf('/');
  if (idx === -1) return { name: clean, dir: '' };
  return { name: clean.slice(idx + 1), dir: clean.slice(0, idx) };
}

function ideGitStatusClass(code) {
  const c = String(code || 'M').toUpperCase();
  if (c === 'U' || c === 'A') return 'add';
  if (c === 'D') return 'del';
  return 'mod';
}

function ideGitRenderFileRow(f, staged) {
  const { name, dir } = ideGitSplitPath(f.path);
  const code = String(f.code || (staged ? 'A' : 'M')).trim().toUpperCase();
  const isUntracked = code === 'U' || code === '?';
  const acts = staged
    ? '<button type="button" class="ide-sc-act" data-git-unstage="' + escHtml(f.path) + '" title="Unstage changes">' + ideIcon('minus', 12) + '</button>'
    : '<button type="button" class="ide-sc-act" data-git-discard="' + escHtml(f.path) + '" data-git-untracked="' + (isUntracked ? '1' : '0') + '" title="Discard changes">' + ideIcon('undo', 12) + '</button>' +
      '<button type="button" class="ide-sc-act" data-git-stage="' + escHtml(f.path) + '" title="Stage changes">' + ideIcon('plus', 12) + '</button>';
  return '<div class="ide-sc-file" data-git-diff="' + escHtml(f.path) + '" data-git-staged="' + (staged ? '1' : '0') + '" title="' + escHtml(f.path) + '">' +
    '<span class="ide-ico ' + ideFileIconClass(name, false) + '">' + ideFileIcon(name, false) + '</span>' +
    '<span class="ide-sc-fname">' + escHtml(name) + '</span>' +
    (dir ? '<span class="ide-sc-fdir">' + escHtml(dir) + '</span>' : '') +
    '<span class="ide-sc-acts">' + acts + '</span>' +
    '<span class="ide-sc-badge ' + ideGitStatusClass(code) + '">' + escHtml(code) + '</span>' +
  '</div>';
}

function ideGitParseRefBadge(refs) {
  const raw = String(refs || '');
  if (!raw) return '';
  const m = raw.match(/(?:HEAD -> )?([A-Za-z0-9._\/-]+)/);
  if (!m) return '';
  const label = m[1].replace(/^origin\//, '');
  return '<span class="ide-sc-ref">' + escHtml(label) + '</span>';
}

function ideGitRenderGraph(commits) {
  if (!commits || !commits.length) {
    return '<div class="pg-meta" style="padding:8px 10px">No commits yet.</div>';
  }
  return commits.map((c, idx) => {
    const laneCls = (c.parents && c.parents.length > 1) || (idx > 0 && commits[idx - 1].parents?.length > 1) ? 'alt' : '';
    const dotCls = c.is_head ? 'head' : (laneCls ? 'alt' : '');
    const badge = ideGitParseRefBadge(c.refs);
    return '<div class="ide-sc-commit" title="' + escHtml(c.short + ' · ' + c.subject + ' (' + c.author + ', ' + c.rel_time + ')') + '">' +
      '<span class="ide-sc-rail"><span class="ide-sc-node ' + dotCls + '"></span></span>' +
      '<span class="ide-sc-msg">' + escHtml(c.subject) + '</span>' +
      badge +
    '</div>';
  }).join('');
}

function ideRenderGitPanel(state) {
  const repoName = ideProjectName(state.workspace);
  if (!state.gitIsRepo) {
    return '<aside class="ide-tree ide-sc-panel">' +
      '<div class="ide-side-head"><span>Source Control</span><button type="button" class="ide-btn ghost icon sm" id="ide-git-refresh" title="Refresh">' + ideIcon('refresh', 13) + '</button></div>' +
      '<div class="ide-sc-empty">' +
        '<div class="ide-sc-empty-ico">' + ideIcon('git', 28) + '</div>' +
        '<b>No Git Repository</b>' +
        '<p>This folder does not have a Git repository yet. Initialize one to track changes, view diffs, commit, and see the commit graph.</p>' +
        '<button type="button" class="ide-btn primary ide-sc-fullbtn" id="ide-git-init">' + ideIcon('git', 13) + '<span>Initialize Repository</span></button>' +
        (state.gitNotice ? '<div class="ide-sc-notice">' + escHtml(state.gitNotice) + '</div>' : '') +
      '</div>' +
    '</aside>';
  }

  const staged = state.gitStaged || [];
  const unstaged = state.gitUnstaged || [];
  const totalChanges = staged.length + unstaged.length;
  const dirtyStar = totalChanges > 0 ? '*' : '';
  const commitLabel = staged.length > 0 ? 'Commit (' + staged.length + ' staged)' : 'Commit';
  const commits = state.gitCommits || [];
  const syncMeta = (state.gitAhead || state.gitBehind)
    ? ' ↑' + (state.gitAhead || 0) + ' ↓' + (state.gitBehind || 0)
    : '';

  return '<aside class="ide-tree ide-sc-panel">' +
    '<div class="ide-side-head"><span>Source Control</span>' +
      '<div class="ide-side-acts">' +
        '<button type="button" id="ide-git-refresh" title="Refresh status">' + ideIcon('refresh', 13) + '</button>' +
      '</div>' +
    '</div>' +

    '<div class="ide-sc-repo">' +
      '<span class="ide-sc-repo-name">' + ideIcon('git', 13) + '<b>' + escHtml(repoName) + '</b></span>' +
      '<span class="ide-sc-branch" title="' + escHtml(state.gitRemoteUrl || 'Local repository') + '">' + escHtml((state.gitBranch || 'main') + dirtyStar + syncMeta) + '</span>' +
    '</div>' +

    '<div class="ide-sc-composer">' +
      '<div class="ide-sc-msg-row">' +
        '<input class="ide-sc-input" id="ide-git-msg" value="' + escHtml(state.gitCommitMsg || '') + '" placeholder="Message (⌘Enter to commit)" />' +
        '<button type="button" class="ide-btn sm ide-sc-gen" id="ide-git-gen" title="Generate commit message with AI"' + (state.gitGenBusy ? ' disabled' : '') + '>' + ideIcon('sparkles', 12) + '<span>' + (state.gitGenBusy ? '…' : 'Generate') + '</span></button>' +
      '</div>' +
      '<button type="button" class="ide-btn primary ide-sc-fullbtn" id="ide-git-commit"' + (totalChanges === 0 ? ' disabled' : '') + '>' + ideIcon('check', 13) + '<span>' + escHtml(commitLabel) + '</span></button>' +
      (state.gitNotice ? '<div class="ide-sc-notice' + (state.gitNoticeErr ? ' err' : '') + '">' + escHtml(state.gitNotice) + '</div>' : '') +
    '</div>' +

    '<div class="ide-sc-scroll">' +
      (staged.length ? (
        '<div class="ide-sc-sec-head">' +
          '<span>Staged Changes</span>' +
          '<div class="ide-sc-sec-right">' +
            '<button type="button" class="ide-sc-act" id="ide-git-unstage-all" title="Unstage all">' + ideIcon('minus', 12) + '</button>' +
            '<span class="ide-tab-count">' + staged.length + '</span>' +
          '</div>' +
        '</div>' +
        staged.map(f => ideGitRenderFileRow(f, true)).join('')
      ) : '') +

      '<div class="ide-sc-sec-head">' +
        '<span>Changes</span>' +
        '<div class="ide-sc-sec-right">' +
          (unstaged.length ? '<button type="button" class="ide-sc-act" id="ide-git-stage-all" title="Stage all changes">' + ideIcon('plus', 12) + '</button>' : '') +
          '<span class="ide-tab-count">' + unstaged.length + '</span>' +
        '</div>' +
      '</div>' +
      (unstaged.length
        ? unstaged.map(f => ideGitRenderFileRow(f, false)).join('')
        : '<div class="pg-meta" style="padding:6px 12px">Working tree clean.</div>') +
    '</div>' +

    '<div class="ide-sc-graph">' +
      '<div class="ide-sc-sec-head graph">' +
        '<span>Graph</span>' +
        '<div class="ide-sc-sec-right">' +
          '<button type="button" class="ide-sc-act" id="ide-git-fetch" title="Fetch remote">' + ideIcon('refresh', 12) + '</button>' +
          '<button type="button" class="ide-sc-act" id="ide-git-pull" title="Pull">' + ideIcon('download', 12) + '</button>' +
          '<button type="button" class="ide-sc-act" id="ide-git-push" title="Push">' + ideIcon('upload', 12) + '</button>' +
        '</div>' +
      '</div>' +
      '<div class="ide-sc-graph-list">' + ideGitRenderGraph(commits) + '</div>' +
    '</div>' +
  '</aside>';
}

function ideWireGitPanel(host, state, actions) {
  host.querySelector('#ide-git-init')?.addEventListener('click', () => {
    state.gitNotice = 'Initializing repository…';
    state.gitNoticeErr = false;
    actions.render();
    ideSend({ op: 'ideGitInit' });
  });
  host.querySelector('#ide-git-refresh')?.addEventListener('click', () => ideSend({ op: 'ideGitStatus' }));
  host.querySelector('#ide-git-gen')?.addEventListener('click', () => {
    state.gitGenBusy = true;
    state.gitNotice = 'Generating commit message…';
    state.gitNoticeErr = false;
    actions.render();
    ideSend({ op: 'ideGitGenMessage' });
  });
  host.querySelector('#ide-git-msg')?.addEventListener('input', e => { state.gitCommitMsg = e.target.value; });
  host.querySelector('#ide-git-msg')?.addEventListener('keydown', e => {
    if (e.key === 'Enter') {
      e.preventDefault();
      host.querySelector('#ide-git-commit')?.click();
    }
  });
  host.querySelector('#ide-git-commit')?.addEventListener('click', () => {
    const msg = (host.querySelector('#ide-git-msg')?.value || state.gitCommitMsg || '').trim();
    if (!msg) {
      state.gitNotice = 'Enter a commit message or click Generate.';
      state.gitNoticeErr = true;
      actions.render();
      document.getElementById('ide-git-msg')?.focus();
      return;
    }
    state.gitNotice = 'Committing…';
    state.gitNoticeErr = false;
    ideSend({ op: 'ideGitCommit', message: msg });
    actions.render();
  });
  host.querySelector('#ide-git-stage-all')?.addEventListener('click', () => ideSend({ op: 'ideGitStageAll' }));
  host.querySelector('#ide-git-unstage-all')?.addEventListener('click', () => ideSend({ op: 'ideGitUnstageAll' }));
  host.querySelector('#ide-git-fetch')?.addEventListener('click', () => {
    state.gitNotice = 'Fetching…'; state.gitNoticeErr = false; actions.render(); ideSend({ op: 'ideGitFetch' });
  });
  host.querySelector('#ide-git-pull')?.addEventListener('click', () => {
    state.gitNotice = 'Pulling…'; state.gitNoticeErr = false; actions.render(); ideSend({ op: 'ideGitPull' });
  });
  host.querySelector('#ide-git-push')?.addEventListener('click', () => {
    state.gitNotice = 'Pushing…'; state.gitNoticeErr = false; actions.render(); ideSend({ op: 'ideGitPush' });
  });

  host.querySelectorAll('[data-git-stage]').forEach(btn => {
    btn.addEventListener('click', ev => { ev.stopPropagation(); ideSend({ op: 'ideGitStage', path: btn.dataset.gitStage }); });
  });
  host.querySelectorAll('[data-git-unstage]').forEach(btn => {
    btn.addEventListener('click', ev => { ev.stopPropagation(); ideSend({ op: 'ideGitUnstage', path: btn.dataset.gitUnstage }); });
  });
  host.querySelectorAll('[data-git-discard]').forEach(btn => {
    btn.addEventListener('click', ev => {
      ev.stopPropagation();
      const rel = btn.dataset.gitDiscard;
      const untracked = btn.dataset.gitUntracked === '1';
      const desc = untracked ? 'Delete untracked file "' + rel + '"?' : 'Discard all unstaged changes in "' + rel + '"?';
      ideConfirmModal({
        title: untracked ? 'Delete Untracked File' : 'Discard Changes',
        desc,
        okLabel: untracked ? 'Delete' : 'Discard',
        danger: true,
        onConfirm: () => ideSend({ op: 'ideGitDiscard', path: rel, untracked })
      });
    });
  });
  host.querySelectorAll('[data-git-diff]').forEach(row => {
    row.addEventListener('click', () => {
      state.drawerOpen = true;
      state.drawerTab = 'gitdiff';
      ideSend({ op: 'ideGitDiff', path: row.dataset.gitDiff, staged: row.dataset.gitStaged === '1' });
      actions.render();
    });
  });
}
