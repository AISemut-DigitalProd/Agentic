const MOTION_ENGINES = [
  {
    id: 'hyperframes',
    name: 'HyperFrames',
    image: 'img/motion-hyperframes.jpg',
    accent: '#34c795',
    badge: 'Lightest',
    license: 'Apache-2.0',
    lang: 'HTML / GSAP',
    desc: 'Frame-accurate web compositions encoded directly to MP4 with FFmpeg.',
    skills: ['hyperframes', 'hyperframes-cli'],
    cli: 'npx hyperframes init . && npx hyperframes lint && npx hyperframes render --quality draft --output out/draft.mp4',
    tone: 'ok'
  },
  {
    id: 'remotion',
    name: 'Remotion',
    image: 'img/motion-remotion.jpg',
    accent: '#6878f0',
    badge: 'React',
    license: 'Source-avail*',
    lang: 'React / TS',
    desc: 'Component-driven product promos, UI mockups, and synced captions.',
    skills: ['remotion-best-practices', 'remotion-create', 'remotion-markup', 'remotion-captions', 'remotion-render'],
    cli: 'npx remotion render src/index.ts MainVideo out/draft.mp4 --concurrency=1 --scale=0.5',
    tone: 'acc'
  },
  {
    id: 'motion-canvas',
    name: 'Motion Canvas',
    image: 'img/motion-motion-canvas.jpg',
    accent: '#56b4e9',
    badge: 'Vector',
    license: 'MIT',
    lang: 'TypeScript',
    desc: 'Procedural vector explainers choreographed with signals and narration.',
    skills: ['motion-design', 'shot-composition'],
    cli: 'npm run serve (export MP4 via editor after review)',
    tone: 'info'
  },
  {
    id: 'threejs',
    name: 'Three.js / Voxel',
    image: 'img/motion-threejs.jpg',
    accent: '#e8a855',
    badge: '3D',
    license: 'MIT',
    lang: 'WebGL / JS',
    desc: 'Lightweight isometric worlds, voxel stories, and camera flythroughs.',
    skills: ['threejs-fundamentals', 'threejs-animation', 'animasi-voxel-hangat'],
    cli: 'npm run dev (preview at localhost:5173, capture via headless/FFmpeg)',
    tone: 'info'
  },
  {
    id: 'manim',
    name: 'Manim CE',
    image: 'img/motion-manim.jpg',
    accent: '#e2b95f',
    badge: 'Math',
    license: 'MIT',
    lang: 'Python',
    desc: 'Equations, algorithms, curves, and 3Blue1Brown-style visual proofs.',
    skills: ['manim-video'],
    cli: 'manim -pql scene.py MainScene',
    tone: 'warn'
  },
  {
    id: 'gsap-svg',
    name: 'GSAP / SVG',
    image: 'img/motion-gsap-svg.jpg',
    accent: '#e06c58',
    badge: 'Kinetic',
    license: 'MIT / Free',
    lang: 'HTML / SVG',
    desc: 'Logo reveals, kinetic typography, spring paths, and web micro-motion.',
    skills: ['gsap-core', 'gsap-timeline', 'svg-animation'],
    cli: 'Open index.html in IDE Preview tab or record via FFmpeg',
    tone: 'ok'
  }
];
const MOTION_ENGINE_MAP = Object.fromEntries(MOTION_ENGINES.map(e => [e.id, e]));

const MOTION_STAGES = [
  { id: 'brief', num: '1', label: 'Brief & Spec', short: 'Brief', desc: 'Format, duration, style, palette & creative goal.' },
  { id: 'script', num: '2', label: 'Script & Timing', short: 'Script', desc: 'Timed voiceover narration & story beats.' },
  { id: 'storyboard', num: '3', label: 'Storyboard', short: 'Storyboard', desc: 'Structured Scene Graph contract before coding.' },
  { id: 'audio', num: '4', label: 'Audio & Captions', short: 'Audio', desc: 'Voiceover, BGM cues, SFX & word-level captions.' },
  { id: 'build', num: '5', label: 'Build & Preview', short: 'Build', desc: 'Scaffold code from storyboard & live preview.' },
  { id: 'render', num: '6', label: 'Validate & Render', short: 'Render', desc: 'Lint, draft check, self-repair & final MP4.' }
];

const MOTION_RATIOS = ['9:16', '16:9', '1:1', '4:5'];
const MOTION_FPS = [24, 30, 60];
const MOTION_STYLES = ['SaaS Promo', 'Kinetic Typography', 'Explainer', 'Voxel Story', '3B1B Math', 'Data Chart', 'Logo Reveal'];
const MOTION_TRANSITIONS = ['cut', 'crossfade', 'slide-left', 'zoom-in', 'wipe', 'flash-white'];

const MOTION_QUICK_PROMPTS = {
  brief: ['Sharpen hook & visual direction', 'Suggest color palette & typography', 'Adapt brief for IG Reels & TikTok'],
  script: ['Generate tight timed script', 'Make opening 3s hook stronger', 'Rewrite in natural Bahasa Indonesia'],
  storyboard: ['Generate storyboard from script', 'Add camera motion & transitions', 'Tighten pacing for higher retention'],
  audio: ['Plan SFX hits & BGM mood', 'Add word-level caption timing', 'Suggest local TTS voiceover setup'],
  build: ['Scaffold full project from storyboard.json', 'Polish motion easing & springs', 'Start live preview & verify'],
  render: ['Run lint + draft render check', 'Fix timing/layout clipping errors', 'Render final MP4 (concurrency=1)']
};

const MOTION_TPL_PROMO = [
  { id: 'scene_1', title: 'Hook Title', durationSec: 3, component: 'TitleCard', camera: 'Zoom in subtle', visual: 'Bold headline on dark gradient with subtle glow', narration: 'Stop wasting hours editing videos manually.', caption: 'Stop editing manually', transition: 'zoom-in' },
  { id: 'scene_2', title: 'Problem Statement', durationSec: 5, component: 'KineticText', camera: 'Static centered', visual: 'Three fast-cut pain point cards sliding in', narration: 'Templates look generic and timelines break fast.', caption: 'Generic templates slow you down', transition: 'slide-left' },
  { id: 'scene_3', title: 'Product Reveal', durationSec: 8, component: 'ProductMockup', camera: 'Slow pan up', visual: 'Glassmorphic UI mockup animating storyboard to video', narration: 'Meet Motion Studio: brief, storyboard, and render automatically.', caption: 'Storyboard → Code → MP4', transition: 'crossfade' },
  { id: 'scene_4', title: 'Call to Action', durationSec: 4, component: 'EndCard', camera: 'Lock center', visual: 'Logo pulse + clean CTA button + handle', narration: 'Try it now and ship your next reel in minutes.', caption: 'Try it now', transition: 'cut' }
];

const MOTION_TPL_EXPLAINER = [
  { id: 'scene_1', title: 'Opening Question', durationSec: 4, component: 'TitleCard', camera: 'Drift in', visual: 'Large question with animated underline', narration: 'Ever wondered how this actually works under the hood?', caption: 'How does it work?', transition: 'crossfade' },
  { id: 'scene_2', title: 'Big Picture', durationSec: 7, component: 'DiagramFlow', camera: 'Pan left to right', visual: '3-node flow diagram drawing arrows sequentially', narration: 'First, your prompt becomes a structured script and scene graph.', caption: 'Prompt → Script → Scene Graph', transition: 'slide-left' },
  { id: 'scene_3', title: 'Key Mechanism', durationSec: 9, component: 'SplitVisual', camera: 'Focus highlight', visual: 'Code snippet on left synchronized with animated output on right', narration: 'Each scene compiles cleanly into deterministic frames.', caption: 'Deterministic frames', transition: 'wipe' },
  { id: 'scene_4', title: 'Example / Proof', durationSec: 6, component: 'DataChart', camera: 'Zoom subtle', visual: 'Clean animated bar/line metric comparison', narration: 'Result: faster iteration and consistent quality every time.', caption: 'Consistent quality', transition: 'crossfade' },
  { id: 'scene_5', title: 'Takeaway', durationSec: 4, component: 'SummaryCard', camera: 'Static', visual: '3 bullet recap + closing mark', narration: 'Plan the story first, then let the engine render the magic.', caption: 'Story first, render second', transition: 'cut' }
];

const MOTION_TPL_VOXEL = [
  { id: 'scene_1', title: 'Establishing Morning', durationSec: 5, component: 'VoxelWorld', camera: 'Slow aerial dolly down', visual: 'Warm blocky village at sunrise with soft volumetric light', narration: 'Pagi itu, desa kecil di kaki bukit mulai bangun.', caption: 'Pagi di desa kecil…', transition: 'crossfade' },
  { id: 'scene_2', title: 'Main Character Action', durationSec: 7, component: 'VoxelCharacter', camera: 'Medium tracking shot', visual: 'Block character walking along path carrying lantern/book', narration: 'Satu langkah kecil setiap hari ternyata jauh lebih berarti.', caption: 'Satu langkah kecil setiap hari', transition: 'crossfade' },
  { id: 'scene_3', title: 'Turning Point', durationSec: 8, component: 'VoxelCloseUp', camera: 'Push-in close up', visual: 'Warm lantern glow, particles floating gently around character', narration: 'Bukan soal seberapa cepat, tapi seberapa konsisten kita melangkah.', caption: 'Konsisten lebih penting dari cepat', transition: 'crossfade' },
  { id: 'scene_4', title: 'Quiet Closing Hikmah', durationSec: 5, component: 'TitleOverlay', camera: 'Pull back slowly', visual: 'Dusk sky settling over glowing voxel cottage + closing quote', narration: 'Mulai saja hari ini, pelan tapi pasti.', caption: 'Mulai hari ini', transition: 'fade' }
];

function motionNewProject() {
  return {
    id: '',
    name: 'Untitled Motion Project',
    folder: '',
    engine: 'hyperframes',
    stage: 'brief',
    brief: {
      ratio: '9:16',
      durationSec: 30,
      fps: 30,
      platform: 'Instagram Reels / TikTok',
      style: 'SaaS Promo',
      palette: 'Deep obsidian #0d1017, indigo #7c5cff, mint #34d399',
      audioMode: 'TTS + Subtle BGM',
      goal: ''
    },
    script: '',
    scenes: [],
    audio: { voiceover: 'Local TTS (Kokoro / Edge-TTS)', music: '', subtitles: true, beatSync: '' },
    quality: 'draft',
    updatedAt: 0
  };
}

function motionDimsForRatio(ratio) {
  return { '16:9': '1920×1080', '1:1': '1080×1080', '4:5': '1080×1350' }[ratio] || '1080×1920';
}

function motionTotalSec(scenes) {
  return (scenes || []).reduce((sum, s) => sum + (Number(s.durationSec) || 0), 0);
}
