const STEP_TITLE_RUNNING = 'Berpikir…';
const STEP_TITLE_PAUSED = 'Dijeda';
const STEP_TITLES = { done: 'Selesai berpikir', stopped: 'Dihentikan' };
const STOPPED_LABEL = 'Stopped';
const USER_TOGGLED_FLAG = '1';
const SCROLL_STEP_BODY_TO_END = 99999;
const THINK_HEAD_HTML = '<button type="button" class="think-head" aria-expanded="true">' +
  '<span class="think-spin">' + CHAT_ICONS.spinner + '</span>' +
  '<span class="think-title">' + STEP_TITLE_RUNNING + '</span>' +
  '<span class="think-chev">' + CHAT_ICONS.chevron + '</span></button><div class="think-body"></div>';

function stepCount(wrap) {
  return wrap.querySelectorAll('.step-row:not(.live)').length;
}

function updateStepTitle(wrap) {
  const state = wrap.dataset.state;
  const title = wrap.querySelector('.think-title');
  if (state === 'running') {
    title.textContent = wrap.classList.contains('paused') ? STEP_TITLE_PAUSED : STEP_TITLE_RUNNING;
    return;
  }
  title.textContent = STEP_TITLES[state] + ' (' + stepCount(wrap) + ' langkah)';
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
  if (live) live.remove();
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
  hideWelcome();
  addLiveSegment();
  const chat = document.getElementById('chat');
  const wrap = document.createElement('div');
  wrap.className = 'think open';
  wrap.dataset.lastTs = String(Date.now());
  wrap.dataset.state = 'running';
  wrap.innerHTML = THINK_HEAD_HTML;
  wrap.querySelector('.think-head').onclick = () => setStepOpen(wrap, !wrap.classList.contains('open'), true);
  chat.appendChild(wrap);
  chat.scrollTop = chat.scrollHeight;
  return wrap;
}

function markRunningStepsPaused(paused) {
  document.querySelectorAll('.think[data-state="running"]').forEach(wrap => {
    wrap.classList.toggle('paused', paused);
    updateStepTitle(wrap);
  });
}
