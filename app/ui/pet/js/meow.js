const AUDIO_PATH = 'audio/';
const AUDIO_EXTENSION = '.mp3';
const MEOW_VOLUME = 0.55;

let meowAudio = null;

const stopMeow = () => {
  if (!meowAudio) return;
  meowAudio.pause();
  if (meowAudio.src) URL.revokeObjectURL(meowAudio.src);
  meowAudio = null;
};

const fetchClipBlob = async call => {
  const response = await fetch(AUDIO_PATH + call + AUDIO_EXTENSION);
  if (!response.ok) throw new Error(call);
  return response.blob();
};

const playMeow = async call => {
  if (meowAudio) return;
  const audio = new Audio();
  meowAudio = audio;
  audio.volume = MEOW_VOLUME;
  const release = () => {
    if (meowAudio === audio) stopMeow();
  };
  audio.addEventListener('ended', release, { once: true });
  audio.addEventListener('error', release, { once: true });
  try {
    const clip = await fetchClipBlob(call);
    if (meowAudio !== audio) return;
    audio.src = URL.createObjectURL(clip);
    await audio.play();
  } catch {
    release();
  }
};

document.addEventListener('visibilitychange', () => {
  if (document.hidden) stopMeow();
});
