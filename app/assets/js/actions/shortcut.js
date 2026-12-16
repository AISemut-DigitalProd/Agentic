var KEY_CODES = { Enter: 13, Escape: 27, Backspace: 8, Delete: 46, Tab: 9 };

function parseShortcut(keysStr) {
  var parts = String(keysStr || '').split('+').map(function(s){ return s.trim(); }).filter(Boolean);
  var combo = { meta: false, ctrl: false, alt: false, shift: false, key: '' };
  parts.forEach(function(p) {
    var l = p.toLowerCase();
    if (l === 'meta' || l === 'cmd' || l === 'command') combo.meta = true;
    else if (l === 'ctrl' || l === 'control') combo.ctrl = true;
    else if (l === 'alt' || l === 'option') combo.alt = true;
    else if (l === 'shift') combo.shift = true;
    else combo.key = p;
  });
  return combo;
}

function shortcutEffect(target, combo) {
  var key = combo.key;
  if ((combo.meta || combo.ctrl) && key.toLowerCase() === 'a') {
    try {
      if (target.select) target.select();
      else document.execCommand('selectAll', false, null);
    } catch (_) {}
  } else if (key === 'Backspace' || key === 'Delete') {
    try { document.execCommand('delete', false, null); } catch (_) {}
  } else if (key === 'Enter' && target.form && target.form.requestSubmit) {
    try { target.form.requestSubmit(); } catch (_) {}
  }
}

function runShortcut(el, keysStr) {
  var target = el || document.activeElement || document.body;
  if (target && target.focus) target.focus();
  var combo = parseShortcut(keysStr);
  var key = combo.key;
  if (!key) return 'empty shortcut';
  var keyCode = key.length === 1 ? key.toUpperCase().charCodeAt(0) : (KEY_CODES[key] || 0);
  var opts = { key: key, code: key.length === 1 ? 'Key' + key.toUpperCase() : key, keyCode: keyCode, which: keyCode, metaKey: combo.meta, ctrlKey: combo.ctrl, altKey: combo.alt, shiftKey: combo.shift, bubbles: true, cancelable: true };
  ['keydown', 'keypress', 'keyup'].forEach(function(kind) {
    target.dispatchEvent(new KeyboardEvent(kind, opts));
  });
  shortcutEffect(target, combo);
  return 'shortcut ' + keysStr;
}
