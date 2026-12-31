// The outside that the tests give the relay in place of worker/outside.js: a
// clock that stands still until a test advances it, Google's answers, and a
// root of Apple's that the tests sign with.

export const world = {
  // Milliseconds since 1970. The year keeps the runtime's own clock from ever
  // running an alarm: `advance` runs those that are due.
  time: Date.UTC(2100, 0, 1),
  appleRoot: "",
  // Google's answers by the end of their address: a text, or null for an error.
  google: { root: null, status: null },
  // Whether the other side of a connection, given what the object keeps of it,
  // answers no ping.
  silent: () => false,
  // Which statements fail, a pattern of their SQL: `failing` before they run,
  // and `lost` after, where the answer does not arrive.
  failing: null,
  lost: null,
  // What the next read of a computer's vouches waits for once it is done.
  holding: null,
};

const timers = new Set();

export const now = () => world.time;

// A timer has to run in the object that set it, so each looks at the clock
// itself, and `timersDone` waits for those whose time has come.
export function after(ms, act) {
  const timer = { at: world.time + ms, ...Promise.withResolvers() };
  const stop = () => {
    clearInterval(timer.interval);
    timers.delete(timer);
    timer.resolve();
  };
  timer.stop = stop;
  timer.interval = setInterval(() => {
    if (world.time < timer.at) return;
    stop();
    act();
  }, 1);
  timers.add(timer);
  return stop;
}

export async function timersDone() {
  for (;;) {
    const due = [...timers].filter(({ at }) => at <= world.time);
    if (due.length === 0) return;
    while (due.some((timer) => timers.has(timer))) await scheduler.wait(1);
  }
}

// workerd runs until no timer is left.
export function stopTimers() {
  for (const timer of [...timers]) timer.stop();
}

export const answeredAt = (_ctx, socket) =>
  world.silent(socket.deserializeAttachment()) ? null : world.time;

export async function get(url) {
  const answer = world.google[url.split("/").at(-1)];
  return answer === null ? new Response("", { status: 503 }) : new Response(answer);
}

export const appleRoot = () => world.appleRoot;
