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
  // What happens just before, or just after, the next batch of statements.
  before: null,
  holding: null,
  // Which addresses are over a limit, by the limit's name, and the addresses
  // that the relay asked about.
  over: null,
  counted: [],
};

const timers = new Set();

export const now = () => world.time;

export function after(owner, ms, act) {
  const timer = { owner, at: world.time + ms, act };
  timers.add(timer);
  return () => timers.delete(timer);
}

// Run the timers that are due of the owners that `mine` says yes to.
export function runTimers(mine) {
  for (const timer of timers) {
    if (timer.at > world.time || !mine(timer.owner)) continue;
    timers.delete(timer);
    timer.act();
  }
}

export const answeredAt = (_ctx, socket) =>
  world.silent(socket.deserializeAttachment()) ? null : world.time;

export async function get(url) {
  const answer = world.google[url.split("/").at(-1)];
  return answer === null ? new Response("", { status: 503 }) : new Response(answer);
}

export const appleRoot = () => world.appleRoot;
