const RUNNING_STATUS_HINTS = ['running', 'step', 'berjalan', 'langkah', 'job #', 'ejecución', 'en cours', 'läuft', 'execução', '运行中', '実行中', '실행 중', 'قيد التشغيل'];
const PAUSED_STATUS_HINTS = ['paused', 'jeda', 'wait', 'pausa', 'pause', 'pausiert', 'pausado', '暂停', '一時停止', '일시 정지', 'مؤقت'];
const DONE_STATUS_HINT = 'selesai';
const DONE_STATUS_WORDS = ['done', 'selesai', 'listo', 'terminé', 'fertig', 'concluído', '已完成', '完了', '완료', 'مكتمل'];
const STOPPED_STATUS_WORDS = ['stopped', 'dihentikan', 'detenido', 'arrêté', 'gestoppt', 'parado', '已停止', '停止', '중지됨', 'متوقف'];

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
  const fallbackReady = typeof t === 'function' ? t('topbar.ready') : 'Ready';
  const raw = String(text || '');
  const isIdle = !raw || raw === 'Ready';
  window.__agentStatusIsIdle = isIdle;
  const tText = isIdle ? fallbackReady : raw;
  const l = tText.trim().toLowerCase();
  const finished = DONE_STATUS_WORDS.includes(l) || STOPPED_STATUS_WORDS.includes(l);
  if (finished) finishLiveStrip();
  if (finished && stepGroup) closeFinishedGroup(l);
  if (el) el.textContent = tText;
  if (!badge) return;
  badge.classList.remove('run', 'pause', 'ok');
  const badgeClass = badgeClassFor(l, finished);
  if (badgeClass) badge.classList.add(badgeClass);
};

window.__agentStatusIsIdle = true;
if (typeof i18nOnChange === 'function') {
  i18nOnChange(() => {
    if (window.__agentStatusIsIdle) window.agentStatus('Ready');
  });
}
