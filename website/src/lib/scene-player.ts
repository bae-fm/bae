// Plays a card's scene: it plays from the start each time it reaches the middle
// of the viewport, unless it is already playing, and stays on its last frame when
// it ends. A scene that leaves the screen while it plays jumps to its last frame.
// A click or tap plays it again from the start. One scene plays at a time, and a
// playing scene keeps playing while the next one reaches the middle: the next one
// starts once it moves up past the line 17% down the viewport (or, coming from
// above, down past the line 17% up from the bottom), and then the playing scene
// jumps to its last frame.

export type Scene = {
  // Runs the scene once. Every wait goes through `step` or `rest` and every
  // timed change through `tween`, so that all three end when the scene stops.
  play: (step: Step, tween: Tween, rest: Rest) => Promise<void>;
  // Puts the scene back in its first frame.
  reset: () => void;
  // Draws the scene's last frame from its first frame.
  still: () => void;
};

export type Step = (ms: number) => Promise<void>;

// A rest: a wait before an action, which the player makes a little different
// on each play, within 7% of `ms`, so the scene does not look machine-timed.
export type Rest = (ms: number) => Promise<void>;
const vary = (ms: number) => ms * (0.93 + Math.random() * 0.14);
export type Tween = (ms: number, frame: (progress: number) => void) => Promise<void>;

class Replaced extends Error {}

type Player = {
  root: HTMLElement;
  playing: () => boolean;
  // Stops the scene if it plays and puts it on its last frame.
  stop: () => void;
  // Plays the scene if it has reached where it starts since it last played.
  startIfDue: () => void;
};

const players = new Set<Player>();

// Lets each other scene start if it is due, once a scene stops playing.
const released = (by: Player) => {
  for (const other of players) if (other !== by) other.startIfDue();
};

export function playScene(root: HTMLElement, scene: Scene) {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    scene.still();
    return;
  }

  let generation = 0;
  // A scene waits on its first frame until it first plays, and is done on its
  // last frame once it ends or stops.
  let state: 'waiting' | 'playing' | 'done' = 'waiting';
  // Whether the scene overlaps the middle fifth of the viewport, the line 17%
  // down it and the line 17% up from its bottom, and whether it has entered one
  // of them since it last played.
  let inMiddle = false;
  let inTop = false;
  let inBottom = false;
  let due = false;

  const tween: Tween = (ms, frame) => {
    const mine = generation;
    return new Promise((resolve, reject) => {
      const begin = performance.now();
      const tick = (now: number) => {
        if (mine !== generation) return reject(new Replaced());
        const progress = Math.min(1, (now - begin) / ms);
        frame(progress);
        if (progress < 1) requestAnimationFrame(tick);
        else resolve();
      };
      requestAnimationFrame(tick);
    });
  };

  const step: Step = (ms) => tween(ms, () => {});
  const rest: Rest = (ms) => step(vary(ms));

  // Puts the scene on its first frame, or with `last` on its last frame, with no
  // transitions.
  const snapTo = (last: boolean) => {
    root.classList.add('scene-snap');
    scene.reset();
    if (last) scene.still();
    void root.offsetHeight;
    root.classList.remove('scene-snap', 'scene-fade');
  };

  const stop = () => {
    if (state !== 'playing') return;
    generation++;
    state = 'done';
    snapTo(true);
  };

  // Plays the scene from its first frame. A scene that is not on its first frame
  // fades out before it goes back there.
  const play = async () => {
    due = false;
    for (const other of players) if (other !== player) other.stop();
    const mine = ++generation;
    const fade = state !== 'waiting';
    state = 'playing';
    if (fade) {
      root.classList.add('scene-fade');
      await new Promise((resolve) => setTimeout(resolve, 300));
      if (mine !== generation) return;
      snapTo(false);
    }
    try {
      await scene.play(step, tween, rest);
      state = 'done';
      released(player);
    } catch (error) {
      if (!(error instanceof Replaced)) throw error;
    }
  };

  const player: Player = {
    root,
    playing: () => state === 'playing',
    stop,
    startIfDue: () => {
      if (!due || state === 'playing') return;
      const current = [...players].find((other) => other !== player && other.playing());
      if (!current) {
        if (inMiddle) play();
        return;
      }
      const below = root.getBoundingClientRect().top > current.root.getBoundingClientRect().top;
      if (below ? inTop : inBottom) play();
    },
  };
  players.add(player);

  root.addEventListener('click', play);

  const watch = (rootMargin: string, set: (inside: boolean) => void) =>
    new IntersectionObserver(
      (entries) => {
        const inside = entries.some((entry) => entry.isIntersecting);
        set(inside);
        if (inside) due = true;
        player.startIfDue();
      },
      { rootMargin },
    ).observe(root);
  watch('-40% 0px -40% 0px', (inside) => (inMiddle = inside));
  watch('-17% 0px -82% 0px', (inside) => (inTop = inside));
  watch('-82% 0px -17% 0px', (inside) => (inBottom = inside));

  // A playing scene that leaves the screen jumps to its last frame.
  new IntersectionObserver((entries) => {
    if (entries[entries.length - 1].isIntersecting || state !== 'playing') return;
    stop();
    released(player);
  }).observe(root);
}
