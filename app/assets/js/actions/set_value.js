function isEditableText(el) {
  return el.isContentEditable || el.getAttribute('contenteditable') === 'true' || el.getAttribute('role') === 'textbox';
}

function setEditable(el, val, clearFirst) {
  try {
    if (clearFirst) {
      document.execCommand('selectAll', false, null);
      document.execCommand('delete', false, null);
    }
    var ok = false;
    try { ok = document.execCommand('insertText', false, val); } catch (_) {}
    if (!ok) {
      if (clearFirst) el.textContent = val;
      else el.textContent = (el.textContent || '') + val;
      el.dispatchEvent(new InputEvent('input', { bubbles: true, data: val, inputType: 'insertText' }));
    }
    el.dispatchEvent(new Event('change', { bubbles: true }));
    return 'typed into contenteditable';
  } catch (e) {
    el.textContent = val;
    el.dispatchEvent(new Event('input', { bubbles: true }));
    return 'typed fallback: ' + e.message;
  }
}

function setValue(el, value, clearFirst) {
  var val = value == null ? '' : String(value);
  el.focus();
  if (isEditableText(el)) return setEditable(el, val, clearFirst);
  var proto = (el.tagName === 'TEXTAREA') ? HTMLTextAreaElement.prototype
            : (el.tagName === 'SELECT') ? HTMLSelectElement.prototype
            : HTMLInputElement.prototype;
  var desc = Object.getOwnPropertyDescriptor(proto, 'value');
  var finalVal = clearFirst === false ? ((el.value || '') + val) : val;
  if (desc && desc.set) { desc.set.call(el, finalVal); } else { el.value = finalVal; }
  el.dispatchEvent(new Event('input', { bubbles: true }));
  el.dispatchEvent(new Event('change', { bubbles: true }));
  return 'typed';
}
