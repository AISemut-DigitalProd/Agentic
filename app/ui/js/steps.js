const STEP_TITLE_RUNNING = 'Bekerja…';
const STEP_TITLE_PAUSED = 'Dijeda';
const STEP_TITLE_WAITING = 'Menunggu izin';
const STEP_TITLE_STOPPED = 'Dihentikan';
const STEP_TITLE_WORKED = 'Bekerja selama ';
const MIN_SHOWN_GROUP_SECONDS = 1;
const STOPPED_LABEL = 'Stopped';
const USER_TOGGLED_FLAG = '1';
const SCROLL_STEP_BODY_TO_END = 99999;
const THINK_HEAD_HTML = '<button type="button" class="think-head" aria-expanded="true">' +
  '<span class="think-spin">' + CHAT_ICONS.spinner + '</span>' +
  '<span class="think-title">' + STEP_TITLE_RUNNING + '</span>' +
  '<span class="think-chev">' + CHAT_ICONS.chevron + '</span></button><div class="think-body"></div>';

function stepCount(wrap) {
  return wrap.querySelectorAll('.step-row:not(.live):not(.thought)').length;
}

function updateStepTitle(wrap) {
  const state = wrap.dataset.state;
  const title = wrap.querySelector('.think-title');
  title.textContent = state === 'running' ? runningStepTitle(wrap) : finishedStepTitle(wrap, state);
}

function runningStepTitle(wrap) {
  if (wrap.classList.contains('paused')) return STEP_TITLE_PAUSED;
  if (wrap.classList.contains('waiting')) return STEP_TITLE_WAITING;
  return wrap.dataset.note || STEP_TITLE_RUNNING;
}

function finishedStepTitle(wrap, state) {
  const count = stepCount(wrap) + ' langkah';
  if (state === 'stopped') return STEP_TITLE_STOPPED + ' · ' + count;
  const seconds = Number(wrap.dataset.seconds || 0);
  if (seconds < MIN_SHOWN_GROUP_SECONDS) return count + ' selesai';
  return STEP_TITLE_WORKED + formatDuration(seconds) + ' · ' + count;
}

function setStepOpen(wrap, open, fromUser) {
  if (!wrap) return;
  wrap.classList.toggle('open', open);
  if (fromUser) wrap.dataset.userToggled = USER_TOGGLED_FLAG;
  const head = wrap.querySelector('.think-head');
  if (head) head.setAttribute('aria-expanded', String(open));
}

function stepUserToggled(wrap) {
  return wrap.dataset.userToggled === USER_TOGGLED_FLAG;
}

function collapseStepUnlessUserToggled(wrap) {
  if (wrap && !stepUserToggled(wrap)) setStepOpen(wrap, false, false);
}

function settleStepGroup(wrap, label) {
  const live = wrap.querySelector('.step-row.live');
  if (live) settleLiveRow(live);
  if (wrap.dataset.state === 'running') wrap.dataset.seconds = String(elapsedSecondsSince(Number(wrap.dataset.startTs)));
  wrap.dataset.state = label === STOPPED_LABEL ? 'stopped' : 'done';
  wrap.classList.add('done');
  wrap.classList.toggle('stopped', wrap.dataset.state === 'stopped');
  updateStepTitle(wrap);
}

function collapseFinishedStep(wrap, label) {
  if (!wrap) return;
  settleStepGroup(wrap, label);
  wrap.querySelector('.think-body').scrollTop = SCROLL_STEP_BODY_TO_END;
  collapseStepUnlessUserToggled(wrap);
}

function beginStepGroup() {
  addLiveSegment();
  const wrap = document.createElement('div');
  wrap.className = 'think open';
  wrap.dataset.lastTs = String(Date.now());
  wrap.dataset.startTs = wrap.dataset.lastTs;
  wrap.dataset.state = 'running';
  wrap.innerHTML = THINK_HEAD_HTML;
  wrap.querySelector('.think-head').onclick = () => setStepOpen(wrap, !wrap.classList.contains('open'), true);
  return appendToBotTurn(wrap);
}

function appendStepNote(wrap, text) {
  const body = wrap.querySelector('.think-body');
  const note = document.createElement('div');
  note.className = 'step-note';
  note.innerHTML = renderInlineMd(text);
  body.appendChild(note);
  body.scrollTop = body.scrollHeight;
  wrap.dataset.note = note.textContent.trim();
  updateStepTitle(wrap);
}

function toggleRunningStepsClass(className, on) {
  document.querySelectorAll('.think[data-state="running"]').forEach(wrap => {
    wrap.classList.toggle(className, on);
    updateStepTitle(wrap);
  });
}

function markRunningStepsPaused(paused) {
  toggleRunningStepsClass('paused', paused);
}

function markRunningStepsWaiting(waiting) {
  toggleRunningStepsClass('waiting', waiting);
}
