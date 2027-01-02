const send = o => window.__TAURI__.core.invoke('agent_op', { payload: o });

const HTML_ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

function escHtml(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, c => HTML_ESCAPES[c]);
}

const AGENT_EVENT_HANDLERS = {
  agentLog: payload => {
    window.agentLog(payload);
    if (window.__wfLive) window.__wfLive.ingestText(payload);
  },
  agentUsage: payload => window.agentUsage(payload),
  agentStatus: payload => {
    window.agentStatus(payload);
    if (window.__wfLive) window.__wfLive.ingestText(payload);
  },
  agentStream: payload => {
    window.agentStream(payload?.think, payload?.content);
    if (window.__wfLive && payload?.content) window.__wfLive.ingestText(payload.content);
  },
  agentHydrate: payload => {
    window.agentHydrate(payload);
    if (window.__wfLive) window.__wfLive.onHydrate(payload);
  },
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
  settingsModelsLoaded: payload => window.settingsModelsLoaded && window.settingsModelsLoaded(payload),
  vpnRender: payload => window.vpnRender && window.vpnRender(payload),
  vpnTestResult: payload => window.vpnTestResult && window.vpnTestResult(payload),
  selfImproveRender: payload => window.selfImproveRender && window.selfImproveRender(payload),
  pilotRender: payload => window.pilotRender && window.pilotRender(payload),
  browserBackendRender: payload => window.browserBackendRender && window.browserBackendRender(payload),
  obsidianRender: payload => window.obsidianRender && window.obsidianRender(payload),
  obsidianNoteRender: payload => window.obsidianNoteRender && window.obsidianNoteRender(payload),
  marketplaceRender: payload => window.marketplaceRender && window.marketplaceRender(payload),
  marketplaceSkillPreview: payload => window.marketplaceSkillPreview && window.marketplaceSkillPreview(payload),
  motionRender: payload => window.motionRender && window.motionRender(payload),
  motionFolderPicked: payload => window.motionFolderPicked && window.motionFolderPicked(payload),
  ideRender: payload => window.ideRender && window.ideRender(payload),
  ideFileLoaded: payload => window.ideFileLoaded && window.ideFileLoaded(payload),
  ideFileChanged: payload => window.ideFileChanged && window.ideFileChanged(payload),
  ideFileSaved: payload => window.ideFileSaved && window.ideFileSaved(payload),
  ideCompletion: payload => window.ideCompletion && window.ideCompletion(payload),
  ideProposal: payload => window.ideProposal && window.ideProposal(payload),
  ideDiagnosticsResult: payload => window.ideDiagnosticsResult && window.ideDiagnosticsResult(payload),
  ideTerminalResult: payload => window.ideTerminalResult && window.ideTerminalResult(payload),
  ideTermChunk: payload => window.ideTermChunk && window.ideTermChunk(payload),
  ideTermState: payload => window.ideTermState && window.ideTermState(payload),
  ideLiveFile: payload => window.ideLiveFile && window.ideLiveFile(payload),
  ideFolderPicked: payload => window.ideFolderPicked && window.ideFolderPicked(payload),
  ideProjectsRender: payload => window.ideProjectsRender && window.ideProjectsRender(payload),
  ideProjectOpened: payload => window.ideProjectOpened && window.ideProjectOpened(payload),
  ideSearchResult: payload => window.ideSearchResult && window.ideSearchResult(payload),
  ideGitStatusResult: payload => window.ideGitStatusResult && window.ideGitStatusResult(payload),
  ideGitDiffResult: payload => window.ideGitDiffResult && window.ideGitDiffResult(payload),
  ideGitCommitResult: payload => window.ideGitCommitResult && window.ideGitCommitResult(payload),
  ideGitActionResult: payload => window.ideGitActionResult && window.ideGitActionResult(payload),
  ideGitMessageGenerated: payload => window.ideGitMessageGenerated && window.ideGitMessageGenerated(payload),
  ideRolledBack: payload => window.ideRolledBack && window.ideRolledBack(payload),
  ideSymbolsResult: payload => window.ideSymbolsResult && window.ideSymbolsResult(payload),
  orchestrateRender: payload => window.orchestrateRender && window.orchestrateRender(payload),
  sweRender: payload => window.sweRender && window.sweRender(payload),
  sweThreadDetail: payload => window.sweThreadDetail && window.sweThreadDetail(payload),
  sweFileDiffRender: payload => window.sweFileDiffRender && window.sweFileDiffRender(payload),
  hermesRoutineSaved: payload => window.hermesRoutineSaved && window.hermesRoutineSaved(payload),
  hermesHubRender: payload => window.hermesHubRender && window.hermesHubRender(payload),
  hermesMemoryRender: payload => window.hermesMemoryRender && window.hermesMemoryRender(payload),
  hermesMemoryNotice: payload => window.hermesMemoryNotice && window.hermesMemoryNotice(payload),
  cliAgentsRender: payload => window.cliAgentsRender(payload),
  cliAgentsStatus: payload => window.cliAgentsStatus(payload),
  themeChanged: payload => window.themeChanged(payload),
  localeChanged: payload => window.localeChanged && window.localeChanged(payload)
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
