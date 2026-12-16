function mouseSeq(el, x, y, dbl) {
  var base = { bubbles: true, cancelable: true, view: window, clientX: x, clientY: y, button: 0, buttons: 1 };
  function fire(kind, detail, buttons) {
    var opts = Object.assign({}, base, { detail: detail || 1, buttons: buttons });
    if (kind.indexOf('pointer') === 0 && typeof PointerEvent === 'function') {
      el.dispatchEvent(new PointerEvent(kind, Object.assign({}, opts, { pointerId: 1, pointerType: 'mouse', isPrimary: true })));
    } else {
      el.dispatchEvent(new MouseEvent(kind, opts));
    }
  }
  fire('pointerover', 0, 0);
  fire('mouseover', 0, 0);
  fire('pointermove', 0, 0);
  fire('mousemove', 0, 0);
  fire('pointerdown', 1, 1);
  fire('mousedown', 1, 1);
  fire('pointerup', 1, 0);
  fire('mouseup', 1, 0);
  fire('click', 1, 0);
  if (dbl) {
    fire('pointerdown', 2, 1);
    fire('mousedown', 2, 1);
    fire('pointerup', 2, 0);
    fire('mouseup', 2, 0);
    fire('click', 2, 0);
    fire('dblclick', 2, 0);
  }
}
