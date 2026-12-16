function targetName(a) {
  return a.ref || a.selector || a.text;
}

function hover(el, a) {
  el.scrollIntoView({ block: 'center' });
  var hr = el.getBoundingClientRect();
  var hx = hr.left + hr.width / 2, hy = hr.top + hr.height / 2;
  pointer(hx, hy, false);
  el.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, clientX: hx, clientY: hy }));
  el.dispatchEvent(new MouseEvent('mouseover', { bubbles: true, clientX: hx, clientY: hy }));
  el.dispatchEvent(new MouseEvent('mouseenter', { bubbles: false, clientX: hx, clientY: hy }));
  return 'hovered ' + targetName(a);
}

function click(el, a) {
  var dbl = a.action === 'dblclick';
  el.scrollIntoView({ block: 'center' });
  var r = el.getBoundingClientRect();
  var cx2 = r.left + r.width / 2, cy2 = r.top + r.height / 2;
  var top = document.elementFromPoint(cx2, cy2);
  if (top && top !== el && !el.contains(top) && !top.contains(el)) {
    pointer(cx2, cy2, true);
    mouseSeq(top, cx2, cy2, dbl);
    return 'clicked overlay <' + top.tagName.toLowerCase() + '> above ' + targetName(a);
  }
  if (el.focus) try { el.focus(); } catch (_) {}
  pointer(cx2, cy2, true);
  mouseSeq(el, cx2, cy2, dbl);
  return (dbl ? 'dblclicked ' : 'clicked ') + targetName(a);
}

function runElement(a) {
  var el = pick(a);
  if (!el) return 'element not found';
  if (a.action === 'hover') return hover(el, a);
  if (a.action === 'click' || a.action === 'dblclick') return click(el, a);
  pointerOn(el, false);
  if (a.action === 'type') { return setValue(el, a.text == null ? '' : a.text, a.clear !== false); }
  if (a.action === 'select') { return setValue(el, a.text == null ? '' : a.text, true); }
  if (a.action === 'check') { el.checked = true; el.dispatchEvent(new Event('change', { bubbles: true })); return 'checked'; }
  if (a.action === 'press') { return runShortcut(el, a.key || 'Enter'); }
  return 'unknown action: ' + a.action;
}
