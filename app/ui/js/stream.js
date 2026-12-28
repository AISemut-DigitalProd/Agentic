const STREAM_TAIL_CHARS = 260;
const INLINE_PREVIEW_MAX_CHARS = 90;
const STREAM_VERBS = { thinking: 'Berpikir', streaming: 'Menulis' };
const STREAM_TEXTS = { generating: 'menyusun respons…', composing: 'menyusun langkah berikutnya…' };

function ensureLiveLine(body) {
  let live = body.querySelector('.step-row.live');
  if (live) return live;
  live = document.createElement('div');
  live.className = 'step-row k-think live';
  live.innerHTML =
    '<span class="step-ico">' + CHAT_ICONS.spinner + '</span>' +
    '<div class="step-main"><span class="step-verb">' + STREAM_VERBS.thinking + '</span><span class="step-desc"></span><div class="step-stream"></div></div>';
  body.appendChild(live);
  return live;
}

function showStreamText(streamEl, text) {
  streamEl.innerHTML = '';
  streamEl.appendChild(document.createTextNode(text.slice(-STREAM_TAIL_CHARS)));
}

window.agentStream = function (think, content) {
  const t = String(think || '').trim();
  const c = String(content || '').trim();
  if ((!t && !c) || !window.__agentRunning) {
    removeLiveLine();
    return;
  }
  if (!stepGroup) stepGroup = beginStepGroup();
  const body = stepGroup.querySelector('.think-body');
  const live = ensureLiveLine(body);
  const verbEl = live.querySelector('.step-verb');
  const descEl = live.querySelector('.step-desc');
  const streamEl = live.querySelector('.step-stream');
  if (c && !t) {
    verbEl.textContent = STREAM_VERBS.streaming;
    descEl.textContent = STREAM_TEXTS.generating;
    showStreamText(streamEl, c);
  } else {
    verbEl.textContent = c ? STREAM_VERBS.streaming : STREAM_VERBS.thinking;
    const preview = (c || t).replace(/\s+/g, ' ').trim();
    descEl.textContent = c ? STREAM_TEXTS.composing : '';
    showStreamText(streamEl, c || t);
    if (!c && preview.length <= INLINE_PREVIEW_MAX_CHARS) {
      descEl.textContent = preview;
      streamEl.innerHTML = '';
    }
  }
  const cur = document.createElement('span');
  cur.className = 'step-cursor';
  (streamEl.childNodes.length ? streamEl : descEl).appendChild(cur);
  body.scrollTop = body.scrollHeight;
  scrollChatToEnd();
};
