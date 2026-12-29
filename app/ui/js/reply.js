const REPLY_COPY_LABELS = { idle: 'Salin', done: 'Disalin', failed: 'Gagal menyalin' };
const REPLY_COPY_RESET_MS = 1600;
const MIN_SHOWN_RUN_SECONDS = 1;
const SOURCE_LABEL = /^\s*(?:#{1,6}\s*)?(?:\*\*)?(?:sumber|sources?|referensi|references)(?:\*\*)?\s*:?\s*(?:\*\*)?/i;
const MARKDOWN_LINK = /\[[^\]]*\]\([^)]*\)/g;
const BARE_URL = /https?:\/\/\S+/g;
const LINK_JOINERS = /\b(?:dan|serta|and)\b|&/gi;
const LINK_SEPARATORS = /[\s,.;·|\-–—]/g;
const LIST_ITEM = /^\s*(?:[-*+]|\d+\.)\s+/;

function onlyLinks(text) {
  const hasLink = MARKDOWN_LINK.test(text) || BARE_URL.test(text);
  MARKDOWN_LINK.lastIndex = 0;
  BARE_URL.lastIndex = 0;
  return hasLink && !text.replace(MARKDOWN_LINK, '').replace(BARE_URL, '').replace(LINK_JOINERS, '').replace(LINK_SEPARATORS, '');
}

function sourceListEnd(lines, start) {
  let end = start + 1;
  while (end < lines.length && (!lines[end].trim() || (LIST_ITEM.test(lines[end]) && onlyLinks(lines[end].replace(LIST_ITEM, ''))))) end++;
  while (end > start + 1 && !lines[end - 1].trim()) end--;
  return end;
}

function sourceBlockEnd(lines, index) {
  const match = lines[index].match(SOURCE_LABEL);
  if (!match || !match[0].trim()) return index;
  const rest = lines[index].slice(match[0].length);
  if (rest.trim()) return onlyLinks(rest) ? index + 1 : index;
  const end = sourceListEnd(lines, index);
  return end > index + 1 ? end : index;
}

function withoutSourceLists(markdown) {
  const lines = markdown.split('\n');
  const kept = [];
  for (let index = 0; index < lines.length; ) {
    const end = sourceBlockEnd(lines, index);
    if (end === index) kept.push(lines[index++]);
    else index = end;
  }
  return kept.join('\n').replace(/\n{3,}/g, '\n\n').trim();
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
  const favicon = document.createElement('span');
  favicon.className = 'source-mark';
  favicon.textContent = sourceHost(url).charAt(0).toUpperCase();
  chip.append(favicon, document.createTextNode(sourceHost(url)));
  return chip;
}

function replySources(urls) {
  if (!urls.length) return null;
  const row = document.createElement('div');
  row.className = 'reply-sources';
  urls.forEach(url => row.appendChild(sourcePill(url)));
  return row;
}

function replyMeta(stats) {
  if (!stats.steps) return '';
  const parts = [stats.steps + ' langkah'];
  if (stats.actions) parts.push(stats.actions + ' aksi');
  if (stats.outputs) parts.push(stats.outputs + ' output');
  const seconds = elapsedSecondsSince(stats.startedAt);
  if (seconds >= MIN_SHOWN_RUN_SECONDS) parts.push(formatDuration(seconds));
  return parts.join(' · ');
}

function setReplyCopyState(button, state) {
  button.dataset.state = state;
  button.querySelector('span').textContent = REPLY_COPY_LABELS[state];
  button.firstChild.outerHTML = state === 'done' ? CHAT_ICONS.check : CHAT_ICONS.copy;
}

function replyCopyButton(markdown) {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'reply-action';
  button.innerHTML = CHAT_ICONS.copy + '<span>' + REPLY_COPY_LABELS.idle + '</span>';
  button.onclick = () => {
    const flash = state => {
      setReplyCopyState(button, state);
      setTimeout(() => setReplyCopyState(button, 'idle'), REPLY_COPY_RESET_MS);
    };
    navigator.clipboard.writeText(markdown).then(() => flash('done'), () => flash('failed'));
  };
  return button;
}

function replyFooter(markdown, stats) {
  const foot = document.createElement('div');
  foot.className = 'reply-foot';
  foot.appendChild(replyCopyButton(markdown));
  const meta = replyMeta(stats);
  if (meta) {
    const metaEl = document.createElement('span');
    metaEl.className = 'reply-meta';
    metaEl.textContent = meta;
    foot.appendChild(metaEl);
  }
  return foot;
}

function buildReply(markdown) {
  if (!runStats) resetRunStats();
  noteRunSources(markdown);
  const sources = replySources(runStats.sources);
  const reply = proseBlock('reply', sources ? withoutSourceLists(markdown) : markdown);
  if (sources) reply.appendChild(sources);
  reply.appendChild(replyFooter(markdown, runStats));
  return reply;
}
