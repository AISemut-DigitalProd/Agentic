function runFillForm(a) {
  var fields = Array.isArray(a.fields) ? a.fields : [];
  if (!fields.length) return 'error: fields array is required';
  var filled = 0;
  var missed = [];
  for (var i = 0; i < fields.length; i++) {
    var f = fields[i] || {};
    var el = pick({ ref: f.ref, selector: f.selector, text_target: f.label });
    if (!el) { missed.push(f.ref || f.selector || ('#' + i)); continue; }
    pointerOn(el, false);
    setValue(el, f.value == null ? '' : String(f.value), true);
    filled++;
  }
  if (a.submit) {
    var form = document.activeElement && document.activeElement.form;
    if (form) form.requestSubmit ? form.requestSubmit() : form.submit();
  }
  return missed.length ? ('filled ' + filled + ', missed: ' + missed.join(', ')) : ('filled ' + filled + ' fields');
}

function runDraw(a) {
  var target = a.selector ? document.querySelector(a.selector) : (document.querySelector('canvas') || primarySurface());
  if (!target) return 'error: no canvas element found';
  var rect = target.getBoundingClientRect();
  var strokes = Array.isArray(a.strokes) ? a.strokes : (Array.isArray(a.points) ? [a.points] : []);
  if (!strokes.length) return 'error: strokes or points required';
  var count = 0;
  for (var s = 0; s < strokes.length; s++) {
    var pts = strokes[s];
    if (!Array.isArray(pts) || pts.length < 2) continue;
    for (var i = 0; i < pts.length; i++) {
      var x = rect.left + Number(pts[i].x || 0);
      var y = rect.top + Number(pts[i].y || 0);
      pointer(x, y, false);
      var type = i === 0 ? 'pointerdown' : (i === pts.length - 1 ? 'pointerup' : 'pointermove');
      var mtype = i === 0 ? 'mousedown' : (i === pts.length - 1 ? 'mouseup' : 'mousemove');
      var opts = { bubbles: true, cancelable: true, clientX: x, clientY: y, buttons: i === pts.length - 1 ? 0 : 1, pointerId: 1, pointerType: 'mouse' };
      target.dispatchEvent(new PointerEvent(type, opts));
      target.dispatchEvent(new MouseEvent(mtype, opts));
    }
    count++;
  }
  return 'drew ' + count + ' stroke(s)';
}

function runParity(a) {
  if (a.action === 'fill_form') return runFillForm(a);
  if (a.action === 'draw') return runDraw(a);
  return undefined;
}
