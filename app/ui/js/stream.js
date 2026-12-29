const STREAM_TAIL_CHARS = 260;
const INLINE_PREVIEW_MAX_CHARS = 90;
const STREAM_VERBS = { thinking: 'Berpikir', planning: 'Merencanakan' };
const STREAM_PLANNING_TEXT = 'menyusun langkah berikutnya…';
const STRUCTURED_CONTENT = /^(\{|\[|```)/;

function ensureLiveLine(body) {
  let live = body.querySelector('.step-row.live');
  if (live) return live;
  live = document.createElement('div');
  live.className = 'step-row k-think live';
  live.innerHTML =
    '<span class="step-ico">' + CHAT_ICONS.spinner + '</span>' +
    '<div class="step-main"><span class="step-verb"></span><span class="step-desc"></span><div class="step-stream"></div></div>';
  body.appendChild(live);
  return live;
}

function liveStepLine() {
  if (!stepGroup) stepGroup = beginStepGroup();
  const body = stepGroup.querySelector('.think-body');
  const live = ensureLiveLine(body);
  body.scrollTop = body.scrollHeight;
  return live;
}

function showThinking(think) {
  const live = liveStepLine();
  const preview = think.replace(/\s+/g, ' ').trim();
  const streamEl = live.querySelector('.step-stream');
  const descEl = live.querySelector('.step-desc');
  live.querySelector('.step-verb').textContent = STREAM_VERBS.thinking;
  const inline = preview.length <= INLINE_PREVIEW_MAX_CHARS;
  descEl.textContent = inline ? preview : '';
  streamEl.textContent = inline ? '' : think.slice(-STREAM_TAIL_CHARS);
  const cursor = document.createElement('span');
  cursor.className = 'step-cursor';
  (inline ? descEl : streamEl).appendChild(cursor);
}

function showPlanning() {
  const live = liveStepLine();
  live.querySelector('.step-verb').textContent = STREAM_VERBS.planning;
  live.querySelector('.step-desc').textContent = STREAM_PLANNING_TEXT;
  live.querySelector('.step-stream').textContent = '';
}

window.agentStream = function (think, content) {
  const t = String(think || '').trim();
  const c = String(content || '').trim();
  if ((!t && !c) || !window.__agentRunning) {
    removeLiveLine();
    return;
  }
  if (c && !STRUCTURED_CONTENT.test(c)) {
    collapseFinishedStep(stepGroup, null);
    stepGroup = null;
    showStreamReply(c);
    return;
  }
  if (c) showPlanning();
  else showThinking(t);
  scrollChatToEnd();
};
