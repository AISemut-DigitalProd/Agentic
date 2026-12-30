function welcomeHtml() {
  return '<div id="agentWelcome" hidden></div>';
}

const QUESTION_LABEL = 'Agen butuh jawabanmu';

let attached = null;
let outgoingImage = null;
let stepGroup = null;
let pendingQuestionId = null;

window.plPane = function (name) {
  const target = 'pane-' + name;
  document.querySelectorAll('.pane').forEach(function (p) {
    p.hidden = p.id !== target;
  });
};

function hideWelcome() {
  const welcome = document.getElementById('agentWelcome');
  if (welcome) welcome.hidden = true;
}

function scrollChatToEnd() {
  const chat = document.getElementById('chat');
  if (chat) chat.scrollTop = chat.scrollHeight;
}

function userTurn(text, img) {
  const turn = document.createElement('div');
  turn.className = 'turn turn-user';
  const bubbleEl = document.createElement('div');
  bubbleEl.className = 'turn-bubble';
  if (img) {
    const image = document.createElement('img');
    image.src = img;
    bubbleEl.appendChild(image);
  }
  if (text) bubbleEl.appendChild(document.createTextNode(text));
  turn.appendChild(bubbleEl);
  return turn;
}

function assistantTurn(kind, text) {
  const turn = document.createElement('div');
  turn.className = 'turn turn-bot' + (kind === 'question' ? ' turn-question' : '');
  const body = document.createElement('div');
  body.className = 'turn-body';
  if (kind === 'question') {
    const label = document.createElement('span');
    label.className = 'turn-label';
    label.textContent = QUESTION_LABEL;
    body.appendChild(label);
  }
  body.insertAdjacentHTML('beforeend', renderAgentMarkdown(text));
  turn.appendChild(body);
  return turn;
}

function noteTurn(text) {
  const turn = document.createElement('div');
  turn.className = 'turn turn-note';
  turn.textContent = text;
  return turn;
}

function buildTurn(kind, text, img) {
  if (kind === 'user') return userTurn(text, img);
  if (kind === 'sys') return noteTurn(text);
  return assistantTurn(kind, text);
}

function bubble(kind, text, img) {
  hideWelcome();
  const chat = document.getElementById('chat');
  const turn = buildTurn(kind, text, img);
  chat.appendChild(turn);
  chat.scrollTop = chat.scrollHeight;
  return turn;
}

function resetWelcomeView() {
  const chat = document.getElementById('chat');
  if (!chat) return;
  chat.innerHTML = welcomeHtml();
  setupCardSync(window.__models);
}

function removeLiveStepRow() {
  const live = stepGroup && stepGroup.querySelector('.step-row.live');
  if (live) settleLiveRow(live);
}

function removeLiveLine() {
  removeStreamReply();
  removeLiveStepRow();
}

window.agentPin = function (line) { bubble('sys', line); };
resetWelcomeView();
