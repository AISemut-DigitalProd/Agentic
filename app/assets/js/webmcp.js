(function () {
  if (window.__agenticWebMCP) return;
  var CONSENT_HANDLER = 'agenticWebmcp';
  var APP_PROTOCOL = 'tauri:';
  var UNKNOWN = 'unknown';
  var ASKING = 'asking';
  var ALLOWED = 'allowed';
  var DENIED = 'denied';
  var tools = {};
  var pending = {};
  var consentState = location.protocol === APP_PROTOCOL ? ALLOWED : UNKNOWN;
  function requestConsent() {
    if (consentState !== UNKNOWN) return;
    consentState = ASKING;
    var handlers = window.webkit && window.webkit.messageHandlers;
    if (handlers && handlers[CONSENT_HANDLER]) handlers[CONSENT_HANDLER].postMessage('');
  }
  function consent(allow) {
    consentState = allow ? ALLOWED : DENIED;
    Object.keys(pending).forEach(function (name) {
      if (allow) tools[name] = pending[name];
      delete pending[name];
    });
  }
  window.__agenticWebMCP = { tools: tools, consent: consent };
  var modelContext = {
    registerTool: function (tool) {
      var run = tool && (tool.execute || tool.handler);
      if (!tool || !tool.name || typeof run !== 'function' || consentState === DENIED) return false;
      var target = consentState === ALLOWED ? tools : pending;
      target[tool.name] = { description: tool.description || '', schema: tool.inputSchema || null, handler: run };
      requestConsent();
      return true;
    },
    unregisterTool: function (name) {
      delete tools[name];
      delete pending[name];
    },
    provideContext: function () {}
  };
  try {
    Object.defineProperty(navigator, 'modelContext', { value: modelContext, configurable: true });
  } catch (error) {
    navigator.modelContext = modelContext;
  }
})();
