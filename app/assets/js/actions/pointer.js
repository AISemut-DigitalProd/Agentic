var POINTER_HOST_ID = '__agentic_pointer_host';
var POINTER_LABEL = 'AISemut';
var POINTER_COLOR = '#22d3ee';
var POINTER_HIDE_MS = 2500;
var POINTER_RING_REMOVE_MS = 320;
var POINTER_PRESS_MS = 260;
var POINTER_RING_MS = 360;
var SVG_NS = 'http://www.w3.org/2000/svg';
var __ptr = null, __ptrTimer = 0;
var pointerMode = '__POINTER_MODE__';
var reducedMotion = !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);

function clearPointerHost() {
  try {
    var hosts = document.querySelectorAll('#' + POINTER_HOST_ID);
    for (var h = 0; h < hosts.length; h++) { try { hosts[h].remove(); } catch (_) {} }
  } catch (_) {}
  __ptr = null;
}

function buildPointer() {
  clearPointerHost();
  var host = document.createElement('div');
  host.id = POINTER_HOST_ID;
  host.style.cssText = 'position:fixed;left:0;top:0;width:0;height:0;z-index:2147483647;pointer-events:none;';
  document.documentElement.appendChild(host);
  var shadow = host.attachShadow({ mode: 'closed' });
  var el = document.createElement('div');
  el.style.cssText = 'position:fixed;left:0;top:0;width:24px;height:24px;transform:translate(-3px,-3px);transition:' + (reducedMotion ? 'none' : 'left .16s ease,top .16s ease,opacity .35s ease') + ';pointer-events:none;filter:drop-shadow(0 2px 4px rgba(0,0,0,.35));';
  var svg = document.createElementNS(SVG_NS, 'svg');
  svg.setAttribute('width', '24'); svg.setAttribute('height', '24'); svg.setAttribute('viewBox', '0 0 24 24');
  var path = document.createElementNS(SVG_NS, 'path');
  path.setAttribute('d', 'M3 2 L21 12 L12 13 L8 21 Z');
  path.setAttribute('fill', POINTER_COLOR); path.setAttribute('stroke', '#ffffff'); path.setAttribute('stroke-width', '1.5');
  svg.appendChild(path);
  var tag = document.createElement('div');
  tag.textContent = POINTER_LABEL;
  tag.style.cssText = 'position:absolute;left:16px;top:14px;font:600 9px -apple-system,BlinkMacSystemFont,sans-serif;letter-spacing:.2px;background:' + POINTER_COLOR + ';color:#001014;padding:1px 4px;border-radius:4px;opacity:.95;';
  el.appendChild(svg); el.appendChild(tag);
  shadow.appendChild(el);
  return el;
}

function pointerRing(x, y) {
  var ring = document.createElement('div');
  ring.style.cssText = 'position:fixed;width:30px;height:30px;margin:-15px 0 0 -15px;border:2px solid ' + POINTER_COLOR + ';border-radius:999px;opacity:.8;pointer-events:none;';
  ring.style.left = Math.round(x) + 'px'; ring.style.top = Math.round(y) + 'px';
  __ptr.parentNode.appendChild(ring);
  if (reducedMotion) {
    setTimeout(function(){ try { ring.remove(); } catch(_){} }, POINTER_RING_REMOVE_MS);
  } else {
    ring.animate([{ transform: 'scale(.2)', opacity: .9 }, { transform: 'scale(1.5)', opacity: 0 }], { duration: POINTER_RING_MS, easing: 'ease-out' })
      .addEventListener('finish', function(){ try { ring.remove(); } catch(_){} });
  }
}

function pointerPress(x, y) {
  try {
    if (!reducedMotion) {
      __ptr.animate([
        { transform: 'translate(-3px,-3px) scale(1)' },
        { transform: 'translate(-3px,-3px) scale(.82)' },
        { transform: 'translate(-3px,-3px) scale(1)' }
      ], { duration: POINTER_PRESS_MS, easing: 'ease-out' });
    }
    pointerRing(x, y);
  } catch(_) {}
}

function pointer(x, y, clicking) {
  try {
    if (pointerMode === 'off') { clearPointerHost(); return; }
    if (!__ptr) __ptr = buildPointer();
    __ptr.style.left = Math.round(x) + 'px';
    __ptr.style.top = Math.round(y) + 'px';
    __ptr.style.opacity = '1';
    clearTimeout(__ptrTimer);
    if (pointerMode !== 'always') {
      __ptrTimer = setTimeout(function(){ try { if (__ptr) __ptr.style.opacity = '0'; } catch(_){} }, POINTER_HIDE_MS);
    }
    if (clicking) pointerPress(x, y);
  } catch (_) {}
}

function pointerOn(el, clicking) {
  try { var r = el.getBoundingClientRect(); pointer(r.left + r.width / 2, r.top + r.height / 2, !!clicking); } catch(_) {}
}
