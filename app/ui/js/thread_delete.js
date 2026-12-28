const THREAD_DELETE_TITLE = 'Hapus percakapan ini?';
const THREAD_DELETE_BODY = ' akan dihapus permanen dan tidak bisa dikembalikan.';
const THREAD_DELETE_CONFIRM = 'Hapus';
const THREAD_DELETE_LABEL = 'Hapus percakapan';

function confirmThreadDelete(thread) {
  const title = String(thread.title || SIDEBAR_UNTITLED);
  pgConfirm(THREAD_DELETE_TITLE, '“' + title + '”' + THREAD_DELETE_BODY, THREAD_DELETE_CONFIRM, () => send({
    op: 'histDelete',
    id: String(thread.id),
    range: HISTORY_PAGE.range,
    q: HISTORY_PAGE.query
  }));
}

function threadDeleteButton(thread) {
  return pgIconButton('trash', THREAD_DELETE_LABEL, event => {
    event.stopPropagation();
    confirmThreadDelete(thread);
  }, 'danger');
}

pgListen('histDeleted', result => pgToast(String(result?.message || ''), result?.ok ? 'ok' : 'danger'));
