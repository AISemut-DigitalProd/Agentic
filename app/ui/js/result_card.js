const RESULT_TITLE = 'Ringkasan Hasil';
const RESULT_MODES = { full: 'Luas', brief: 'Ringkas' };
const BRIEF_BULLET_LINES = 3;
const URL_PATTERN = /https?:\/\/[^\s<>"'`\]]+/g;
const TRAILING_PUNCTUATION = /[.,;:!?]+$/;
const ACTION_LINE = /^\s*(→ (?!back\b)|🔌 mcp |🌐 web_search|📄 web_extract)/;
const BULLET_LINE = /^\s*([-*•]|\d+[.)])\s+/;
const HEADING_LINE = /^\s*#{1,6}\s/;
const WWW_PREFIX = /^www\./;

let runStats = null;

function resetRunStats() {
  runStats = { steps: 0, actions: 0, outputs: 0, sources: [] };
}

function noteRunOutput() {
  if (runStats) runStats.outputs += 1;
}

function countChar(text, char) {
  return text.split(char).length - 1;
}

function trimUrl(url) {
  let trimmed = url.replace(TRAILING_PUNCTUATION, '');
  while (trimmed.endsWith(')') && countChar(trimmed, ')') > countChar(trimmed, '(')) {
    trimmed = trimmed.slice(0, -1).replace(TRAILING_PUNCTUATION, '');
  }
  return trimmed;
}

function extractUrls(text) {
  return (String(text || '').match(URL_PATTERN) || []).map(trimUrl);
}

function noteRunSources(text) {
  if (!runStats) return;
  extractUrls(text).forEach(url => {
    const host = sourceHost(url);
    if (host && !runStats.sources.some(known => sourceHost(known) === host)) runStats.sources.push(url);
  });
}

function noteRunStepLine(line) {
  if (!runStats) return;
  runStats.steps += 1;
  if (ACTION_LINE.test(line)) runStats.actions += 1;
  noteRunSources(line);
}

function sourceHost(url) {
  try {
    return new URL(url).hostname.replace(WWW_PREFIX, '');
  } catch (err) {
    return '';
  }
}

function briefMarkdown(markdown) {
  const blocks = String(markdown || '').split(/\n\s*\n/).map(b => b.trim()).filter(Boolean);
  const block = blocks.find(b => !HEADING_LINE.test(b.split('\n')[0])) || blocks[0] || '';
  const lines = block.split('\n');
  return BULLET_LINE.test(lines[0]) ? lines.slice(0, BRIEF_BULLET_LINES).join('\n') : block;
}

function resultCounts(stats) {
  return [stats.steps + ' langkah', stats.actions + ' aksi', stats.outputs + ' output'].join(' · ');
}

function sourcePill(url) {
  const chip = document.createElement('a');
  chip.className = 'source-pill';
  chip.href = url;
  chip.target = '_blank';
  chip.rel = 'noopener noreferrer';
  chip.title = url;
  chip.onclick = event => {
    event.preventDefault();
    send({ op: 'agentOpenOutput', url });
  };
  chip.innerHTML = CHAT_ICONS.link;
  chip.appendChild(document.createTextNode(sourceHost(url)));
  return chip;
}

function resultSources(urls) {
  if (!urls.length) return null;
  const row = document.createElement('div');
  row.className = 'answer-sources';
  urls.forEach(url => row.appendChild(sourcePill(url)));
  return row;
}

function resultToggle(onChange) {
  const group = document.createElement('div');
  group.className = 'answer-toggle';
  const buttons = Object.keys(RESULT_MODES).map(mode => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.textContent = RESULT_MODES[mode];
    btn.onclick = () => {
      buttons.forEach(b => b.classList.toggle('active', b === btn));
      onChange(mode);
    };
    group.appendChild(btn);
    return btn;
  });
  buttons[0].classList.add('active');
  return group;
}

function resultHeader(stats, onChange) {
  const head = document.createElement('div');
  head.className = 'answer-head';
  const text = document.createElement('div');
  const title = document.createElement('b');
  title.className = 'answer-title';
  title.textContent = RESULT_TITLE;
  const counts = document.createElement('div');
  counts.className = 'answer-meta';
  counts.textContent = resultCounts(stats);
  text.appendChild(title);
  text.appendChild(counts);
  head.appendChild(text);
  head.appendChild(resultToggle(onChange));
  return head;
}

function buildResultCard(markdown) {
  hideWelcome();
  if (!runStats) resetRunStats();
  noteRunSources(markdown);
  const stats = runStats;
  const card = document.createElement('div');
  card.className = 'answer';
  const body = document.createElement('div');
  body.className = 'answer-body';
  const showMode = mode => {
    body.innerHTML = renderAgentMarkdown(mode === 'brief' ? briefMarkdown(markdown) : markdown);
  };
  showMode('full');
  card.appendChild(resultHeader(stats, showMode));
  card.appendChild(body);
  const sources = resultSources(stats.sources);
  if (sources) card.appendChild(sources);
  document.getElementById('chat').appendChild(card);
  scrollChatToEnd();
  return card;
}

resetRunStats();
