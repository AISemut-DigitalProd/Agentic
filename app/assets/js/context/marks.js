var AGENTIC_MARK_ATTR = 'data-agentic-mark';
var AGENTIC_DIALOG_SELECTOR = '[role=dialog],[role=alertdialog],dialog[open],[aria-modal=true]';
var AGENTIC_DIALOG_TITLE_LIMIT = 80;
var AGENTIC_TAG_ROLES = { a: 'link', button: 'button', input: 'input', textarea: 'textbox', select: 'select' };

function agenticMarkRole(item) {
  return item.role || AGENTIC_TAG_ROLES[item.tag] || item.tag;
}

function agenticClearMarks() {
  var marked = document.querySelectorAll('[' + AGENTIC_MARK_ATTR + ']');
  for (var i = 0; i < marked.length; i++) marked[i].removeAttribute(AGENTIC_MARK_ATTR);
}

function agenticMarkNode(item, number) {
  var node = document.querySelector('[' + AGENTIC_REF_ATTR + '="' + item.ref + '"]');
  if (!node) return false;
  node.setAttribute(AGENTIC_MARK_ATTR, String(number));
  return true;
}

function agenticMarks(items) {
  agenticClearMarks();
  var marks = [];
  for (var i = 0; i < items.length; i++) {
    var item = items[i];
    if (item.offscreen || !agenticMarkNode(item, marks.length + 1)) continue;
    marks.push({
      n: marks.length + 1,
      role: agenticMarkRole(item),
      label: item.label || item.name || '',
      x: item.x,
      y: item.y,
      w: item.w,
      h: item.h,
      disabled: !!item.disabled
    });
  }
  return marks;
}

function agenticNextSnapshot() {
  window.__agenticSnapshot = (window.__agenticSnapshot || 0) + 1;
  return window.__agenticSnapshot;
}

function agenticDialogTitle() {
  var dialog = document.querySelector(AGENTIC_DIALOG_SELECTOR);
  if (!dialog) return '';
  var title = dialog.getAttribute('aria-label') || (dialog.querySelector('h1,h2,h3,[role=heading]') || dialog).innerText || '';
  return title.replace(/\s+/g, ' ').trim().slice(0, AGENTIC_DIALOG_TITLE_LIMIT);
}
