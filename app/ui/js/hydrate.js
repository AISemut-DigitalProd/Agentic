function renderHydratedOutputs(outputs) {
  if (!outputs.length) {
    document.querySelectorAll('#chat .ag-out-card').forEach(card => card.remove());
    return;
  }
  outputs.forEach(item => window.agentOutput(item));
}

function resetChatState(chat) {
  chat.innerHTML = '';
  stepGroup = null;
  window.__agentRenderedCount = 0;
}

function renderEmptyThread(chat, state, outputs) {
  if (!chat.querySelector('#agentWelcome')) resetWelcomeView();
  stepGroup = null;
  window.__agentRenderedCount = 0;
  renderHydratedOutputs(outputs);
  const welcome = document.getElementById('agentWelcome');
  if (welcome) welcome.hidden = outputs.length > 0;
  if (!outputs.length && Array.isArray(state.recentPrompts)) window.agentHistoryRender(state.recentPrompts);
  if (Array.isArray(state.threads)) window.agentThreadsRender(state.threads, state.activeThreadId);
}

function replayLogs(chat, logs, outputs) {
  if ((window.__agentRenderedCount || 0) >= logs.length && chat.querySelector('.think,.turn')) {
    renderHydratedOutputs(outputs);
    return;
  }
  resetChatState(chat);
  logs.forEach(line => window.agentLog(String(line || '')));
  renderHydratedOutputs(outputs);
  chat.scrollTop = chat.scrollHeight;
}

function collapseIdleSteps(chat, state) {
  if (state.running || state.paused || state.pending) return;
  chat.querySelectorAll('.think').forEach(wrap => {
    if (stepUserToggled(wrap)) return;
    collapseFinishedStep(wrap, wrap.classList.contains('done') ? null : 'Finished');
  });
}

function hydrateTranscript(state) {
  const chat = document.getElementById('chat');
  if (!chat) return;
  const outputs = Array.isArray(state.outputs) ? state.outputs : [];
  const activeThread = state.activeThreadId || null;
  const mustReset = !!state.forceReset || activeThread !== (window.__activeThreadId || null);
  window.__activeThreadId = activeThread;
  if (mustReset) resetChatState(chat);
  if (state.logs.length === 0) renderEmptyThread(chat, state, outputs);
  else replayLogs(chat, state.logs, outputs);
  collapseIdleSteps(chat, state);
  markRunningStepsPaused(Boolean(state.paused) && !state.running);
  markRunningStepsWaiting(Boolean(state.pending));
}

window.agentHydrate = function (state) {
  if (!state || typeof state !== 'object') return;
  if (state.theme && typeof shellApplyTheme === 'function') shellApplyTheme(state.theme);
  if (state.locale && typeof i18nApplyLocale === 'function') i18nApplyLocale(state.locale);
  if (state.layout && typeof window.syncPanelLayout === 'function') window.syncPanelLayout(state.layout);
  if (state.sessionTokens && typeof setSessionTokens === 'function') setSessionTokens(state.sessionTokens);
  if (state.status) window.agentStatus(state.status);
  renderAgentQuestion(state.question);
  if (state.pending) window.agentApproval(state.pending, state.pendingArguments, state.canRememberApproval, state.pendingSummary);
  else window.agentApprovalHide();
  renderRunControls(state);
  if (typeof state.estop === 'boolean') estopRender(state.estop);
  renderHandoffBanner(state.handoffNotice);
  renderMilestones(state.milestones, state.cycle);
  if (Array.isArray(state.threads)) window.agentThreadsRender(state.threads, state.activeThreadId);
  if (Array.isArray(state.logs)) hydrateTranscript(state);
  else if (Array.isArray(state.outputs)) renderHydratedOutputs(state.outputs);
};
