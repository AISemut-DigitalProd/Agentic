const send = o => window.__TAURI__.core.invoke('agent_op', { payload: o });

const HTML_ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

function escHtml(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, c => HTML_ESCAPES[c]);
}

const AGENT_EVENT_HANDLERS = {
  agentLog: payload => window.agentLog(payload),
  agentStatus: payload => window.agentStatus(payload),
  agentStream: payload => window.agentStream(payload?.think, payload?.content),
  agentHydrate: payload => window.agentHydrate(payload),
  agentOutput: payload => window.agentOutput(payload),
  agentOutputRemove: payload => window.agentOutputRemove(payload)
};

function listenToAgentEvents() {
  const { listen } = window.__TAURI__.event;
  return Promise.all(Object.entries(AGENT_EVENT_HANDLERS).map(
    ([name, handle]) => listen(name, event => handle(event.payload))
  ));
}

document.addEventListener('DOMContentLoaded', () => {
  listenToAgentEvents().then(() => send({ op: 'agentReady' }));
});
