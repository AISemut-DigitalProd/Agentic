function cliAgentForModel(label) {
  return (window.__cliAgents || []).find(agent => agent.modelLabel === label);
}

window.cliBadgeRefresh = function () {
  const badge = document.getElementById('cliBadge');
  if (!badge) return;
  const agent = cliAgentForModel(chosenModel);
  badge.hidden = !agent;
  if (!agent) return;
  badge.textContent = agent.label;
  badge.style.background = agent.color;
};
