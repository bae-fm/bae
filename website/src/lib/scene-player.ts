// Plays a card's scene once: it starts when the scene reaches the middle of
// the viewport, pauses while the scene is out of the viewport, and stays on its
// last frame when it ends. A click or tap plays it again from the start.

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

  const start = async () => {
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
    root.classList.add('scene-snap');
    scene.reset();
    void root.offsetHeight;
    root.classList.remove('scene-snap', 'scene-fade');
    start();
  });

  // The band in the middle fifth of the viewport: a scene starts, or goes on
  // after a pause, once it overlaps the band.
  new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      if (state === 'waiting') start();
      else if (state === 'playing') setPaused(false);
    },
    { rootMargin: '-40% 0px -40% 0px' },
  ).observe(root);

  new IntersectionObserver((entries) => {
    if (state === 'playing' && entries.every((entry) => !entry.isIntersecting)) setPaused(true);
  }).observe(root);
}
