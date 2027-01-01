const send = o => window.__TAURI__.core.invoke('agent_op', { payload: o });

const HTML_ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

function escHtml(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, c => HTML_ESCAPES[c]);
}

const AGENT_EVENT_HANDLERS = {
  agentLog: payload => window.agentLog(payload),
  agentUsage: payload => window.agentUsage(payload),
  agentStatus: payload => window.agentStatus(payload),
  agentStream: payload => window.agentStream(payload?.think, payload?.content),
  agentHydrate: payload => window.agentHydrate(payload),
  agentOutput: payload => window.agentOutput(payload),
  agentOutputRemove: payload => window.agentOutputRemove(payload),
  agentModels: payload => window.agentModels(payload),
  agentSetupBlocked: payload => window.agentSetupBlocked(payload),
  memRender: payload => window.memRender(payload),
  agentTabsRender: payload => window.agentTabsRender(payload),
  agentHistoryRender: payload => window.agentHistoryRender(payload),
  agentRunsRender: payload => window.agentRunsRender(payload),
  memSearchRender: payload => window.memSearchRender(payload),
  memOpenRender: payload => window.memOpenRender(payload),
  memPurgeRender: payload => window.memPurgeRender(payload),
  histRender: payload => window.histRender(payload),
  histFillPrompt: payload => window.histFillPrompt(payload),
  usageRender: payload => window.usageRender(payload),
  apprRender: payload => window.apprRender(payload),
  settingsRender: payload => window.settingsRender(payload),
  settingsStatus: payload => window.settingsStatus(payload),
  cliAgentsRender: payload => window.cliAgentsRender(payload),
  cliAgentsStatus: payload => window.cliAgentsStatus(payload),
  themeChanged: payload => window.themeChanged(payload)
};

function listenToAgentEvents() {
  const { listen } = window.__TAURI__.event;
  return Promise.all(Object.entries(AGENT_EVENT_HANDLERS).map(
    ([name, handle]) => listen(name, event => handle(event.payload))
  ));
}

document.addEventListener('DOMContentLoaded', () => {
  listenToAgentEvents().then(() => {
    send({ op: 'agentReady' });
    send({ op: 'agentModels' });
  });
});
