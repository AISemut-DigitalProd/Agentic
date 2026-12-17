const OUTPUT_KIND_LABELS = { html: 'HTML', openui: 'OpenUI', '3d': '3D', diagram: 'Diagram', image: 'Image' };
const OUTPUT_DEFAULT_LABEL = 'File';
const FIRST_REVISION = 1;
const LOOPBACK_URL = /^(http:\/\/127\.0\.0\.1:\d+|agentic-artifact:\/\/localhost)(\/|$)/;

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

function buildMiniPreview(item, freshUrl) {
  const wrap = document.createElement('div');
  wrap.className = 'ag-out-mini';
  wrap.title = 'Klik untuk melihat versi penuh di panel kanan';
  const iframe = document.createElement('iframe');
  iframe.className = 'ag-out-iframe';
  iframe.loading = 'lazy';
  iframe.setAttribute('sandbox', 'allow-scripts allow-same-origin');
  iframe.title = String(item.title || 'Preview');
  iframe.src = freshUrl;
  const mask = document.createElement('div');
  mask.className = 'ag-out-mini-mask';
  wrap.appendChild(iframe);
  wrap.appendChild(mask);
  return wrap;
}

function fullButtonLabel() {
  return window.openAgentOutput ? 'Lihat Penuh →' : 'Lihat Penuh (Full Tab) →';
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
    fullBtn.textContent = fullButtonLabel();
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
  del.title = 'Delete output';
  del.setAttribute('aria-label', 'Delete output');
  del.textContent = '×';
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
  hint.textContent = 'Pratinjau ringkas';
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
  if (info.isLoopback) card.appendChild(buildMiniPreview(item, info.freshUrl));
  card.appendChild(outputCardFoot());
  bindOutputCard(card, outputOpener(card, item, info));
  return card;
}
