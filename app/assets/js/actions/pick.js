var ACTION_REF_ATTR = 'data-agentic-ref';
var ACTION_TEXT_TARGETS = 'a,button,[role=button],[role=menuitem],[role=tab],[role=option],input[type=submit]';

function byRef(ref) {
  return document.querySelector('[' + ACTION_REF_ATTR + '="' + ref + '"]');
}

function pick(a) {
  if (a.ref) {
    var refHit = byRef(a.ref);
    if (refHit) return refHit;
  }
  if (a.selector) {
    try { var bySel = document.querySelector(a.selector); if (bySel) return bySel; } catch (_) {}
  }
  if (a.text) {
    var want = String(a.text).toLowerCase();
    var nodes = document.querySelectorAll(ACTION_TEXT_TARGETS);
    for (var i = 0; i < nodes.length; i++) {
      var t = (nodes[i].innerText || nodes[i].value || nodes[i].getAttribute('aria-label') || '').trim().toLowerCase();
      if (t && t.indexOf(want) >= 0) return nodes[i];
    }
  }
  return null;
}
