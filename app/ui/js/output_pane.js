function findOutputCard(root, id) {
  return Array.from(root.querySelectorAll('.ag-out-card')).find(card => card.dataset.outId === id) || null;
}

function updateRevisionBadge(card, revision) {
  let rev = card.querySelector('.ag-out-rev');
  if (revision <= FIRST_REVISION) {
    if (rev) rev.remove();
    return;
  }
  if (!rev) {
    rev = revisionBadge(revision);
    const top = card.querySelector('.ag-out-top');
    if (top) top.insertBefore(rev, top.querySelector('.ag-out-del'));
  }
  rev.textContent = 'v' + revision;
}

function updateSummary(card, summaryText) {
  let summary = card.querySelector('.ag-out-sum');
  if (!summaryText) {
    if (summary) summary.remove();
    return;
  }
  if (!summary) {
    summary = document.createElement('div');
    summary.className = 'ag-out-sum';
    card.insertBefore(summary, card.querySelector('.ag-out-mini') || card.querySelector('.ag-out-foot'));
  }
  summary.textContent = summaryText;
}

function updateMiniPreview(card, item, freshUrl) {
  const miniFrame = card.querySelector('.ag-out-iframe');
  if (miniFrame) miniFrame.src = freshUrl;
  else card.insertBefore(buildMiniPreview(item, freshUrl), card.querySelector('.ag-out-foot'));
}

function refreshOpenOutputFrame(id, freshUrl) {
  if (window.__cxOutputId !== id) return;
  const frame = document.getElementById('cxOutputFrame');
  if (frame) { frame.dataset.url = freshUrl; frame.src = freshUrl; }
  window.__cxOutputUrl = freshUrl;
}

function updateOutputCard(card, item, info) {
  card.__item = item;
  const badge = card.querySelector('.ag-out-kind');
  if (badge) badge.textContent = info.label;
  const title = card.querySelector('.ag-out-title');
  if (title) title.textContent = String(item.title || 'Output');
  updateRevisionBadge(card, info.revision);
  updateSummary(card, String(item.summary || ''));
  if (info.isLoopback) updateMiniPreview(card, item, info.freshUrl);
  bindOutputCard(card, outputOpener(card, item, info));
  refreshOpenOutputFrame(info.id, info.freshUrl);
}

window.agentOutput = function (item) {
  if (!item || !item.id) return;
  const chat = document.getElementById('chat');
  if (!chat) return;
  const info = describeOutput(item);
  hideWelcome();
  const existing = findOutputCard(chat, info.id);
  if (existing) {
    updateOutputCard(existing, item, info);
    return;
  }
  chat.appendChild(createOutputCard(item, info));
  chat.scrollTop = chat.scrollHeight;
};

function hideOutputPane() {
  if (window.agentCloseOutputPane) {
    window.agentCloseOutputPane();
    return;
  }
  const pane = document.getElementById('cxOutputPane');
  const resizer = document.getElementById('cxOutputResizer');
  if (pane) pane.hidden = true;
  if (resizer) resizer.hidden = true;
}

window.agentOutputRemove = function (id) {
  const key = String(id || '');
  if (!key) return;
  document.querySelectorAll('.ag-out-card').forEach(card => {
    if (card.dataset.outId === key) card.remove();
  });
  if (window.__cxOutputId !== key) return;
  hideOutputPane();
  window.__cxOutputId = null;
  window.__cxOutputUrl = '';
};
