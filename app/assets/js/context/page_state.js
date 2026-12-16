var AGENTIC_MAX_CANVASES = 6;
var AGENTIC_MIN_CANVAS = 60;
var AGENTIC_TEXT_LIMIT = 2400;
var AGENTIC_ACTIVE_LABEL_LIMIT = 50;
var AGENTIC_TOKEN_PATTERN = /\b(sk-[A-Za-z0-9_-]{16,}|ghp_[A-Za-z0-9]{20,}|AIza[A-Za-z0-9_-]{20,})\b/g;
var AGENTIC_REDACTED_TOKEN = '[REDACTED_TOKEN]';

function agenticCanvases(limit) {
  var canvases = [];
  var cvs = document.querySelectorAll('canvas');
  for (var c = 0; c < cvs.length && canvases.length < limit; c++) {
    var cr = cvs[c].getBoundingClientRect();
    if (cr.width < AGENTIC_MIN_CANVAS || cr.height < AGENTIC_MIN_CANVAS) continue;
    canvases.push({
      x: Math.round(cr.left + cr.width / 2),
      y: Math.round(cr.top + cr.height / 2),
      left: Math.round(cr.left),
      top: Math.round(cr.top),
      w: Math.round(cr.width),
      h: Math.round(cr.height)
    });
  }
  return canvases;
}

function agenticActive() {
  var ae = document.activeElement;
  if (!ae || ae === document.body) return null;
  return {
    tag: ae.tagName.toLowerCase(),
    role: ae.getAttribute('role') || '',
    editable: !!ae.isContentEditable || ae.tagName === 'INPUT' || ae.tagName === 'TEXTAREA',
    label: (ae.getAttribute('aria-label') || ae.getAttribute('placeholder') || '').slice(0, AGENTIC_ACTIVE_LABEL_LIMIT)
  };
}

function agenticPageText() {
  return (document.body ? document.body.innerText : '').replace(/\s+/g, ' ')
    .replace(AGENTIC_TOKEN_PATTERN, AGENTIC_REDACTED_TOKEN);
}
