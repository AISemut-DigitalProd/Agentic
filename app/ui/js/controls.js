const RUN_BUTTON_PAUSE_CLASS = 'run-btn warn';
const RUN_BUTTON_RESUME_CLASS = 'run-btn on';
const CONTROL_ICON_ATTRIBUTES = 'width="14" height="14" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true"';
const PAUSE_BUTTON_HTML = '<svg ' + CONTROL_ICON_ATTRIBUTES + ' fill="none"><path d="M8 5v14M16 5v14"/></svg><span>Pause</span>';
const RESUME_BUTTON_HTML = '<svg ' + CONTROL_ICON_ATTRIBUTES + '><path d="M7 4l13 8-13 8z"/></svg><span>Resume</span>';
const HANDOFF_ICON_HTML = '<svg ' + CONTROL_ICON_ATTRIBUTES + ' fill="none"><path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 4v7h-7"/></svg>';

function pauseButtonHtml() {
  const label = typeof t === 'function' ? t('composer.pause') : 'Pause';
  return '<svg ' + CONTROL_ICON_ATTRIBUTES + ' fill="none"><path d="M8 5v14M16 5v14"/></svg><span>' + escHtml(label) + '</span>';
}

function resumeButtonHtml() {
  const label = typeof t === 'function' ? t('composer.resume') : 'Resume';
  return '<svg ' + CONTROL_ICON_ATTRIBUTES + '><path d="M7 4l13 8-13 8z"/></svg><span>' + escHtml(label) + '</span>';
}

document.getElementById('agentStop').onclick = () => send({ op: 'agentStop' });
document.getElementById('agentPause').onclick = () => send({
  op: 'agentPauseToggle',
  model: typeof chosenModel === 'string' ? chosenModel : ''
});

function renderRunControls(state) {
  const pBtn = document.getElementById('agentPause');
  const sBtn = document.getElementById('agentStop');
  if (pBtn) {
    if (state.running) {
      pBtn.hidden = false;
      pBtn.innerHTML = pauseButtonHtml();
      pBtn.className = RUN_BUTTON_PAUSE_CLASS;
    } else if (state.paused) {
      pBtn.hidden = false;
      pBtn.innerHTML = resumeButtonHtml();
      pBtn.className = RUN_BUTTON_RESUME_CLASS;
    } else {
      pBtn.hidden = true;
    }
  }
  if (sBtn) sBtn.hidden = !(state.running || state.paused || state.question);
  window.__agentRunning = Boolean(state.running);
  markRunningStepsPaused(Boolean(state.paused) && !state.running);
}

function renderHandoffBanner(notice) {
  const hb = document.getElementById('handoffBanner');
  if (!hb) return;
  hb.hidden = !notice;
  if (notice) hb.innerHTML = HANDOFF_ICON_HTML + '<span>' + escHtml(notice) + '</span>';
}
