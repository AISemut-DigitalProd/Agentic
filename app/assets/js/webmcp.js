(function () {
  if (window.__agenticWebMCP) return;
  var tools = {};
  window.__agenticWebMCP = { tools: tools };
  var modelContext = {
    registerTool: function (tool) {
      var run = tool && (tool.execute || tool.handler);
      if (!tool || !tool.name || typeof run !== 'function') return false;
      tools[tool.name] = { description: tool.description || '', schema: tool.inputSchema || null, handler: run };
      return true;
    },
    unregisterTool: function (name) {
      delete tools[name];
    },
    provideContext: function () {}
  };
  try {
    Object.defineProperty(navigator, 'modelContext', { value: modelContext, configurable: true });
  } catch (error) {
    navigator.modelContext = modelContext;
  }
})();
