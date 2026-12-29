const BOT_TURN_CLASS = 'turn turn-bot';
const STREAM_REPLY_CLASS = 'reply streaming';

let botTurn = null;

function botTurnActive() {
  return Boolean(botTurn && botTurn.isConnected);
}

function ensureBotTurnBody() {
  if (botTurnActive()) return botTurn.querySelector('.turn-body');
  hideWelcome();
  botTurn = document.createElement('div');
  botTurn.className = BOT_TURN_CLASS;
  const body = document.createElement('div');
  body.className = 'turn-body';
  botTurn.appendChild(body);
  document.getElementById('chat').appendChild(botTurn);
  return body;
}

function appendToBotTurn(node) {
  ensureBotTurnBody().appendChild(node);
  scrollChatToEnd();
  return node;
}

function endBotTurn() {
  botTurn = null;
}

function proseBlock(className, markdown) {
  const block = document.createElement('div');
  block.className = className;
  block.innerHTML = renderAgentMarkdown(markdown);
  return block;
}

function appendNarration(text) {
  appendToBotTurn(proseBlock('narration', text));
}

function appendNotice(text) {
  if (!botTurnActive()) {
    bubble('bot', text);
    return;
  }
  appendToBotTurn(proseBlock('narration notice', text));
}

function streamReplyBlock() {
  if (!botTurnActive()) return null;
  return botTurn.querySelector('.reply.streaming');
}

function showStreamReply(markdown) {
  let block = streamReplyBlock();
  if (!block) {
    block = document.createElement('div');
    block.className = STREAM_REPLY_CLASS;
    appendToBotTurn(block);
  }
  block.innerHTML = renderAgentMarkdown(markdown);
  const caret = document.createElement('span');
  caret.className = 'stream-caret';
  const lastBlock = block.querySelector('.prose > :last-child') || block;
  lastBlock.appendChild(caret);
  scrollChatToEnd();
}

function removeStreamReply() {
  const block = streamReplyBlock();
  if (block) block.remove();
}

function appendQuestion(text) {
  if (!botTurnActive()) {
    bubble('question', text);
    return;
  }
  const block = proseBlock('ask', text);
  const label = document.createElement('span');
  label.className = 'turn-label';
  label.textContent = QUESTION_LABEL;
  block.prepend(label);
  appendToBotTurn(block);
}
