const STREAM_TAIL_CHARS = 260;
const INLINE_PREVIEW_MAX_CHARS = 90;

function ensureLiveLine(body) {
  let live = body.querySelector('.sline.live');
  if (live) return live;
  live = document.createElement('div');
  live.className = 'sline k-think live';
  live.innerHTML =
    '<span class="sico">' + STEP_ICONS.think + '</span>' +
    '<div class="smain"><span class="sverb">Thinking</span><span class="sdesc"></span><div class="sstream"></div></div>';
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
  if (!t && !c) {
    removeLiveLine();
    return;
  }
  if (!stepGroup) stepGroup = beginStepGroup();
  const body = stepGroup.querySelector('.stepbody');
  const live = ensureLiveLine(body);
  const verbEl = live.querySelector('.sverb');
  const descEl = live.querySelector('.sdesc');
  const streamEl = live.querySelector('.sstream');
  if (c && !t) {
    verbEl.textContent = 'Streaming';
    descEl.textContent = 'generating response…';
    showStreamText(streamEl, c);
  } else {
    verbEl.textContent = c ? 'Streaming' : 'Thinking';
    const preview = (c || t).replace(/\s+/g, ' ').trim();
    descEl.textContent = c ? 'composing next step…' : '';
    showStreamText(streamEl, c || t);
    if (!c && preview.length <= INLINE_PREVIEW_MAX_CHARS) {
      descEl.textContent = preview;
      streamEl.innerHTML = '';
    }
  }
  const cur = document.createElement('span');
  cur.className = 'scur';
  (streamEl.childNodes.length ? streamEl : descEl).appendChild(cur);
  body.scrollTop = body.scrollHeight;
  scrollChatToEnd();
};
