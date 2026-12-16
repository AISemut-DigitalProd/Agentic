var AGENTIC_MAX_ELEMENTS = 120;
var AGENTIC_LABEL_LIMIT = 70;
var AGENTIC_MIN_ELEMENT_SIZE = 2;
var AGENTIC_REDACTED = '[REDACTED]';
var AGENTIC_SENSITIVE_FIELD = /password|passwd|passcode|otp|cvv|cvc|card|pin|secret|token/i;
var AGENTIC_FORM_TAGS = ['INPUT', 'TEXTAREA', 'SELECT'];

function agenticIsShown(el, r) {
  if (r.width < AGENTIC_MIN_ELEMENT_SIZE || r.height < AGENTIC_MIN_ELEMENT_SIZE) return false;
  var cs = getComputedStyle(el);
  return !(cs.visibility === 'hidden' || cs.display === 'none' || cs.opacity === '0' || cs.pointerEvents === 'none');
}

function agenticLabel(el) {
  var fieldMeta = (el.type || '') + ' ' + (el.name || '') + ' ' + (el.id || '') + ' ' + (el.getAttribute('autocomplete') || '');
  var isSensitive = (el.type === 'password') || AGENTIC_SENSITIVE_FIELD.test(fieldMeta);
  var valPart = isSensitive ? (el.value ? AGENTIC_REDACTED : '') : (el.value || '');
  return (el.getAttribute('aria-label') || el.innerText || valPart ||
          el.getAttribute('placeholder') || el.getAttribute('title') ||
          el.getAttribute('data-testid') || '')
          .replace(/\s+/g, ' ').trim().slice(0, AGENTIC_LABEL_LIMIT);
}

function agenticDescribe(el, ref) {
  var r = el.getBoundingClientRect();
  if (!agenticIsShown(el, r)) return null;
  var label = agenticLabel(el);
  var role = el.getAttribute('role') || '';
  var ce = el.isContentEditable ? true : false;
  if (!label && !ce && AGENTIC_FORM_TAGS.indexOf(el.tagName) < 0) return null;
  var item = {
    ref: ref,
    tag: el.tagName.toLowerCase(),
    label: label,
    x: Math.round(r.left + r.width / 2),
    y: Math.round(r.top + r.height / 2),
    w: Math.round(r.width),
    h: Math.round(r.height)
  };
  if (el.type) item.type = el.type;
  if (role) item.role = role;
  if (el.name) item.name = el.name;
  if (ce) item.editable = true;
  if (r.bottom < 0 || r.top > innerHeight) item.offscreen = true;
  return item;
}

function agenticElements(nodes, limit) {
  var out = [];
  for (var i = 0; i < nodes.length && out.length < limit; i++) {
    var item = agenticDescribe(nodes[i], 'e' + (out.length + 1));
    if (!item) continue;
    nodes[i].setAttribute(AGENTIC_REF_ATTR, item.ref);
    out.push(item);
  }
  return out;
}
