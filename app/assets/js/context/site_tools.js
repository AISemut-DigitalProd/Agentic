var AGENTIC_MAX_SITE_TOOLS = 20;
var AGENTIC_SITE_TOOL_DESCRIPTION = 120;

function agenticSiteTools() {
  var registry = window.__agenticWebMCP;
  if (!registry) return [];
  return Object.keys(registry.tools).slice(0, AGENTIC_MAX_SITE_TOOLS).map(function (name) {
    return { name: name, description: String(registry.tools[name].description || '').slice(0, AGENTIC_SITE_TOOL_DESCRIPTION) };
  });
}
