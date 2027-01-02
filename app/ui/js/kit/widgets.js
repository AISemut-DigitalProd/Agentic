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

const KIT_PAGE_SIZES = [10, 12, 20, 50];

function pgPageSlice(items, page, size) {
  const list = Array.isArray(items) ? items : [];
  const total = list.length;
  const pageSize = Math.max(1, Number(size) || 12);
  const pages = Math.max(1, Math.ceil(total / pageSize));
  const current = Math.min(Math.max(1, Number(page) || 1), pages);
  const start = (current - 1) * pageSize;
  return {
    items: list.slice(start, start + pageSize),
    page: current,
    pageSize,
    pages,
    total,
    from: total ? start + 1 : 0,
    to: Math.min(total, start + pageSize)
  };
}

function pgPageNumbers(current, totalPages) {
  if (totalPages <= 7) return Array.from({ length: totalPages }, (_, i) => i + 1);
  const nums = [1];
  const left = Math.max(2, current - 1);
  const right = Math.min(totalPages - 1, current + 1);
  if (left > 2) nums.push('...');
  for (let i = left; i <= right; i++) nums.push(i);
  if (right < totalPages - 1) nums.push('...');
  nums.push(totalPages);
  return nums;
}

function pgPagerBar(slice, onPage, onSize, sizeOptions) {
  const bar = pgEl('div', 'pg-pager');
  const info = pgEl('span', 'pg-pager-info', slice.from + '–' + slice.to + ' of ' + slice.total);
  const right = pgEl('div', 'pg-pager-ctrl');
  const sizes = sizeOptions || KIT_PAGE_SIZES;
  if (onSize && slice.total > Math.min(...sizes)) {
    const opts = [...new Set([...sizes, slice.pageSize])].sort((a, b) => a - b);
    const sel = pgEl('select', 'pg-input pg-pager-size');
    sel.setAttribute('aria-label', 'Items per page');
    opts.forEach(n => sel.append(Object.assign(pgEl('option', '', n + ' / page'), { value: String(n), selected: n === slice.pageSize })));
    sel.onchange = () => onSize(Number(sel.value));
    right.append(sel);
  }
  if (slice.pages > 1) {
    const nav = pgEl('div', 'pg-pager-nav');
    const prev = pgButton('Prev', 'ghost small', () => onPage(slice.page - 1));
    prev.disabled = slice.page <= 1;
    nav.append(prev);
    pgPageNumbers(slice.page, slice.pages).forEach(n => {
      if (n === '...') {
        nav.append(pgEl('span', 'pg-pager-gap', '…'));
        return;
      }
      const btn = pgEl('button', 'pg-page-btn' + (n === slice.page ? ' on' : ''), String(n));
      btn.type = 'button';
      btn.onclick = () => { if (n !== slice.page) onPage(n); };
      nav.append(btn);
    });
    const next = pgButton('Next', 'ghost small', () => onPage(slice.page + 1));
    next.disabled = slice.page >= slice.pages;
    nav.append(next);
    right.append(nav);
  }
  bar.append(info, right);
  return bar;
}
