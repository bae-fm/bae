// bae's relay (spec/bae.md §12): passes encrypted bytes between a computer that
// keeps a library and the devices of its person. A real phone vouches for each
// computer.
import { check } from "./check.js";
import * as database from "./database.js";
import * as m from "./messages.js";
import { get } from "./outside.js";
import * as phone from "./phone.js";

export { Computer } from "./computer.js";

const GOOGLE = "https://android.googleapis.com/attestation/";

// The one of the two schedules (wrangler.json) that tells computers of changes.
const EACH_MINUTE = "* * * * *";

// The computers that one run of the job tells of a change, and how many at one
// time.
const MOST_TOLD = 1000;
const TOLD_TOGETHER = 50;

// The addresses. All but the one to enroll at have the key of a computer or the
// id of a phone.
const PATH = /^\/(?:(enroll)|(computer|device|phone)\/([0-9a-f]{64}))$/;

export default {
  async fetch(request, env) {
    const path = PATH.exec(new URL(request.url).pathname);
    const upgrade = request.headers.get("Upgrade")?.toLowerCase();
    if (path === null || request.method !== "GET" || upgrade !== "websocket") {
      return new Response(null, { status: 404 });
    }
    const [, enrolls, side, id] = path;
    const key = network(request.headers.get("CF-Connecting-IP"));
    if (!(await env.CONNECTIONS.limit({ key })).success) return refuse(m.TOO_MANY_CONNECTIONS);
    if (side === "computer" || side === "device") {
      const answer = await env.COMPUTERS.getByName(id).fetch(request);
      if (answer.status === 101) return answer;
      const { refused, until } = await answer.json();
      return refuse(refused, until);
    }
    if (enrolls && !(await env.ENROLLMENTS.limit({ key })).success) {
      return refuse(m.TOO_MANY_ENROLLMENTS);
    }
    const { 0: client, 1: socket } = new WebSocketPair();
    if (enrolls) phone.converse(socket, (...sent) => phone.enroll(env, ...sent), true);
    else phone.converse(socket, (...sent) => phone.request(env, id, ...sent), false);
    return new Response(null, { status: 101, webSocket: client });
  },

  async scheduled({ cron }, env) {
    if (cron === EACH_MINUTE) await each(tellComputers(env), fetchFirstGoogle(env));
    else await each(fetchGoogle(env), clean(env));
  },
};

// Wait for each of `parts`. One that fails cuts off no other, and still fails the
// run.
async function each(...parts) {
  const ended = await Promise.allSettled(parts);
  const failed = ended.filter(({ status }) => status === "rejected");
  if (failed.length > 0) throw new AggregateError(failed.map(({ reason }) => reason));
}

const clean = async (env) => database.clean(env.DB, database.seconds());

// Close a connection for the reason `code` as it opens. A WebSocket's client
// hears a close code, and not each hears an HTTP status.
function refuse(code, until = 0) {
  const { 0: client, 1: socket } = new WebSocketPair();
  socket.accept();
  m.close(socket, code, until);
  return new Response(null, { status: 101, webSocket: client });
}

// What the limits for each internet address count by: an IPv4 address, or the
// first 64 bits of an IPv6 address, which one connection to the internet has to
// itself.
export function network(address) {
  if (!address.includes(":")) return address;
  const [before, after] = address.split("::").map((part) => part.split(":").filter(Boolean));
  const groups = after === undefined
    ? before
    : [...before, ...Array(8 - before.length - after.length).fill("0"), ...after];
  return groups
    .slice(0, 4)
    .map((group) => parseInt(group, 16).toString(16))
    .join(":");
}

// Have the object of each computer whose vouches or block changed read them. The
// object removes the change from the list, so a call that fails is made again
// in the next run.
async function tellComputers(env) {
  const computers = await database.untold(env.DB, MOST_TOLD);
  for (let at = 0; at < computers.length; at += TOLD_TOGETHER) {
    const told = await Promise.allSettled(
      computers
        .slice(at, at + TOLD_TOGETHER)
        .map((name) => env.COMPUTERS.getByName(name).tell()),
    );
    for (const { reason } of told.filter(({ status }) => status === "rejected")) {
      console.error("telling a computer of a change failed", reason);
    }
  }
}

// A new relay has no copy of Google's lists yet.
async function fetchFirstGoogle(env) {
  if (!(await database.hasGoogle(env.DB))) await fetchGoogle(env);
}

// Fetch what Google publishes about Android's attestations. A fetch that fails
// or that gives something else leaves the last good copy.
async function fetchGoogle(env) {
  const [roots, status] = await Promise.all(
    ["root", "status"].map(async (name) => {
      const response = await get(GOOGLE + name);
      if (!response.ok) throw new Error(`Google's ${name} answered ${response.status}`);
      return response.text();
    }),
  );
  const checked = check({ check: "google", roots, status });
  if (checked.refused !== undefined) throw new Error("Google's lists have another form");
  await database.keepGoogle(env.DB, checked.google, database.seconds());
}
