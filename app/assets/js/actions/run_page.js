var SCROLL_DEFAULT_PX = 800;
var SCROLL_POINTER_RATIO = 0.35;
var WAIT_FOR_DEFAULT_MS = 1000;
var WAIT_SELECTOR_DEFAULT_MS = 8000;
var WAIT_SELECTOR_POLL_MS = 250;
var DRAG_STEPS = 8;
var DRAG_DEFAULT_DX = 200;

function waitSelector(a) {
  var sel = a.selector || null, txt = a.text || null;
  var until = Date.now() + (a.ms || WAIT_SELECTOR_DEFAULT_MS);
  return new Promise(function(res){
    function chk(){
      var ok = sel ? !!document.querySelector(sel)
                   : (document.body && document.body.innerText.indexOf(txt || '') >= 0);
      if (ok) res('found');
      else if (Date.now() > until) res('timeout');
      else setTimeout(chk, WAIT_SELECTOR_POLL_MS);
    }
    chk();
  });
}

function clickXy(a) {
  var cx = Number(a.x) || 0, cy = Number(a.y) || 0;
  var t = document.elementFromPoint(cx, cy) || document.body;
  if (t && t.focus) try { t.focus(); } catch (_) {}
  pointer(cx, cy, true);
  mouseSeq(t, cx, cy, !!a.double);
  return (a.double ? 'dblclicked' : 'clicked') + ' (' + cx + ',' + cy + ') on <' + (t ? t.tagName.toLowerCase() : 'none') + '>';
}

function centerOf(el) {
  var r = el.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
}

function dragPointer(kind, x, y, buttons) {
  return new PointerEvent(kind, { bubbles: true, clientX: x, clientY: y, button: 0, buttons: buttons, pointerId: 1, pointerType: 'mouse', isPrimary: true });
}

function drag(a) {
  var src = pick(a);
  var x1 = a.from_x != null ? Number(a.from_x) : 0;
  var y1 = a.from_y != null ? Number(a.from_y) : 0;
  if (src) {
    src.scrollIntoView({ block: 'center' });
    var sc = centerOf(src); x1 = sc.x; y1 = sc.y;
  }
  var dst = a.to_ref ? byRef(a.to_ref) : null;
  var x2 = a.to_x != null ? Number(a.to_x) : x1 + DRAG_DEFAULT_DX;
  var y2 = a.to_y != null ? Number(a.to_y) : y1;
  if (dst) { var dc = centerOf(dst); x2 = dc.x; y2 = dc.y; }
  var elStart = src || document.elementFromPoint(x1, y1) || document.body;
  pointer(x1, y1, false);
  elStart.dispatchEvent(dragPointer('pointerdown', x1, y1, 1));
  elStart.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, clientX: x1, clientY: y1, button: 0, buttons: 1 }));
  for (var s = 1; s <= DRAG_STEPS; s++) {
    var mx = x1 + (x2 - x1) * (s / DRAG_STEPS);
    var my = y1 + (y2 - y1) * (s / DRAG_STEPS);
    var mt = document.elementFromPoint(mx, my) || document.body;
    mt.dispatchEvent(dragPointer('pointermove', mx, my, 1));
    mt.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: mx, clientY: my, buttons: 1 }));
    pointer(mx, my, false);
  }
  var elEnd = document.elementFromPoint(x2, y2) || document.body;
  pointer(x2, y2, true);
  elEnd.dispatchEvent(dragPointer('pointerup', x2, y2, 0));
  elEnd.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, clientX: x2, clientY: y2, button: 0, buttons: 0 }));
  return 'dragged (' + Math.round(x1) + ',' + Math.round(y1) + ') -> (' + Math.round(x2) + ',' + Math.round(y2) + ')';
}

function runPage(a) {
  if (a.action === 'navigate') { location.href = a.url; return 'navigating to ' + a.url; }
  if (a.action === 'back') { history.back(); return 'back'; }
  if (a.action === 'scroll') {
    pointer(innerWidth / 2, innerHeight * SCROLL_POINTER_RATIO, false);
    window.scrollBy(0, Number(a.dy) || SCROLL_DEFAULT_PX);
    return 'scrolled ' + (Number(a.dy) || SCROLL_DEFAULT_PX);
  }
  if (a.action === 'wait_for') { return 'waited ' + (a.ms || WAIT_FOR_DEFAULT_MS) + ' ms'; }
  if (a.action === 'wait_selector') return waitSelector(a);
  if (a.action === 'click_xy') return clickXy(a);
  if (a.action === 'drag') return drag(a);
  return undefined;
}
