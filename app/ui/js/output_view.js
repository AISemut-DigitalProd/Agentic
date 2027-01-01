const OUTPUT_PANE_MIN = 340;
const OUTPUT_PANE_MAX_SHARE = 0.7;
const OUTPUT_VIEW_LABELS = { html: 'HTML', openui: 'OpenUI', '3d': '3D', diagram: 'Diagram', image: 'Image' };

function outputViewLabel(kind) {
  return OUTPUT_VIEW_LABELS[String(kind || 'file').toLowerCase()] || 'File';
}

function markActiveCard(id) {
  document.querySelectorAll('.ag-out-card').forEach(card => card.classList.toggle('active', card.dataset.outId === id));
}

function showOutputPane(visible) {
  document.getElementById('cxOutputPane').hidden = !visible;
  document.getElementById('cxOutputResizer').hidden = !visible;
  document.querySelector('.app').classList.toggle('with-output', visible);
}

window.agentCloseOutputPane = function () {
  showOutputPane(false);
  markActiveCard(null);
  window.__cxOutputId = null;
  window.__cxOutputUrl = '';
};

window.openAgentOutput = function (item) {
  if (!item || typeof item.url !== 'string' || !LOOPBACK_URL.test(item.url)) return;
  if (document.body.classList.contains('ide-full') && window.ideOpenPreviewTab) {
    window.ideOpenPreviewTab(item);
    markActiveCard(String(item.id || ''));
    return;
  }
  if (!window.isFullLayout()) window.setPanelLayout(LAYOUT_FULL);
  const frame = document.getElementById('cxOutputFrame');
  document.getElementById('cxOutBadge').textContent = outputViewLabel(item.kind);
  document.getElementById('cxOutTitle').textContent = String(item.title || 'Output');
  if (frame.dataset.url !== item.url) { frame.dataset.url = item.url; frame.src = item.url; }
  window.__cxOutputUrl = item.url;
  window.__cxOutputId = String(item.id || '');
  showOutputPane(true);
  markActiveCard(window.__cxOutputId);
};

function reloadOutputFrame() {
  const frame = document.getElementById('cxOutputFrame');
  const url = frame.dataset.url;
  if (url) frame.src = url + (url.indexOf('?') >= 0 ? '&' : '?') + 'r=' + Date.now();
}

function openOutputInNewTab() {
  const card = window.__cxOutputId ? findOutputCard(document, window.__cxOutputId) : null;
  const item = card && card.__item ? card.__item : {};
  const url = window.__cxOutputUrl || '';
  if (!url) return;
  send({ op: 'agentOpenOutput', id: window.__cxOutputId || '', title: String(item.title || ''), kind: String(item.kind || ''), url });
}

function bindOutputResizer() {
  const app = document.querySelector('.app');
  const pane = document.getElementById('cxOutputPane');
  const resizer = document.getElementById('cxOutputResizer');
  let dragging = false;
  resizer.addEventListener('mousedown', e => { dragging = true; resizer.classList.add('drag'); e.preventDefault(); });
  window.addEventListener('mousemove', e => {
    if (!dragging) return;
    const rect = app.getBoundingClientRect();
    const width = Math.max(OUTPUT_PANE_MIN, Math.min(rect.right - e.clientX, rect.width * OUTPUT_PANE_MAX_SHARE));
    pane.style.flex = '0 0 ' + width + 'px';
  });
  window.addEventListener('mouseup', () => { dragging = false; resizer.classList.remove('drag'); });
}

document.getElementById('cxOutReload').onclick = reloadOutputFrame;
document.getElementById('cxOutOpen').onclick = openOutputInNewTab;
document.getElementById('cxOutClose').onclick = window.agentCloseOutputPane;
bindOutputResizer();
