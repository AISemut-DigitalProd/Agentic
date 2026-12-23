const MIN_SHOWN_ELAPSED_SEC = 1;

function stepEl(tag, className, text) {
  const node = document.createElement(tag);
  node.className = className;
  if (text) node.textContent = text;
  return node;
}

function stepStatusIcon(kind) {
  if (kind === 'err') return CHAT_ICONS.cross;
  if (kind === 'warn') return CHAT_ICONS.warn;
  return CHAT_ICONS.check;
}

function stepDetailNodes(parsed, elapsedSec) {
  const nodes = [];
  if (parsed.verb) nodes.push(stepEl('span', 'step-verb', parsed.verb));
  if (parsed.badge) nodes.push(stepEl('span', 'step-tag', parsed.badge));
  if (parsed.desc) nodes.push(stepEl('span', 'step-desc', parsed.desc));
  if (parsed.pill) {
    const pill = stepEl('span', 'step-pill', parsed.pill);
    pill.title = parsed.raw || parsed.pill;
    nodes.push(pill);
  }
  if (parsed.diffAdd) nodes.push(stepEl('span', 'step-diff-add', parsed.diffAdd));
  if (parsed.diffDel) nodes.push(stepEl('span', 'step-diff-del', parsed.diffDel));
  if (typeof elapsedSec === 'number' && elapsedSec >= MIN_SHOWN_ELAPSED_SEC) {
    nodes.push(stepEl('span', 'step-dur', elapsedSec + ' dtk'));
  }
  return nodes;
}

function stepExpandNodes(row, rawText) {
  const button = stepEl('button', 'step-expand');
  button.type = 'button';
  button.title = 'Tampilkan detail lengkap';
  button.innerHTML = CHAT_ICONS.chevron;
  button.onclick = () => row.classList.toggle('expanded');
  return [button, stepEl('pre', 'step-raw', rawText)];
}

function buildStepRow(rawLine, elapsedSec) {
  const parsed = parseAgentStepLine(rawLine);
  const row = stepEl('div', 'step-row k-' + parsed.kind);
  const icon = stepEl('span', 'step-ico');
  icon.innerHTML = stepStatusIcon(parsed.kind);
  const main = stepEl('div', 'step-main');
  const nodes = stepDetailNodes(parsed, elapsedSec);
  if (parsed.raw) nodes.push(...stepExpandNodes(row, parsed.raw));
  main.append(...nodes);
  row.append(icon, main);
  return row;
}
