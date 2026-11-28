// Plays a card's scene once: it starts when the scene reaches the middle of
// the viewport, pauses while the scene is out of the viewport, and stays on its
// last frame when it ends. A click or tap plays it again from the start. One
// scene plays at a time: when a scene starts, every other scene goes back to its
// first frame and waits to start again when it next reaches the middle. A scene
// that reaches the middle starts only once at least 70% of the last scene to
// start is off the screen.

export type Scene = {
  // Runs the scene once. Every wait goes through `step` and every timed change
  // through `tween`, so that both stop while the scene is paused.
  play: (step: Step, tween: Tween) => Promise<void>;
  // Puts the scene back in its first frame.
  reset: () => void;
  // Draws the scene's last frame, for people who ask for reduced motion.
  still: () => void;
};

export type Step = (ms: number) => Promise<void>;
export type Tween = (ms: number, frame: (progress: number) => void) => Promise<void>;

class Replaced extends Error {}

type Player = {
  // Stops the scene and puts it back on its first frame.
  stop: () => void;
  // Starts the scene if it waits in the middle of the viewport.
  startIfReady: () => void;
  // Whether more than 30% of the scene is on the screen.
  showing: boolean;
};

const players = new Set<Player>();
// The last scene to start, which holds back the others while more than 30% of it
// is on the screen.
let current: Player | null = null;

const heldBack = (player: Player) => current !== null && current !== player && current.showing;

export function playScene(root: HTMLElement, scene: Scene) {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    scene.still();
    return;
  }

  let generation = 0;
  let state: 'waiting' | 'playing' | 'done' = 'waiting';
  let paused = false;

  const setPaused = (value: boolean) => {
    paused = value;
    root.classList.toggle('scene-paused', value);
  };

  const tween: Tween = (ms, frame) => {
    const mine = generation;
    return new Promise((resolve, reject) => {
      let elapsed = 0;
      let last = performance.now();
      const tick = (now: number) => {
        if (mine !== generation) return reject(new Replaced());
        if (!paused) elapsed += now - last;
        last = now;
        const progress = Math.min(1, elapsed / ms);
        frame(progress);
        if (progress < 1) requestAnimationFrame(tick);
        else resolve();
      };
      requestAnimationFrame(tick);
    });
  };

  const step: Step = (ms) => tween(ms, () => {});

  const toFirstFrame = () => {
    root.classList.add('scene-snap');
    scene.reset();
    void root.offsetHeight;
    root.classList.remove('scene-snap', 'scene-fade');
  };

  const stop = () => {
    // A waiting scene is already on its first frame, unless a click is fading it out.
    if (state === 'waiting' && !root.classList.contains('scene-fade')) return;
    generation++;
    state = 'waiting';
    setPaused(false);
    toFirstFrame();
  };
  let inBand = false;
  const player: Player = {
    stop,
    startIfReady: () => {
      if (inBand && state === 'waiting' && !heldBack(player)) start();
    },
    showing: false,
  };
  players.add(player);

  const start = async () => {
    for (const other of players) if (other !== player) other.stop();
    current = player;
    state = 'playing';
    setPaused(false);
    try {
      await scene.play(step, tween);
      state = 'done';
    } catch (error) {
      if (!(error instanceof Replaced)) throw error;
    }
  };

  root.addEventListener('click', async () => {
    const mine = ++generation;
    root.classList.add('scene-fade');
    await new Promise((resolve) => setTimeout(resolve, 300));
    if (mine !== generation) return;
    toFirstFrame();
    start();
  });

  // The band in the middle fifth of the viewport: a scene starts, or goes on
  // after a pause, once it overlaps the band.
  new IntersectionObserver(
    (entries) => {
      inBand = entries.some((entry) => entry.isIntersecting);
      if (!inBand) return;
      if (state === 'playing') setPaused(false);
      else player.startIfReady();
    },
    { rootMargin: '-40% 0px -40% 0px' },
  ).observe(root);

  // Whether the scene is on the screen at all, and whether more than 30% of it
  // is. Once 70% of the last scene to start has left the screen, a scene waiting
  // in the middle starts.
  new IntersectionObserver(
    (entries) => {
      const entry = entries[entries.length - 1];
      if (state === 'playing' && !entry.isIntersecting) setPaused(true);
      player.showing = entry.intersectionRatio > 0.3;
      if (current === player && !player.showing) for (const other of players) other.startIfReady();
    },
    { threshold: [0, 0.3] },
  ).observe(root);
}
