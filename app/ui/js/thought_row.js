const THOUGHT_VERB = 'Pemikiran';
const MIN_THOUGHT_CHARS = 12;
const THOUGHT_SUMMARY_MAX_CHARS = 90;
const THOUGHT_ELLIPSIS = '…';

function thoughtSummary(text) {
  const flat = text.replace(/\s+/g, ' ').trim();
  if (flat.length <= THOUGHT_SUMMARY_MAX_CHARS) return flat;
  return flat.slice(0, THOUGHT_SUMMARY_MAX_CHARS) + THOUGHT_ELLIPSIS;
}

function buildThoughtRow(text, seconds) {
  const row = stepEl('div', 'step-row k-think thought');
  const icon = stepEl('span', 'step-ico');
  icon.innerHTML = CHAT_ICONS.sparkle;
  const main = stepEl('div', 'step-main');
  main.append(stepEl('span', 'step-verb', THOUGHT_VERB), stepEl('span', 'step-desc', thoughtSummary(text)));
  if (seconds >= MIN_SHOWN_ELAPSED_SEC) main.append(stepEl('span', 'step-dur', seconds + ' dtk'));
  main.append(...stepExpandNodes(row, text.trim()));
  row.append(icon, main);
  return row;
}

function rememberLiveThought(live, think) {
  if (!live.dataset.thoughtStart) live.dataset.thoughtStart = String(Date.now());
  live.dataset.thought = think;
}

function settleLiveRow(live) {
  const thought = live.dataset.thought || '';
  if (thought.trim().length < MIN_THOUGHT_CHARS) {
    live.remove();
    return;
  }
  const seconds = elapsedSecondsSince(Number(live.dataset.thoughtStart));
  live.replaceWith(buildThoughtRow(thought, seconds));
}
