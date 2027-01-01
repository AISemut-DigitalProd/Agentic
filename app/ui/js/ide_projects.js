const IDE_TEMPLATES = [
  { id: 'web', title: 'Web App', desc: 'HTML, CSS, JS starter', badge: 'WEB' },
  { id: 'node', title: 'Node.js', desc: 'ES module + package.json', badge: 'JS' },
  { id: 'python', title: 'Python', desc: 'main.py entry script', badge: 'PY' },
  { id: 'rust', title: 'Rust Cargo', desc: 'Cargo.toml + src/main.rs', badge: 'RS' },
  { id: 'blank', title: 'Blank', desc: 'README + .gitignore', badge: 'DIR' }
];

const ideProjectsState = {
  list: [],
  defaultRoot: '',
  activeWorkspace: '',
  selectedTemplate: 'web',
  modalOpen: false
};

function ideProjectName(path) {
  const clean = String(path || '').replace(/[\\/]+$/, '');
  return clean.split(/[\\/]/).pop() || 'Project';
}

function ideOpenNewProjectModal() {
  if (document.getElementById('ideNewProjScrim')) return;
  const scrim = document.createElement('div');
  scrim.id = 'ideNewProjScrim';
  scrim.className = 'pg-scrim ide-modal-scrim';
  const templatesHtml = IDE_TEMPLATES.map(tpl =>
    '<button type="button" class="ide-tpl-card' + (tpl.id === ideProjectsState.selectedTemplate ? ' on' : '') + '" data-tpl="' + tpl.id + '">' +
      '<span class="ide-tpl-badge">' + tpl.badge + '</span>' +
      '<span><b>' + escHtml(tpl.title) + '</b><small>' + escHtml(tpl.desc) + '</small></span>' +
    '</button>'
  ).join('');
  scrim.innerHTML =
    '<div class="pg-dialog ide-proj-dialog" role="dialog" aria-modal="true" aria-labelledby="ideNewProjTitle">' +
      '<h3 class="pg-card-title" id="ideNewProjTitle">Create Code Project</h3>' +
      '<p class="pg-card-desc">Start a new coding workspace and open it in Full IDE mode with AI assistance.</p>' +
      '<label class="pg-field"><span class="pg-label">Project name</span>' +
        '<input class="pg-input" id="ideProjName" placeholder="my-awesome-app" autocomplete="off" /></label>' +
      '<label class="pg-field"><span class="pg-label">Parent folder</span>' +
        '<input class="pg-input" id="ideProjParent" placeholder="/path/to/projects" value="' + escHtml(ideProjectsState.defaultRoot) + '" autocomplete="off" /></label>' +
      '<div class="pg-field"><span class="pg-label">Template</span>' +
        '<div class="ide-tpl-grid">' + templatesHtml + '</div></div>' +
      '<label class="pg-toggle"><span class="pg-toggle-text"><span class="pg-label">Open in Full IDE</span>' +
        '<span class="pg-hint">Expand editor to fill the entire window immediately.</span></span>' +
        '<input type="checkbox" class="pg-switch" id="ideProjFullIde" checked /></label>' +
      '<div id="ideProjErr" class="pg-status pg-error" hidden></div>' +
      '<div class="pg-actions pg-dialog-actions">' +
        '<button type="button" class="pg-btn ghost" id="ideProjCancel">Cancel</button>' +
        '<button type="button" class="pg-btn primary" id="ideProjCreate">Create & Open</button>' +
      '</div>' +
    '</div>';
  document.body.appendChild(scrim);
  const close = () => scrim.remove();
  scrim.addEventListener('click', e => { if (e.target === scrim) close(); });
  scrim.querySelector('#ideProjCancel').onclick = close;
  scrim.querySelectorAll('[data-tpl]').forEach(btn => {
    btn.onclick = () => {
      ideProjectsState.selectedTemplate = btn.dataset.tpl;
      scrim.querySelectorAll('[data-tpl]').forEach(b => b.classList.toggle('on', b.dataset.tpl === ideProjectsState.selectedTemplate));
    };
  });
  const submit = () => {
    const name = scrim.querySelector('#ideProjName').value.trim();
    const parentDir = scrim.querySelector('#ideProjParent').value.trim();
    const openFullIde = scrim.querySelector('#ideProjFullIde').checked;
    const err = scrim.querySelector('#ideProjErr');
    if (!name) {
      err.hidden = false;
      err.textContent = 'Enter a project name.';
      scrim.querySelector('#ideProjName').focus();
      return;
    }
    err.hidden = true;
    send({ op: 'ideCreateProject', name, parentDir, template: ideProjectsState.selectedTemplate, openFullIde });
    close();
  };
  scrim.querySelector('#ideProjCreate').onclick = submit;
  scrim.querySelector('#ideProjName').addEventListener('keydown', e => {
    if (e.key === 'Enter') { e.preventDefault(); submit(); }
    else if (e.key === 'Escape') { e.preventDefault(); close(); }
  });
  setTimeout(() => scrim.querySelector('#ideProjName')?.focus(), 20);
}

function ideOpenProjectByPath(path, name, fullIde) {
  if (!path) return;
  send({ op: 'ideOpenProject', path, name: name || ideProjectName(path), openFullIde: Boolean(fullIde) });
}

const IDE_CHAT_WIDTH_KEY = 'mochiagent.ideChatWidth';

function ideApplyChatWidth(px) {
  const w = Math.max(290, Math.min(680, Math.round(px || 400)));
  document.documentElement.style.setProperty('--ide-chat-w', w + 'px');
  return w;
}

function ideMountChatResizer() {
  const agent = document.getElementById('pane-agent');
  if (!agent) return;
  try {
    const saved = Number(window.localStorage?.getItem(IDE_CHAT_WIDTH_KEY));
    if (saved >= 290 && saved <= 680) ideApplyChatWidth(saved);
    else ideApplyChatWidth(400);
  } catch (_) {
    ideApplyChatWidth(400);
  }
  if (document.getElementById('ideChatResizer')) return;
  const bar = document.createElement('div');
  bar.id = 'ideChatResizer';
  bar.title = 'Drag to resize chat panel';
  agent.before(bar);

  let startX = 0;
  let startW = 400;
  const onMove = ev => {
    const dx = startX - ev.clientX;
    const w = ideApplyChatWidth(startW + dx);
    try { window.localStorage?.setItem(IDE_CHAT_WIDTH_KEY, String(w)); } catch (_) {}
  };
  const onUp = () => {
    bar.classList.remove('dragging');
    document.body.style.userSelect = '';
    window.removeEventListener('pointermove', onMove);
    window.removeEventListener('pointerup', onUp);
  };
  bar.addEventListener('pointerdown', ev => {
    ev.preventDefault();
    startX = ev.clientX;
    startW = agent.getBoundingClientRect().width || 400;
    bar.classList.add('dragging');
    document.body.style.userSelect = 'none';
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  });
}

function ideToggleChat() {
  const isFull = document.body.classList.contains('ide-full');
  if (!isFull) {
    ideEnterFullMode();
    return;
  }
  const hidden = document.body.classList.toggle('ide-chat-hidden');
  const agent = document.getElementById('pane-agent');
  if (agent) agent.hidden = hidden;
  if (typeof ideState !== 'undefined') ideState.aiOpen = !hidden;
  if (!hidden) document.getElementById('prompt')?.focus();
  if (typeof ideRenderPage === 'function') ideRenderPage();
}

function ideEnterFullMode() {
  ideMountChatResizer();
  document.body.classList.remove('ide-chat-hidden');
  if (typeof ideState !== 'undefined') ideState.aiOpen = true;
  if (typeof pgOpen === 'function' && typeof IDE_PAGE !== 'undefined') pgOpen(IDE_PAGE);
  else window.plPane('ide');
  if (typeof window.setPanelLayout === 'function') window.setPanelLayout('ide');
  else send({ op: 'agentLayout', mode: 'ide' });
  document.body.classList.remove('agent-full');
  document.body.classList.add('ide-full');
  const pane = document.getElementById('pane-ide');
  if (pane) pane.hidden = false;
  const agent = document.getElementById('pane-agent');
  if (agent) agent.hidden = false;
  if (typeof ideRenderPage === 'function') ideRenderPage();
}

function ideExitFullMode() {
  document.body.classList.remove('ide-full', 'ide-chat-hidden');
  if (typeof window.setPanelLayout === 'function') window.setPanelLayout('side');
  else send({ op: 'agentLayout', mode: 'side' });
  if (typeof window.plPane === 'function') window.plPane('agent');
}

function ideMountSidebarProjects() {
  const newBtn = document.getElementById('cxNewThread');
  const chat = document.getElementById('shellChat');
  if (!newBtn || !chat || document.getElementById('cxProjectsWrap')) return;

  const newProj = document.createElement('button');
  newProj.type = 'button';
  newProj.id = 'cxNewProject';
  newProj.className = 'cx-new-proj';
  newProj.innerHTML = '<span>+ Project</span>';
  newProj.title = 'Create a new Code Project';
  newProj.onclick = () => {
    send({ op: 'ideProjectsList' });
    ideOpenNewProjectModal();
  };

  const row = document.createElement('div');
  row.className = 'cx-create-row';
  newBtn.before(row);
  row.append(newBtn, newProj);

  const wrap = document.createElement('div');
  wrap.id = 'cxProjectsWrap';
  wrap.className = 'cx-projects';
  wrap.hidden = true;
  const search = chat.querySelector('.cx-search');
  if (search) search.before(wrap);
  else chat.append(wrap);
}

function ideRenderSidebarProjects() {
  ideMountSidebarProjects();
  const wrap = document.getElementById('cxProjectsWrap');
  if (!wrap) return;
  const list = ideProjectsState.list || [];
  wrap.hidden = list.length === 0;
  if (!list.length) return;
  const head = document.createElement('div');
  head.className = 'cx-group-title cx-proj-head';
  head.textContent = 'Projects';
  const rows = list.slice(0, 6).map(p => {
    const item = document.createElement('div');
    item.className = 'cx-proj-row' + (p.path === ideProjectsState.activeWorkspace ? ' active' : '');
    const nameBtn = document.createElement('button');
    nameBtn.type = 'button';
    nameBtn.className = 'cx-proj-name';
    nameBtn.title = p.path;
    nameBtn.textContent = p.name;
    nameBtn.onclick = () => ideOpenProjectByPath(p.path, p.name, false);
    const ideBtn = document.createElement('button');
    ideBtn.type = 'button';
    ideBtn.className = 'cx-proj-ide';
    ideBtn.title = 'Open in Full IDE';
    ideBtn.textContent = 'IDE';
    ideBtn.onclick = e => {
      e.stopPropagation();
      ideOpenProjectByPath(p.path, p.name, true);
    };
    const delBtn = document.createElement('button');
    delBtn.type = 'button';
    delBtn.className = 'cx-proj-del';
    delBtn.title = 'Remove from project list (keeps files on disk)';
    delBtn.textContent = '×';
    delBtn.onclick = e => {
      e.stopPropagation();
      if (window.confirm('Remove "' + p.name + '" from the list? Files on disk will NOT be deleted.')) {
        send({ op: 'ideRemoveProject', id: p.id });
      }
    };
    item.append(nameBtn, ideBtn, delBtn);
    return item;
  });
  wrap.replaceChildren(head, ...rows);
}

window.ideProjectsRender = function (p) {
  if (!p) return;
  if (Array.isArray(p.projects)) ideProjectsState.list = p.projects;
  if (p.defaultRoot) ideProjectsState.defaultRoot = p.defaultRoot;
  if (p.activeWorkspace) ideProjectsState.activeWorkspace = p.activeWorkspace;
  ideRenderSidebarProjects();
  if (typeof ideState !== 'undefined' && Array.isArray(p.projects)) {
    ideState.projects = p.projects;
    if (p.error) ideState.error = p.error;
    else if (p.notice) ideState.notice = p.notice;
    if (typeof ideRenderPage === 'function' && document.getElementById('pane-ide') && !document.getElementById('pane-ide').hidden) {
      ideRenderPage();
    }
  }
};

window.ideProjectOpened = function (p) {
  if (!p) return;
  if (p.fullIde) ideEnterFullMode();
  else if (typeof pgOpen === 'function' && typeof IDE_PAGE !== 'undefined') pgOpen(IDE_PAGE);
  if (p.entryFile) {
    setTimeout(() => send({ op: 'ideReadFile', workspace: p.workspace, path: p.entryFile }), 120);
  }
};

document.addEventListener('DOMContentLoaded', () => {
  ideMountSidebarProjects();
  ideMountChatResizer();
  setTimeout(() => send({ op: 'ideProjectsList' }), 400);
});
