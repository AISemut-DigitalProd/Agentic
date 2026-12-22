const RESULT_TITLE = 'Ringkasan Hasil';
const RESULT_MODES = { full: 'Luas', brief: 'Ringkas' };
const BRIEF_BULLET_LINES = 3;
const MAX_SOURCES = 20;
const CIRCLED_DIGIT_BASE = 0x2460;
const URL_PATTERN = /https?:\/\/[^\s<>"'`)\]]+/g;
const TRAILING_PUNCTUATION = /[.,;:!?]+$/;
const ACTION_LINE = /^\s*(→ (?!back\b)|🔌 mcp )/;
const BULLET_LINE = /^\s*([-*•]|\d+[.)])\s+/;
const HEADING_LINE = /^\s*#{1,6}\s/;
const WWW_PREFIX = /^www\./;

let runStats = null;

function resetRunStats() {
  runStats = { steps: 0, actions: 0, outputs: 0, sources: [] };
}

function noteRunStep() {
  if (runStats) runStats.steps += 1;
}

function noteRunOutput() {
  if (runStats) runStats.outputs += 1;
}

function extractUrls(text) {
  return (String(text || '').match(URL_PATTERN) || []).map(url => url.replace(TRAILING_PUNCTUATION, ''));
}

function noteRunSources(text) {
  if (!runStats) return;
  extractUrls(text).forEach(url => {
    if (!runStats.sources.includes(url) && sourceHost(url)) runStats.sources.push(url);
  });
}

function noteRunStepLine(line) {
  if (!runStats) return;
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

function circledNumber(index) {
  return index < MAX_SOURCES ? String.fromCharCode(CIRCLED_DIGIT_BASE + index) : String(index + 1);
}

function briefMarkdown(markdown) {
  const blocks = String(markdown || '').split(/\n\s*\n/).map(b => b.trim()).filter(Boolean);
  const block = blocks.find(b => !HEADING_LINE.test(b.split('\n')[0])) || blocks[0] || '';
  const lines = block.split('\n');
  return BULLET_LINE.test(lines[0]) ? lines.slice(0, BRIEF_BULLET_LINES).join('\n') : block;
}

function resultCounts(stats) {
  return stats.steps + ' langkah · ' + stats.actions + ' aksi · ' + stats.outputs + ' output';
}

function sourceChip(url, index) {
  const chip = document.createElement('a');
  chip.className = 'ag-res-chip';
  chip.href = url;
  chip.target = '_blank';
  chip.rel = 'noopener noreferrer';
  chip.title = url;
  chip.textContent = circledNumber(index) + ' ' + sourceHost(url);
  return chip;
}

function resultSources(urls) {
  if (!urls.length) return null;
  const row = document.createElement('div');
  row.className = 'ag-res-sources';
  urls.forEach((url, index) => row.appendChild(sourceChip(url, index)));
  return row;
}

function resultToggle(onChange) {
  const group = document.createElement('div');
  group.className = 'ag-res-toggle';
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
  head.className = 'ag-res-head';
  const text = document.createElement('div');
  const title = document.createElement('b');
  title.className = 'ag-res-title';
  title.textContent = RESULT_TITLE;
  const counts = document.createElement('div');
  counts.className = 'ag-res-counts';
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
  card.className = 'ag-result';
  const body = document.createElement('div');
  body.className = 'ag-res-body md-rendered';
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
