const VOICE_BUTTON_ID = 'voiceMic';
const VOICE_PROMPT_ID = 'prompt';
const VOICE_MAX_RECORD_MS = 60000;
const VOICE_ICON_SIZE = 18;
const VOICE_CANCEL_KEY = 'Escape';
const VOICE_STATE = { idle: 'idle', recording: 'recording', transcribing: 'transcribing' };
const VOICE_TITLES = {
  idle: 'Tahan untuk bicara',
  recording: 'Merekam, lepas untuk selesai (Esc membatalkan)',
  transcribing: 'Menyalin suara, klik untuk membatalkan'
};
const VOICE_ERROR_PREFIX = 'Suara: ';
const VOICE_EMPTY_ERROR = 'Tidak ada suara yang dikenali.';

let voiceState = VOICE_STATE.idle;
let voiceTimer = null;

function voiceButton() {
  return document.getElementById(VOICE_BUTTON_ID);
}

function voiceRender(state) {
  voiceState = state;
  const button = voiceButton();
  button.classList.toggle('recording', state === VOICE_STATE.recording);
  button.classList.toggle('busy', state === VOICE_STATE.transcribing);
  button.title = VOICE_TITLES[state];
  button.setAttribute('aria-label', VOICE_TITLES[state]);
}

function voiceClearTimer() {
  clearTimeout(voiceTimer);
  voiceTimer = null;
}

function voiceBegin() {
  if (voiceState !== VOICE_STATE.idle) return;
  voiceRender(VOICE_STATE.recording);
  send({ op: 'voiceStart' });
  voiceTimer = setTimeout(voiceEnd, VOICE_MAX_RECORD_MS);
}

function voiceEnd() {
  if (voiceState !== VOICE_STATE.recording) return;
  voiceClearTimer();
  voiceRender(VOICE_STATE.transcribing);
  send({ op: 'voiceStop' });
}

function voiceCancel() {
  if (voiceState === VOICE_STATE.idle) return;
  voiceClearTimer();
  voiceRender(VOICE_STATE.idle);
  send({ op: 'voiceCancel' });
}

function voiceFillPrompt(text) {
  const prompt = document.getElementById(VOICE_PROMPT_ID);
  const heard = String(text ?? '').trim();
  if (!heard) return pgToast(VOICE_ERROR_PREFIX + VOICE_EMPTY_ERROR, 'danger');
  prompt.value = prompt.value ? prompt.value.trimEnd() + ' ' + heard : heard;
  prompt.dispatchEvent(new Event('input'));
  prompt.focus();
}

function voiceInit() {
  const button = voiceButton();
  button.innerHTML = uiIcon('mic', VOICE_ICON_SIZE);
  voiceRender(VOICE_STATE.idle);
  button.addEventListener('pointerdown', event => {
    event.preventDefault();
    if (voiceState === VOICE_STATE.transcribing) return voiceCancel();
    voiceBegin();
  });
  ['pointerup', 'pointerleave', 'pointercancel'].forEach(name => button.addEventListener(name, voiceEnd));
  document.addEventListener('keydown', event => { if (event.key === VOICE_CANCEL_KEY) voiceCancel(); });
  pgListen('voiceTranscript', payload => {
    if (voiceState !== VOICE_STATE.transcribing) return;
    voiceRender(VOICE_STATE.idle);
    voiceFillPrompt(payload?.text);
  });
  pgListen('voiceError', payload => {
    voiceClearTimer();
    voiceRender(VOICE_STATE.idle);
    pgToast(VOICE_ERROR_PREFIX + String(payload?.error ?? ''), 'danger');
  });
}

voiceInit();
