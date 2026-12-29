const QUOTA_PAUSE_MARK = '⛔';
const USER_MARK = '▶ ';
const FINAL_MARK = '✅ ';
const QUESTION_MARK = '❓ ';
const NARRATION_MARK = '💬 ';
const NOTICE_MARK = '💡 ';
const HIDDEN_LINE_PREFIXES = ['🤖 ', '🌐 Background fetch'];
const HIDDEN_LINES = [
  'Model replied in plain text — treating it as the final answer.',
  'Model membalas dengan teks biasa — dipakai sebagai jawaban akhir.'
];
const STOP_LINE = /^(■|⚠|⛔)/;
const GROUP_END_LINE = /^(✅|■|⚠)/;

window.__agentRenderedCount = 0;

function finishStepGroup(label) {
  collapseFinishedStep(stepGroup, label);
  stepGroup = null;
}

function isHiddenLine(message) {
  return HIDDEN_LINE_PREFIXES.some(prefix => message.startsWith(prefix)) || HIDDEN_LINES.includes(message.trim());
}

function logUserLine(text) {
  if (stepGroup) settleStepGroup(stepGroup, null);
  stepGroup = null;
  endBotTurn();
  resetRunStats();
  startLiveStrip();
  bubble('user', text, outgoingImage);
  outgoingImage = null;
}

function logFinalLine(text) {
  finishStepGroup('Completed');
  hideLiveStrip();
  appendToBotTurn(buildReply(text));
  endBotTurn();
}

function logNarrationLine(text) {
  if (!stepGroup) stepGroup = beginStepGroup();
  appendStepNote(stepGroup, text);
}

function logQuestionLine(text) {
  finishStepGroup(null);
  appendQuestion(text);
}

const MARKED_LINE_HANDLERS = [
  [USER_MARK, logUserLine],
  [FINAL_MARK, logFinalLine],
  [NARRATION_MARK, logNarrationLine],
  [QUESTION_MARK, logQuestionLine],
  [NOTICE_MARK, appendNotice]
];

function logStepLine(line, message) {
  if (!stepGroup) stepGroup = beginStepGroup();
  noteRunStepLine(line);
  const body = stepGroup.querySelector('.think-body');
  const now = Date.now();
  const prev = Number(stepGroup.dataset.lastTs || now);
  const elapsedSec = Math.floor((now - prev) / MS_PER_SECOND);
  stepGroup.dataset.lastTs = String(now);
  body.appendChild(buildStepRow(line, elapsedSec));
  body.scrollTop = body.scrollHeight;
  updateStepTitle(stepGroup);
  if (STOP_LINE.test(message)) hideLiveStrip();
  if (message.startsWith(QUOTA_PAUSE_MARK)) markRunningStepsPaused(true);
  if (GROUP_END_LINE.test(message)) finishStepGroup(message.startsWith('■') ? 'Stopped' : 'Completed');
}

function logMarkedLine(message) {
  const handler = MARKED_LINE_HANDLERS.find(([mark]) => message.startsWith(mark));
  if (!handler) return false;
  handler[1](message.slice(handler[0].length));
  return true;
}

window.agentLog = function (line) {
  window.__agentRenderedCount = (window.__agentRenderedCount || 0) + 1;
  const message = String(line);
  removeLiveLine();
  if (isHiddenLine(message)) return;
  if (!logMarkedLine(message)) logStepLine(line, message);
  scrollChatToEnd();
};
