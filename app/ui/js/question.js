function renderAgentQuestion(question) {
  const id = question?.id ?? null;
  if (id === pendingQuestionId) return;
  pendingQuestionId = id;
  const panel = document.getElementById('agentQuestion');
  const choices = document.getElementById('agentChoices');
  choices.replaceChildren();
  panel.hidden = id === null;
  if (id === null) return;
  const options = Array.isArray(question.choices) ? question.choices : [];
  document.getElementById('agentReplyHint').textContent = options.length
    ? 'Pick an answer or type your own.' : 'Type your reply to the agent.';
  for (const choice of options) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'choice-btn';
    button.textContent = choice;
    button.onclick = () => submitPrompt(choice);
    choices.appendChild(button);
  }
}
