// The home page's pictures scene's moves, as parts that run one after
// another. Each part starts with the wait before its change, and `start` puts a
// scene in the state the part begins from, so that one part can also play on
// its own.
import type { Rest, Step, Tween } from './scene-player';

export type Part = {
  name: string;
  start: () => void;
  run: (step: Step, tween: Tween, rest: Rest) => Promise<void>;
};

// Where the scene taps, in its 420 by 308 coordinates: a fixed point, or the
// dead center of the element a selector names.
const at: Record<string, [number, number] | string> = {
  tile: '.ds-gw img',
  cover: '.ds-cover',
  next: '.ds-next',
  paragraph: [55, 100],
};
const states = ['ds-lb-on', 'ds-listed', 'ds-zoom', 'ds-pinch', 'ds-tapping', 'ds-show-next'];
// The essay's spread shows in the lightbox 356 wide at (32, 46), at 0.3708
// of its pixels. The page grows 2.5 times around the start of the first
// paragraph, the drop cap's left edge at (55, 100.1), which the zoomed
// picture's transform-origin names: close enough to settle in to read, while
// a whole line still fits the window and the text stays sharp. The
// paragraph's lines run from x 55 to about 189, 5.75 apart.
const reading = { x: 55, y: 100.1, scale: 2.5, middle: 122, pitch: 5.75 };
// Where the page goes, `down` lines into the paragraph: the paragraph
// centred across the window, and that line at height 110.
const readAt = (down: number): [number, number] => [
  210 - reading.x - reading.scale * (reading.middle - reading.x),
  110 - reading.y - reading.scale * reading.pitch * down,
];
const ease = (t: number) => (t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2);
// A CSS cubic-bezier curve as a function of time: it solves the curve's x for
// `t` by Newton's method, then returns the curve's y there.
const bezier = (x1: number, y1: number, x2: number, y2: number) => {
  const at = (a: number, b: number, u: number) => 3 * a * u * (1 - u) ** 2 + 3 * b * u * u * (1 - u) + u ** 3;
  const slope = (a: number, b: number, u: number) => 3 * a * (1 - u) ** 2 + 6 * (b - a) * u * (1 - u) + 3 * (1 - b) * u * u;
  return (t: number) => {
    let u = t;
    for (let n = 0; n < 8; n++) {
      const d = slope(x1, x2, u);
      if (Math.abs(d) < 1e-6) break;
      u = Math.min(1, Math.max(0, u - (at(x1, x2, u) - t) / d));
    }
    return at(y1, y2, u);
  };
};
// A camera move: it gathers speed gently, so it never lurches, and spends
// longer slowing down than speeding up, so it settles onto where it lands.
const settle = bezier(0.4, 0, 0.2, 1);
// Near-linear with soft ends, for a pan that follows things as they arrive
// and for changes of light.
const sine = (t: number) => (1 - Math.cos(Math.PI * t)) / 2;
// The eye's pace down the page: even, with its speed rising over the first
// tenth and falling over the last, so it never starts or stops with a jolt.
const readPace = (t: number) => {
  const r = 0.1;
  const v = 1 / (1 - r);
  if (t < r) return (v * t * t) / (2 * r);
  if (t > 1 - r) return 1 - (v * (1 - t) ** 2) / (2 * r);
  return v * (t - r / 2);
};
// How close the camera comes to the strip: close enough to read the groups,
// see the spinners turn and the pictures arrive.
const zoom = 2.2;

export function detailsScene(root: HTMLElement) {
  const win = root.querySelector<HTMLElement>('.ds-win')!;
  // The essay's spread.
  const page = root.querySelector<HTMLElement>('.ds-essay img')!;
  let tx = 0;
  let ty = 0;
  const showPage = (scale = reading.scale) => {
    page.style.transition = 'none';
    page.style.transform = `translate(${tx}px,${ty}px) scale(${scale})`;
  };
  const clearPage = () => {
    tx = 0;
    ty = 0;
    page.style.transform = '';
    page.style.transition = '';
  };
  // Names what the scene does from now until the next beat, for whoever
  // listens, such as the scratch page's timelines, with the beat's row: its
  // place among its part's beats, from 0.
  let beatRow = 0;
  const beat = (what: string) => root.dispatchEvent(new CustomEvent('scene-beat', { detail: { row: beatRow++, what } }));
  // Each part's beats count from 0 each time the part runs.
  const numbered = (parts: Part[]): Part[] =>
    parts.map((part) => ({
      ...part,
      run: (step, tween, rest) => {
        beatRow = 0;
        return part.run(step, tween, rest);
      },
    }));
  const place = (where: string) => {
    const target = at[where];
    let [x, y] = typeof target === 'string' ? [0, 0] : target;
    if (typeof target === 'string') {
      const box = win.getBoundingClientRect();
      const el = root.querySelector<HTMLElement>(target)!.getBoundingClientRect();
      const scale = 420 / box.width;
      x = (el.left + el.width / 2 - box.left) * scale;
      y = (el.top + el.height / 2 - box.top) * scale;
    }
    root.style.setProperty('--px', `${x}px`);
    root.style.setProperty('--py', `${y}px`);
  };
  // How many of the catalogs' pictures have arrived.
  const arrivals = root.querySelectorAll('.ds-cat .ds-th').length;
  const got = (n: number) => root.style.setProperty('--got', String(n));
  // The camera: it scales the scene by `s` around the point (x, y), which
  // stays where it is. A point inside the window keeps every edge of the
  // scene outside the window, so the camera never shows past it, and moving
  // the point pans.
  const cam = root.querySelector<HTMLElement>('.ds-cam')!;
  let view = { x: 210, y: 154, s: 1 };
  const look = (x: number, y: number, s: number) => {
    view = { x, y, s };
    cam.style.transformOrigin = `${x}px ${y}px`;
    cam.style.transform = s === 1 ? '' : `scale(${s})`;
  };
  // The scene point at the window's centre, (210, 154), for a camera view.
  const centreOf = (v: typeof view): [number, number] => [(210 - (1 - v.s) * v.x) / v.s, (154 - (1 - v.s) * v.y) / v.s];
  // Moves the camera to a point and scale over `ms`, in a straight line: the
  // window's centre moves along the line between the two views' centres, and
  // the scale changes by the same factor each moment, so the move reads as one
  // even motion through space instead of a drift and then a dive.
  const glide = (tween: Tween, ms: number, x: number, y: number, s: number, curve = ease) => {
    const from = view;
    const [ax, ay] = centreOf(from);
    const [bx, by] = centreOf({ x, y, s });
    return tween(ms, (t) => {
      const e = curve(t);
      const k = from.s * (s / from.s) ** e;
      const cx = ax + (bx - ax) * e;
      const cy = ay + (by - ay) * e;
      // The point that stays still at scale k with that centre; at scale 1
      // every point stays still, so the window's centre stands in.
      if (Math.abs(1 - k) < 1e-6) look(210, 154, 1);
      else look((210 - k * cx) / (1 - k), (154 - k * cy) / (1 - k), k);
    });
  };
  // Where an element's centre is in the scene, wherever the camera looks:
  // the measure on screen, with the camera's view undone.
  const centre = (el: Element): [number, number] => {
    const box = win.getBoundingClientRect();
    const r = el.getBoundingClientRect();
    const k = 420 / box.width;
    const px = (r.left + r.width / 2 - box.left) * k;
    const py = (r.top + r.height / 2 - box.top) * k;
    return [view.x + (px - view.x) / view.s, view.y + (py - view.y) / view.s];
  };
  // Places the strip with the front's thumbnail at the centre, where it stays
  // for the whole scene: pictures that arrive and taps on thumbnails move
  // nothing else, so the only motion is the one the story needs.
  const strip = root.querySelector<HTMLElement>('.ds-strip')!;
  const centreStrip = () => {
    const th = strip.querySelector<HTMLElement>('.ds-t0')!;
    root.style.setProperty('--strip-x', `${210 - (th.offsetLeft + th.offsetWidth / 2)}px`);
  };
  // The height the camera scales around for the strip at scale `s`: it puts the strip halfway between where it would
  // sit with the scene's bottom edge at the window's (the point at 300) and
  // the window's middle height. The lightbox's dark ground reaches below the
  // window to fill the view there.
  const stripY = (s: number) => {
    const [, top] = centre(root.querySelector('.ds-t0')!);
    return (300 + (s * top - 154) / (s - 1)) / 2;
  };
  // Where the camera's point goes, at scale `s`, to show Your files' thumbnail
  // a fifth of the way in from the window's left edge, with the catalogs'
  // spinners to its right, where their pictures will arrive.
  const stripPoint = (s: number) => {
    const [lx] = centre(root.querySelector('.ds-t0')!);
    return (s * lx - 85) / (s - 1);
  };
  // Where the camera's point goes, at scale `s`, once it has followed the
  // arrivals to the right: far enough that the strip's last thumbnail,
  // Discogs' last picture, comes in 16 points from the window's right edge.
  // The catalogs' tiles must be listed, so the strip has its full length.
  const followPoint = (s: number) => {
    const last = [...root.querySelectorAll('.ds-strip .ds-th')].pop()!;
    const [cx] = centre(last);
    const right = cx + last.getBoundingClientRect().width * (420 / win.getBoundingClientRect().width) / view.s / 2;
    return (s * right - 404) / (s - 1);
  };
  // Follows tiles that land one after another along the strip, at the
  // camera's scale: the first lands `lead` ms in, and each next one `gaps`
  // ms after the one before. At each landing the camera has moved just far
  // enough to show that tile two thirds of the way across the window, never
  // back and never past the strip's end (followPoint). Between landings it
  // moves at an even pace, and the path is averaged over 0.4 s so its speed
  // changes smoothly and it starts and stops softly.
  const trail = (tween: Tween, tiles: Element[], gaps: number[], lead: number) => {
    const s = view.s, y = view.y;
    const end = followPoint(s);
    const keys: [number, number][] = [[0, view.x]];
    let t = lead;
    for (const [n, tile] of tiles.entries()) {
      const want = (s * centre(tile)[0] - 280) / (s - 1);
      keys.push([t, Math.min(end, Math.max(keys[keys.length - 1][1], want))]);
      t += gaps[n];
    }
    keys.push([t, end]);
    const at = (ms: number) => {
      if (ms >= t) return end;
      ms = Math.max(0, ms);
      const i = keys.findIndex(([k]) => k >= ms);
      if (i <= 0) return keys[0][1];
      const [t0, x0] = keys[i - 1], [t1, x1] = keys[i];
      return x0 + ((x1 - x0) * (ms - t0)) / (t1 - t0);
    };
    const smooth = (ms: number) => {
      let sum = 0;
      for (let d = -200; d <= 200; d += 50) sum += at(ms + d);
      return sum / 9;
    };
    // It runs 0.2 s past the last landing, so the average settles exactly
    // on the end.
    return tween(t + 200, (e) => look(smooth(e * (t + 200)), y, s));
  };
  // Every state after the first tap has the album open, so `set` opens it,
  // and only `reset` closes it.
  const set = (...classes: string[]) => {
    root.classList.remove(...states);
    root.classList.add('ds-open', ...classes);
    cam.style.opacity = '';
    showing(0);
    centreStrip();
  };
  // Shows the lightbox's picture at place `n` of the pictures it shows: the
  // front, the credits, the photo of the room, the inner sleeve, the back,
  // the essay. Its stage shows, and its thumbnail in the strip has the ring.
  const showing = (n: number) => {
    for (const el of root.querySelectorAll('.ds-stage.ds-on, .ds-th.ds-on')) el.classList.remove('ds-on');
    root.querySelector(`.ds-s${n}`)?.classList.add('ds-on');
    root.querySelector(`.ds-t${n}`)?.classList.add('ds-on');
  };
  // Taps at `where`: the ring swells and fades there.
  const tap = async (step: Step, where: string, hold = 180) => {
    place(where);
    root.classList.remove('ds-tapping');
    void root.offsetWidth;
    root.classList.add('ds-tapping');
    await step(hold);
  };

  // The album open, before anything else happens.
  const opened = () => {
    set();
    got(0);
    look(210, 154, 1);
    clearPage();
  };
  // The grid with the album closed, where the scene starts.
  const reset = () => {
    opened();
    root.classList.remove('ds-open');
    stopClock();
    show(track.from);
  };
  // A tap on Glass Weather's tile opens it under its row.
  const open: Part = {
    name: 'Open the album',
    start: reset,
    async run(step, _tween, rest) {
      beat('Rest on the grid');
      await rest(400);
      beat('Tap Glass Weather');
      await tap(step, 'tile');
      beat('The album opens');
      root.classList.add('ds-open');
      await step(500);
    },
  };
  // The now-playing bar's clock: while the scene plays, the playing track's
  // elapsed time counts up and its progress fills, as the app's bar does.
  // Juno Vale's Low Glass is 1:04 in when the scene starts.
  const track = { from: 64, length: 252 };
  let clock = 0;
  const show = (seconds: number) => {
    const s = Math.min(Math.floor(seconds), track.length);
    root.querySelector<HTMLElement>('.ds-elapsed')!.textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
    root.querySelector<HTMLElement>('.ds-fill')!.style.width = `${(100 * seconds) / track.length}%`;
  };
  const stopClock = () => {
    clearInterval(clock);
    clock = 0;
  };
  const runClock = () => {
    stopClock();
    const begin = performance.now();
    const tick = () => show(track.from + (performance.now() - begin) / 1000);
    tick();
    clock = window.setInterval(tick, 250);
  };
  // The last frame: the essay shown in the lightbox.
  const still = () => {
    stopClock();
    show(track.from + 12);
    set('ds-lb-on', 'ds-listed', 'ds-show-next');
    got(arrivals);
    showing(5);
    look(210, 154, 1);
    clearPage();
  };

  const parts: Part[] = [
    open,
    {
      // A tap on the cover opens the lightbox on the front, the one picture
      // the folder came with.
      name: 'Album to lightbox',
      start: opened,
      async run(step, _tween, rest) {
        beat('Rest on the album');
        await rest(400);
        beat('Tap the cover');
        await tap(step, 'cover', 60);
        root.classList.add('ds-lb-on');
      },
    },
    {
      // The scene rests on the front, then the camera moves in on the strip,
      // where the catalogs show spinners.
      name: 'Close on the strip',
      start() { set('ds-lb-on'); got(0); look(210, 154, 1); clearPage(); },
      async run(step, tween, rest) {
        beat('Rest on the front');
        await rest(1250);
        beat('Move in on the strip');
        await glide(tween, 900, stripPoint(zoom), stripY(zoom), zoom, settle);
      },
    },
    {
      // The catalogs answer: a grey tile pulses for each of their pictures,
      // then the pictures arrive one after another, and the camera follows
      // them along the strip.
      name: "The catalogs' pictures arrive",
      start() {
        set('ds-lb-on');
        got(0);
        look(stripPoint(zoom), stripY(zoom), zoom);
        clearPage();
      },
      async run(step, tween, rest) {
        beat('Spinners turn');
        await rest(500);
        // A grey tile pulses for each of the catalogs' pictures, then the
        // pictures arrive one after another. The booklet's spreads land a
        // little apart, since they are what the folder lacked most. The
        // camera follows the arrivals toward Discogs and never gets ahead of
        // them: it keeps each picture, as it lands, about two thirds of the
        // way across the window, with grey tiles still to come on its right,
        // and stops once Discogs' last picture is in view.
        beat('Grey tiles pulse');
        root.classList.add('ds-listed');
        const tiles = [...root.querySelectorAll('.ds-cat .ds-th')].slice(0, arrivals);
        const gaps = tiles.map((th) => (th.classList.contains('ds-w2') ? 260 : 140));
        const follow = trail(tween, tiles, gaps, 400);
        await step(400);
        beat('Pictures arrive');
        for (let n = 1; n <= arrivals; n++) {
          got(n);
          await step(gaps[n - 1]);
        }
        await follow;
      },
    },
    {
      // The camera pulls back to the whole lightbox: the front still shows
      // big, and the strip under it now has the whole package.
      name: 'Pull back to the lightbox',
      start() {
        set('ds-lb-on', 'ds-listed');
        got(arrivals);
        look(followPoint(zoom), stripY(zoom), zoom);
        clearPage();
      },
      async run(step, tween) {
        beat('Pull back to the lightbox');
        await glide(tween, 1000, 210, 154, 1);
      },
    },
    {
      // Presses of next browse the package toward the essay. The Cover Art
      // Archive's pictures follow the front in the strip, in the order the
      // scene browses them, so next goes straight into the booklet.
      name: 'Next to the essay',
      start() { set('ds-lb-on', 'ds-listed'); got(arrivals); look(210, 154, 1); clearPage(); },
      async run(step, _tween, rest) {
        beat('The next arrow shows');
        root.classList.add('ds-show-next');
        await rest(500);
        // Each press shows the next picture: the credits and the photo of
        // the room get a look, the inner sleeve and the back a glance, and
        // the essay, where the person stops, the longest hold.
        const pages: [string, number][] = [
          ['The credits show', 800],
          ['The photo of the room shows', 800],
          ['The inner sleeve shows', 300],
          ['The back shows', 300],
          ['The essay shows', 1100],
        ];
        for (const [n, [what, hold]] of pages.entries()) {
          beat(n === 0 ? 'Tap next' : 'Tap next again');
          await tap(step, 'next', 70);
          beat(what);
          showing(n + 1);
          await rest(hold);
        }
      },
    },
    {
      // Two fingers land on the start of the essay's first paragraph and
      // spread apart, and the page grows around the point between them
      // until the line is large enough to read.
      name: 'Pinch into the essay',
      start() { set('ds-lb-on', 'ds-listed', 'ds-show-next'); got(arrivals); showing(5); look(210, 154, 1); clearPage(); },
      async run(step, tween) {
        const [cx, cy] = at.paragraph as [number, number];
        // The two fingers, `dx` and `dy` either side of the point between
        // them, which moves with the page by `px` and `py`.
        const fingers = (dx: number, dy: number, px = 0, py = 0) => {
          root.style.setProperty('--dx', `${cx + px - dx}px`);
          root.style.setProperty('--dy', `${cy + py - dy}px`);
          root.style.setProperty('--d2x', `${cx + px + dx}px`);
          root.style.setProperty('--d2y', `${cy + py + dy}px`);
        };
        fingers(6, 11);
        // The script holds the page's size from the first frame, so the
        // zoomed style never shows before the fingers move.
        showPage(1);
        root.classList.remove('ds-show-next');
        root.classList.add('ds-pinch', 'ds-zoom');
        beat('Two fingers land');
        await step(110);
        beat('Pinch zooms in');
        // The size grows by the same factor each moment, as a pinch feels.
        const [x1, y1] = readAt(0);
        await tween(750, (t) => {
          const e = ease(t);
          tx = x1 * e;
          ty = y1 * e;
          fingers(6 + 24 * e, 11 + 47 * e, tx, ty);
          showPage(reading.scale ** e);
        });
        root.classList.remove('ds-pinch');
      },
    },
    {
      // The person settles in to read: after a moment, the page drifts
      // slowly up, about a line a second, as the eye moves down the
      // paragraph, and the scene fades out as it goes.
      name: 'Read, and fade out',
      start() {
        set('ds-lb-on', 'ds-listed', 'ds-zoom');
        got(arrivals);
        showing(5);
        look(210, 154, 1);
        [tx, ty] = readAt(0);
        showPage();
      },
      async run(_step, tween, rest) {
        beat('Rest on the paragraph');
        await rest(600);
        beat('Read down the paragraph');
        const drift = tween(4500, (t) => {
          ty = readAt(0)[1] + (readAt(4.5)[1] - readAt(0)[1]) * readPace(t);
          showPage();
        });
        await rest(2300);
        beat('Fade out');
        await tween(2200, (t) => (cam.style.opacity = String(1 - sine(t))));
        await drift;
      },
    },
  ];

  // Low Glass plays from the scene's first frame.
  const listen = () => runClock();
  // The scene starts on its first frame, drawn at once: the page's markup
  // leaves out what the script places, such as the strip's position, and a
  // scene's first play starts from here.
  root.classList.add('scene-snap');
  reset();
  void root.offsetHeight;
  root.classList.remove('scene-snap');
  return { reset, still, listen, parts: numbered(parts) };
}
