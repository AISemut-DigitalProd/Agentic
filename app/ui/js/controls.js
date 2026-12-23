const RUN_BUTTON_PAUSE_CLASS = 'run-btn warn';
const RUN_BUTTON_RESUME_CLASS = 'run-btn on';

document.getElementById('agentStop').onclick = () => send({ op: 'agentStop' });
document.getElementById('agentPause').onclick = () => send({ op: 'agentPauseToggle' });

function renderRunControls(state) {
  const pBtn = document.getElementById('agentPause');
  const sBtn = document.getElementById('agentStop');
  if (pBtn) {
    if (state.running) {
      pBtn.hidden = false;
      pBtn.textContent = '⏸ Pause';
      pBtn.className = RUN_BUTTON_PAUSE_CLASS;
    } else if (state.paused) {
      pBtn.hidden = false;
      pBtn.textContent = '▶ Resume';
      pBtn.className = RUN_BUTTON_RESUME_CLASS;
    } else {
      pBtn.hidden = true;
    }
  }
  if (sBtn) sBtn.hidden = !(state.running || state.paused || state.question);
}

function renderHandoffBanner(notice) {
  const hb = document.getElementById('handoffBanner');
  if (!hb) return;
  hb.hidden = !notice;
  if (notice) hb.textContent = '↻ ' + notice;
}
