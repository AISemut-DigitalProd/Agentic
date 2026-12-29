const URL_PATTERN = /https?:\/\/[^\s<>"'`\]]+/g;
const TRAILING_PUNCTUATION = /[.,;:!?]+$/;
const ACTION_LINE = /^\s*(→ (?!back\b)|🔌 mcp |🌐 web_search|📄 web_extract)/;
const WWW_PREFIX = /^www\./;
const SECONDS_PER_MINUTE = 60;
const MS_PER_SECOND = 1000;

let runStats = null;

function resetRunStats() {
  runStats = { steps: 0, actions: 0, outputs: 0, sources: [], startedAt: Date.now() };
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

function sourceHost(url) {
  try {
    return new URL(url).hostname.replace(WWW_PREFIX, '');
  } catch (err) {
    return '';
  }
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

function elapsedSecondsSince(startedAt) {
  return Math.floor((Date.now() - startedAt) / MS_PER_SECOND);
}

function formatDuration(seconds) {
  if (seconds < SECONDS_PER_MINUTE) return seconds + ' dtk';
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  const rest = seconds % SECONDS_PER_MINUTE;
  return rest ? minutes + ' mnt ' + rest + ' dtk' : minutes + ' mnt';
}

resetRunStats();
