var EVAL_RESULT_CHARS = 2000;

function evalPointer(a) {
  if (a.x != null && a.y != null) {
    pointer(Number(a.x), Number(a.y), false);
    return;
  }
  var pe = null;
  if (a.selector) { try { pe = document.querySelector(a.selector); } catch (_) {} }
  if (!isSurface(pe)) {
    var ae2 = document.activeElement;
    if (ae2 && ae2 !== document.body && ae2 !== document.documentElement) pe = ae2;
    if (!isSurface(pe)) { var surf = primarySurface(); if (surf) pe = surf; }
  }
  if (pe) pointerOn(pe, false);
}

function evalJs(a) {
  if (a.show_pointer !== false) evalPointer(a);
  var fn = new Function(String(a.code || ''));
  var out = fn();
  if (out === undefined) return 'ok';
  var str = typeof out === 'string' ? out : JSON.stringify(out);
  return String(str).slice(0, EVAL_RESULT_CHARS);
}

function runInput(a) {
  if (a.action === 'shortcut') {
    var scEl = (a.ref || a.selector) ? pick(a) : document.activeElement;
    if (scEl) pointerOn(scEl, false);
    return runShortcut(scEl, a.keys || a.key || '');
  }
  if (a.action === 'eval_js') return evalJs(a);
  if (a.action === 'type' && !a.ref && !a.selector && !a.text_target) {
    var ae = document.activeElement;
    if (!ae || ae === document.body) return 'no active element to type into';
    pointerOn(ae, false);
    return setValue(ae, a.text == null ? '' : a.text, !!a.clear);
  }
  if (a.action === 'press' && !a.ref && !a.selector) {
    try { pointerOn(document.activeElement, false); } catch (_) {}
    return runShortcut(document.activeElement, a.key || 'Enter');
  }
  return undefined;
}
