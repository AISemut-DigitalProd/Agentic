const COPY_LABELS = { idle: 'Salin', done: 'Disalin', failed: 'Gagal' };
const COPY_RESET_MS = 1600;

function setCopyLabel(button, state) {
  button.querySelector('.code-copy-label').textContent = COPY_LABELS[state];
  button.dataset.state = state;
}

function flashCopyLabel(button, state) {
  setCopyLabel(button, state);
  setTimeout(() => setCopyLabel(button, 'idle'), COPY_RESET_MS);
}

function copyCodeBlock(event) {
  const button = event.target.closest('.code-copy');
  if (!button) return;
  const code = button.closest('.code-block').querySelector('code').textContent;
  navigator.clipboard.writeText(code).then(
    () => flashCopyLabel(button, 'done'),
    () => flashCopyLabel(button, 'failed')
  );
}

document.addEventListener('click', copyCodeBlock);
