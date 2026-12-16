var AGENTIC_REF_ATTR = 'data-agentic-ref';
var AGENTIC_MAX_CANDIDATES = 160;
var AGENTIC_MAX_SHADOW_DEPTH = 4;
var AGENTIC_SELECTOR = 'a[href],button,input:not([type=hidden]),select,textarea,[role=button],[role=link],[role=tab],[role=menuitem],[role=option],[role=textbox],[role=combobox],[role=gridcell],[role=listitem],[role=switch],[onclick],[contenteditable="true"],[contenteditable=""],[data-testid]';

function agenticClearRefs(root) {
  try {
    root.querySelectorAll('[' + AGENTIC_REF_ATTR + ']').forEach(function (n) { n.removeAttribute(AGENTIC_REF_ATTR); });
  } catch (_) {}
  try {
    root.querySelectorAll('*').forEach(function (el) {
      if (el.shadowRoot) agenticClearRefs(el.shadowRoot);
    });
  } catch (_) {}
}

function agenticCollect(selector, limit, maxDepth) {
  var nodes = [];
  function walk(root, depth) {
    if (!root || depth > maxDepth || nodes.length >= limit) return;
    try {
      var list = root.querySelectorAll(selector);
      for (var i = 0; i < list.length && nodes.length < limit; i++) nodes.push(list[i]);
      var all = root.querySelectorAll('*');
      for (var j = 0; j < all.length && nodes.length < limit; j++) {
        if (all[j].shadowRoot) walk(all[j].shadowRoot, depth + 1);
      }
    } catch (_) {}
  }
  walk(document, 0);
  return nodes;
}
