const MS_PER_SECOND = 1000;
const QUOTA_PAUSE_MARK = '⛔';

window.__agentRenderedCount = 0;

function finishStepGroup(label) {
  collapseFinishedStep(stepGroup, label);
  stepGroup = null;
}

function logConversationLine(message) {
  const final = message.startsWith('✅ ');
  if (stepGroup && final) collapseFinishedStep(stepGroup, 'Completed');
  else if (stepGroup) settleStepGroup(stepGroup, null);
  stepGroup = null;
  const question = message.startsWith('❓ ');
  if (message.startsWith('▶ ')) {
    resetRunStats();
    startLiveStrip();
  }
  if (final) {
    hideLiveStrip();
    buildResultCard(message.slice(2));
    return;
  }
  bubble(question ? 'question' : 'user', message.slice(2), question ? null : outgoingImage);
  if (!question) outgoingImage = null;
}

function logStepLine(line, message) {
  if (!stepGroup) stepGroup = beginStepGroup();
  noteRunStepLine(line);
  const body = stepGroup.querySelector('.think-body');
  const now = Date.now();
  const prev = Number(stepGroup.dataset.lastTs || now);
  const elapsedSec = Math.floor((now - prev) / MS_PER_SECOND);
  stepGroup.dataset.lastTs = String(now);
  body.appendChild(buildStepRow(line, elapsedSec));
  updateStepTitle(stepGroup);
  if (/^(■|⚠|⛔)/.test(message)) hideLiveStrip();
  if (message.startsWith(QUOTA_PAUSE_MARK)) markRunningStepsPaused(true);
  if (/^(✅|■|⚠)/.test(message)) finishStepGroup(message.startsWith('■') ? 'Stopped' : 'Completed');
}

window.agentLog = function (line) {
  window.__agentRenderedCount = (window.__agentRenderedCount || 0) + 1;
  const message = String(line);
  removeLiveLine();
  if (message.startsWith('💡 ')) {
    bubble('bot', message.slice(3));
    return;
  }
  if (message.startsWith('❓ ') || message.startsWith('▶ ') || message.startsWith('✅ ')) {
    logConversationLine(message);
    return;
  }
  logStepLine(line, message);
  scrollChatToEnd();
};
