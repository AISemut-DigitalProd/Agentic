const CLIP_PATH = 'json/';
const CLIP_EXTENSION = '.json';
const ONCE_REVERT_MS = 3000;
const SLEEP_CLIP = 'sleep';
const FOCUS_CLIP = 'focus';
const PLAY_CLIPS = ['play', 'play-console'];
const MOOD_CLIPS = {
  sleeping: 'sleep',
  tired: 'tired',
  angry: 'angry',
  sad: 'sad',
  nervous: 'nervous',
  affectionate: 'love',
  smiling: 'smile',
  idle: 'idle'
};

const MochiAnimator = (() => {
  const cache = {};
  const box = byId('lottieBox');
  const fallback = byId('fallbackSvg');
  const motionPreference = window.matchMedia('(prefers-reduced-motion: reduce)');
  let anim = null;
  let currentClip = null;
  let requestedClip = null;
  let requestedLoop = false;
  let requestCounter = 0;
  let baseMood = 'idle';
  let focused = false;
  let revertTimer = null;
  let playToggle = false;

  const syncPlayback = () => {
    if (!anim) return;
    if (motionPreference.matches || petUi.dragging || document.hidden) anim.pause();
    else anim.play();
  };

  const showFallback = () => {
    box.style.display = 'none';
    fallback.style.display = 'block';
  };

  const loadClip = async clip => {
    if (cache[clip]) return cache[clip];
    const response = await fetch(CLIP_PATH + clip + CLIP_EXTENSION);
    if (!response.ok) throw new Error(clip);
    cache[clip] = await response.json();
    return cache[clip];
  };

  const currentMood = () => {
    if (baseMood === SLEEP_CLIP) return SLEEP_CLIP;
    return focused ? FOCUS_CLIP : baseMood;
  };

  const mountClip = (clip, loop, data) => {
    if (anim) anim.destroy();
    box.style.display = 'block';
    fallback.style.display = 'none';
    anim = window.lottie.loadAnimation({
      container: box,
      renderer: 'svg',
      loop,
      autoplay: false,
      animationData: data
    });
    anim.setSubframe(false);
    currentClip = clip;
    box.dataset.expression = clip;
    syncPlayback();
  };

  const replayCurrent = loop => {
    anim.loop = loop;
    if (!loop) anim.goToAndStop(0, true);
    syncPlayback();
  };

  const play = async (clip, loop) => {
    if (requestedClip === clip && requestedLoop === loop && loop) return;
    requestedClip = clip;
    requestedLoop = loop;
    const request = ++requestCounter;
    if (currentClip === clip && anim) return replayCurrent(loop);
    if (!window.lottie) return showFallback();
    try {
      const data = await loadClip(clip);
      if (request === requestCounter) mountClip(clip, loop, data);
    } catch {
      if (request !== requestCounter) return;
      requestedClip = null;
      showFallback();
    }
  };

  const showMood = () => {
    if (!revertTimer) play(currentMood(), true);
  };

  const resolveClip = clip => {
    if (clip !== PLAY_CLIPS[0]) return clip;
    playToggle = !playToggle;
    return PLAY_CLIPS[Number(playToggle)];
  };

  motionPreference.addEventListener('change', syncPlayback);
  document.addEventListener('visibilitychange', syncPlayback);

  return {
    setMood(mood, isFocused) {
      baseMood = MOOD_CLIPS[mood] || 'idle';
      focused = isFocused;
      showMood();
    },
    playOnce(clip) {
      clearTimeout(revertTimer);
      revertTimer = null;
      const target = resolveClip(clip);
      if (target === currentMood()) return showMood();
      revertTimer = setTimeout(() => {
        revertTimer = null;
        showMood();
      }, ONCE_REVERT_MS);
      play(target, false);
    },
    refreshPlayback: syncPlayback
  };
})();
