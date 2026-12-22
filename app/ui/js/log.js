const MS_PER_SECOND = 1000;

window.__agentRenderedCount = 0;

function finishStepGroup(label) {
  collapseFinishedStep(stepGroup, label);
  stepGroup = null;
}

function logConversationLine(message) {
  const final = message.startsWith('✅ ');
  if (stepGroup && final) collapseFinishedStep(stepGroup, 'Completed');
  else if (stepGroup) stepGroup.querySelector('.stxt').textContent = 'Activity';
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
  const item = bubble(question ? 'question' : 'user', message.slice(2), question ? null : outgoingImage);
  if (!question) outgoingImage = null;
  if (question) {
    const label = document.createElement('strong');
    label.textContent = 'Agent needs your input';
    label.style.cssText = 'display:block;font-size:11px;color:var(--dim);margin-bottom:4px';
    item.prepend(label);
  }
}

function logStepLine(line, message) {
  if (!stepGroup) stepGroup = beginStepGroup();
  noteRunStepLine(line);
  const body = stepGroup.querySelector('.stepbody');
  const now = Date.now();
  const prev = Number(stepGroup.dataset.lastTs || now);
  const elapsedSec = Math.floor((now - prev) / MS_PER_SECOND);
  stepGroup.dataset.lastTs = String(now);
  body.appendChild(buildStepRow(line, elapsedSec));
  const n = body.children.length;
  stepGroup.querySelector('.scount').textContent = n + (n === 1 ? ' step' : ' steps');
  if (/^(■|⚠)/.test(message)) hideLiveStrip();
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
