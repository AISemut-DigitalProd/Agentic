const RUNNING_STATUS_HINTS = ['running', 'step', 'berjalan', 'langkah', 'job #'];
const PAUSED_STATUS_HINTS = ['paused', 'jeda', 'wait'];
const DONE_STATUS_HINT = 'selesai';
const DONE_STATUS_WORDS = ['done', 'selesai'];
const STOPPED_STATUS_WORDS = ['stopped', 'dihentikan'];

function closeFinishedGroup(lower) {
  removeLiveLine();
  finishStepGroup(STOPPED_STATUS_WORDS.includes(lower) ? 'Stopped' : 'Completed');
}

function badgeClassFor(lower, finished) {
  if (RUNNING_STATUS_HINTS.some(hint => lower.includes(hint))) return 'run';
  if (PAUSED_STATUS_HINTS.some(hint => lower.includes(hint))) return 'pause';
  if (finished || lower.includes(DONE_STATUS_HINT)) return 'ok';
  return '';
}

window.agentStatus = function (text) {
  const el = document.getElementById('agentState');
  const badge = document.getElementById('agentBadge');
  const t = String(text || 'Ready');
  const l = t.trim().toLowerCase();
  const finished = DONE_STATUS_WORDS.includes(l) || STOPPED_STATUS_WORDS.includes(l);
  if (finished) hideLiveStrip();
  if (finished && stepGroup) closeFinishedGroup(l);
  if (el) el.textContent = t;
  if (!badge) return;
  badge.classList.remove('run', 'pause', 'ok');
  const badgeClass = badgeClassFor(l, finished);
  if (badgeClass) badge.classList.add(badgeClass);
};
