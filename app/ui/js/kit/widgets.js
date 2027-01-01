const KIT_TOAST_MS = 3200;
const KIT_TOAST_HOST_ID = 'pgToasts';
const KIT_CONFIRM_LABEL = 'Continue';
const KIT_CANCEL_LABEL = 'Cancel';
const KIT_DIALOG_TITLE_ID = 'pgDialogTitle';

function pgToggle(label, description, onChange) {
  const row = pgEl('label', 'pg-toggle');
  const text = pgEl('span', 'pg-toggle-text');
  text.append(pgEl('span', 'pg-label', label));
  if (description) text.append(pgEl('span', 'pg-hint', description));
  const input = pgEl('input', 'pg-switch');
  input.type = 'checkbox';
  if (onChange) input.onchange = () => onChange(input.checked);
  row.append(text, input);
  return { row, input };
}

function pgBadge(text, tone) {
  return pgEl('span', 'pg-badge' + (tone ? ' ' + tone : ''), text);
}

function pgTabs(items, onSelect) {
  const bar = pgEl('div', 'pg-tabs');
  const buttons = items.map(item => {
    const button = pgEl('button', 'pg-tab', item.label);
    button.type = 'button';
    button.onclick = () => select(item.id);
    return button;
  });
  function select(id) {
    buttons.forEach((button, index) => button.classList.toggle('on', items[index].id === id));
    onSelect(id);
  }
  bar.append(...buttons);
  return { bar, select };
}

function pgStat(label, value, tone) {
  const stat = pgEl('div', 'pg-stat' + (tone ? ' ' + tone : ''));
  stat.append(pgEl('span', 'pg-meta', label), pgEl('b', 'pg-stat-value', value));
  return stat;
}

function pgRow(title, meta, actions, icon) {
  const row = pgEl('div', 'pg-item');
  if (icon) {
    const art = pgEl('span', 'pg-item-ico');
    art.innerHTML = uiIcon(icon, 16);
    row.append(art);
  }
  const text = pgEl('div', 'pg-item-text');
  text.append(pgEl('div', 'pg-title', title));
  if (meta) text.append(pgEl('div', 'pg-meta', meta));
  row.append(text);
  if (actions && actions.length) {
    const side = pgEl('div', 'pg-item-actions');
    side.append(...actions);
    row.append(side);
  }
  return row;
}

function pgSection(title, count) {
  const head = pgEl('div', 'pg-section');
  head.append(pgEl('span', '', title));
  if (count != null) head.append(pgBadge(String(count)));
  return head;
}

function pgToastHost() {
  let host = document.getElementById(KIT_TOAST_HOST_ID);
  if (host) return host;
  host = pgEl('div', 'pg-toasts');
  host.id = KIT_TOAST_HOST_ID;
  host.setAttribute('role', 'status');
  host.setAttribute('aria-live', 'polite');
  document.body.append(host);
  return host;
}

function pgToast(text, tone) {
  const toast = pgEl('div', 'pg-toast' + (tone ? ' ' + tone : ''), text);
  pgToastHost().replaceChildren(toast);
  setTimeout(() => toast.remove(), KIT_TOAST_MS);
}

function pgConfirm(title, body, confirmLabel, onConfirm, variant) {
  const opener = document.activeElement;
  const scrim = pgEl('div', 'pg-scrim');
  const dialog = pgEl('div', 'pg-dialog');
  const heading = pgEl('h3', 'pg-card-title', title);
  heading.id = KIT_DIALOG_TITLE_ID;
  dialog.setAttribute('role', 'alertdialog');
  dialog.setAttribute('aria-modal', 'true');
  dialog.setAttribute('aria-labelledby', KIT_DIALOG_TITLE_ID);
  dialog.append(heading, pgEl('p', 'pg-card-desc', body));
  const actions = pgEl('div', 'pg-actions pg-dialog-actions');
  const close = () => {
    scrim.remove();
    if (opener && opener.focus) opener.focus();
  };
  const cancel = pgButton(typeof t === 'function' ? t('kit.cancel') : KIT_CANCEL_LABEL, 'ghost', close);
  const confirm = pgButton(confirmLabel || (typeof t === 'function' ? t('kit.continue') : KIT_CONFIRM_LABEL), variant || 'danger', () => { close(); onConfirm(); });
  actions.append(cancel, confirm);
  dialog.append(actions);
  scrim.append(dialog);
  scrim.onclick = event => { if (event.target === scrim) close(); };
  scrim.onkeydown = event => pgDialogKey(event, cancel, confirm, close);
  document.body.append(scrim);
  cancel.focus();
}

function pgDialogKey(event, first, last, close) {
  if (event.key === 'Escape') {
    event.preventDefault();
    close();
    return;
  }
  if (event.key !== 'Tab') return;
  const edge = event.shiftKey ? first : last;
  if (document.activeElement !== edge) return;
  event.preventDefault();
  (event.shiftKey ? last : first).focus();
}
