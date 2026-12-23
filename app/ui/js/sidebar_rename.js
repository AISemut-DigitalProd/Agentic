const RENAME_MAX_LENGTH = 80;
const RENAME_INPUT_CLASS = 'cx-thread-rename';

function commitThreadRename(thread, input) {
  const title = input.value.trim();
  if (title && title !== thread.title) {
    send({ op: 'histRename', id: String(thread.id), title: title });
  }
  renderSidebarThreads(sidebarThreads, sidebarActiveId);
}

function beginThreadRename(button, thread) {
  const input = document.createElement('input');
  input.type = 'text';
  input.className = RENAME_INPUT_CLASS;
  input.maxLength = RENAME_MAX_LENGTH;
  input.value = String(thread.title || '');
  input.onclick = event => event.stopPropagation();
  input.onkeydown = function (event) {
    if (event.key === 'Enter') input.blur();
    if (event.key === 'Escape') {
      input.onblur = null;
      renderSidebarThreads(sidebarThreads, sidebarActiveId);
    }
  };
  input.onblur = () => commitThreadRename(thread, input);
  button.replaceWith(input);
  input.focus();
  input.select();
}
