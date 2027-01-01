const OUTPUT_KIND_LABELS = { html: 'HTML', openui: 'OpenUI', '3d': '3D', diagram: 'Diagram', image: 'Image' };
const OUTPUT_DEFAULT_LABEL = 'File';
const OUTPUT_ICON_ATTRIBUTES = 'viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"';
const OUTPUT_ICON_EXPAND = '<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>';
const OUTPUT_ICON_TRASH = '<path d="M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v6M14 11v6"/>';
const OUTPUT_ICON_SIZE = 14;
const OUTPUT_DELETE_LABEL = 'Delete output';
const FIRST_REVISION = 1;
const LOOPBACK_URL = /^agentic-artifact:\/\/localhost(\/|$)/;

function describeOutput(item) {
  const kind = String(item.kind || 'file').toLowerCase();
  const revision = Number(item.revision || FIRST_REVISION);
  const rawUrl = String(item.url || '');
  const freshUrl = revision > FIRST_REVISION
    ? rawUrl + (rawUrl.indexOf('?') >= 0 ? '&' : '?') + 'v=' + revision
    : rawUrl;
  return {
    id: String(item.id),
    kind,
    label: OUTPUT_KIND_LABELS[kind] || OUTPUT_DEFAULT_LABEL,
    revision,
    freshUrl,
    isLoopback: LOOPBACK_URL.test(freshUrl)
  };
}

function outputIcon(paths) {
  return '<svg width="' + OUTPUT_ICON_SIZE + '" height="' + OUTPUT_ICON_SIZE + '" ' + OUTPUT_ICON_ATTRIBUTES + '>' + paths + '</svg>';
}

function fullButtonLabel() {
  if (document.body.classList.contains('ide-full') && window.ideOpenPreviewTab) return 'Open in IDE tab';
  return window.openAgentOutput ? 'Open in pane' : 'Open in full tab';
}

function outputOpener(card, item, info) {
  return function () {
    const current = card.__item || item;
    if (window.openAgentOutput) {
      window.openAgentOutput(current);
      return;
    }
    send({ op: 'agentOpenOutput', id: info.id, title: String(current.title || ''), kind: info.kind, url: String(current.url || '') });
  };
}

function bindOutputCard(card, open) {
  const fullBtn = card.querySelector('.ag-out-fullbtn');
  if (fullBtn) {
    fullBtn.innerHTML = outputIcon(OUTPUT_ICON_EXPAND) + '<span>' + fullButtonLabel() + '</span>';
    fullBtn.onclick = function (e) { e.stopPropagation(); open(); };
  }
  card.onclick = open;
  card.onkeydown = function (e) {
    if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); open(); }
  };
}

function revisionBadge(revision) {
  const rev = document.createElement('span');
  rev.className = 'ag-out-rev';
  rev.textContent = 'v' + revision;
  return rev;
}

function outputDeleteButton(id) {
  const del = document.createElement('button');
  del.className = 'ag-out-del';
  del.type = 'button';
  del.title = OUTPUT_DELETE_LABEL;
  del.setAttribute('aria-label', OUTPUT_DELETE_LABEL);
  del.innerHTML = outputIcon(OUTPUT_ICON_TRASH);
  del.onclick = function (e) {
    e.stopPropagation();
    send({ op: 'agentDeleteOutput', id: id });
  };
  return del;
}

function outputCardTop(item, info) {
  const top = document.createElement('div');
  top.className = 'ag-out-top';
  const badge = document.createElement('span');
  badge.className = 'ag-out-kind';
  badge.textContent = info.label;
  const title = document.createElement('b');
  title.className = 'ag-out-title';
  title.textContent = String(item.title || 'Output');
  top.appendChild(badge);
  top.appendChild(title);
  if (info.revision > FIRST_REVISION) top.appendChild(revisionBadge(info.revision));
  top.appendChild(outputDeleteButton(info.id));
  return top;
}

function outputCardFoot() {
  const foot = document.createElement('div');
  foot.className = 'ag-out-foot';
  const hint = document.createElement('span');
  hint.className = 'ag-out-hint';
  hint.textContent = 'Quick preview';
  const fullBtn = document.createElement('button');
  fullBtn.className = 'ag-out-fullbtn';
  fullBtn.type = 'button';
  foot.appendChild(hint);
  foot.appendChild(fullBtn);
  return foot;
}

function createOutputCard(item, info) {
  const card = document.createElement('div');
  card.className = 'ag-out-card';
  card.dataset.outId = info.id;
  card.__item = item;
  card.setAttribute('role', 'button');
  card.tabIndex = 0;
  card.appendChild(outputCardTop(item, info));
  const summaryText = String(item.summary || '');
  if (summaryText) {
    const summary = document.createElement('div');
    summary.className = 'ag-out-sum';
    summary.textContent = summaryText;
    card.appendChild(summary);
  }
  const open = outputOpener(card, item, info);
  if (info.isLoopback) card.appendChild(buildMiniPreview(item, info, open));
  card.appendChild(outputCardFoot());
  bindOutputCard(card, open);
  return card;
}
