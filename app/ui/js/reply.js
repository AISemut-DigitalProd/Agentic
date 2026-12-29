const REPLY_COPY_LABELS = { idle: 'Salin', done: 'Disalin', failed: 'Gagal menyalin' };
const REPLY_COPY_RESET_MS = 1600;
const MIN_SHOWN_RUN_SECONDS = 1;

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
  const reply = proseBlock('reply', markdown);
  const sources = replySources(runStats.sources);
  if (sources) reply.appendChild(sources);
  reply.appendChild(replyFooter(markdown, runStats));
  return reply;
}
