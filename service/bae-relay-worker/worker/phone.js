// A phone's connection to the relay: it enrolls its key, or vouches with an
// enrolled one (spec/bae.md §12.6). The Worker answers it without an object of
// its own.
import { check } from "./check.js";
import * as database from "./database.js";
import { PHONE_BYTES, PHONE_TIME } from "./limits.js";
import * as m from "./messages.js";
import { after, appleRoot } from "./outside.js";

const PLATFORMS = { 1: "apple", 2: "android" };
const REQUEST_BYTES = 33;

const refusal = (refused) => ({ refused, until: 0 });

// Whether the settings name bae's app for `platform`.
const accepts = (env, platform) =>
  (platform === "apple" ? env.APPLE_TEAM_ID : env.ANDROID_CERTIFICATE_DIGEST) !== "";

// Answer a phone on `socket`: each message with `answer`, which gets the message
// and its challenge and gives a message, or `refused` and `until`, or null for a
// message that is none of the phone's. Each challenge is for one message, and
// `once` ends the connection after the first answer.
export function converse(socket, answer, once) {
  socket.binaryType = "arraybuffer";
  socket.accept();
  let challenge = m.newChallenge();
  let open = true;
  const end = (code) => {
    if (!open) return;
    open = false;
    stopWaiting();
    m.close(socket, code);
  };
  const stopWaiting = after(socket, PHONE_TIME, () => end(m.TIME_UP));
  const take = async ({ data }) => {
    if (!open || data === m.PING) {
      if (open) socket.send(m.PONG);
      return;
    }
    const asked = challenge;
    challenge = null;
    // The phone sent a second message before the answer to the first.
    if (asked === null || typeof data === "string") return end(m.BROKEN_MESSAGE);
    if (data.byteLength > PHONE_BYTES) return end(m.BROKEN_MESSAGE);
    let answered;
    try {
      answered = await answer(m.hex(asked), new Uint8Array(data));
    } catch (error) {
      console.error("a phone's request failed", error);
      answered = refusal(m.RELAY_FAILED);
    }
    if (!open) return;
    if (answered === null) return end(m.BROKEN_MESSAGE);
    socket.send(
      answered.refused === undefined ? answered : m.refused(answered.refused, answered.until),
    );
    if (once) return end(m.FINISHED);
    challenge = m.newChallenge();
    socket.send(m.message(m.CHALLENGE, challenge));
  };
  socket.addEventListener("message", (event) => {
    take(event).catch((error) => {
      console.error("answering a phone failed", error);
      end(m.RELAY_FAILED);
    });
  });
  socket.addEventListener("close", () => {
    socket.close();
    open = false;
    stopWaiting();
  });
  socket.send(m.message(m.CHALLENGE, challenge));
}

// Enroll a phone's key, which the attestation names.
export async function enroll(env, challenge, bytes) {
  const platform = PLATFORMS[bytes[1]];
  if (bytes[0] !== m.ENROLL || platform === undefined) return null;
  if (!accepts(env, platform)) return refusal(m.PLATFORM_OFF);
  const time = database.seconds();
  const googleRoots = platform === "android" ? await database.googleRoots(env.DB, time) : [];
  if (googleRoots === null) return refusal(m.GOOGLE_COPY_OLD);
  const checked = check({
    check: "enrollment",
    platform,
    relay: env.RELAY_NAME,
    challenge,
    attestation: m.hex(bytes.subarray(2)),
    now: time,
    appleTeam: env.APPLE_TEAM_ID,
    appleRoot: appleRoot(),
    androidSigner: env.ANDROID_CERTIFICATE_DIGEST,
    googleRoots,
  });
  if (checked.refused !== undefined) return refusal(checked.refused);
  const refused = await database.enroll(env.DB, { platform, ...checked.enrolled }, time);
  return refused ?? m.message(m.ENROLLED);
}

// Do what an enrolled phone asks for: vouch for a computer, renew a vouch, or
// read when one ends.
export async function request(env, id, challenge, bytes) {
  const act = { [m.VOUCH]: vouch, [m.RENEW]: renew, [m.READ]: read }[bytes[0]];
  if (act === undefined || bytes.length <= REQUEST_BYTES) return null;
  const phone = await database.phone(env.DB, id);
  if (phone === null) return refusal(m.NOT_ENROLLED);
  if (!accepts(env, phone.platform)) return refusal(m.PLATFORM_OFF);
  const checked = check({
    check: "request",
    platform: phone.platform,
    key: phone.key,
    relay: env.RELAY_NAME,
    challenge,
    request: m.hex(bytes.subarray(0, REQUEST_BYTES)),
    signature: m.hex(bytes.subarray(REQUEST_BYTES)),
    appleTeam: env.APPLE_TEAM_ID,
  });
  if (checked.refused !== undefined) return refusal(checked.refused);
  const refused = await database.admit(env.DB, id, checked.requested.counter, database.seconds());
  if (refused !== null) return refused;
  const answer = await act(env, id, m.hex(bytes.subarray(1, REQUEST_BYTES)));
  return answer.ends === undefined ? answer : m.message(m.VOUCHED, [answer.ends, 8]);
}

const vouch = (env, id, computer) => env.COMPUTERS.getByName(computer).ask(id);

async function renew(env, id, computer) {
  const answer = await database.renew(env.DB, id, computer, database.seconds());
  if (answer.ends === undefined) return answer;
  try {
    await env.COMPUTERS.getByName(computer).tell();
  } catch (error) {
    // The change stays in the list of those that the object has yet to read, and
    // the Worker's next run tells it.
    console.error("telling a computer of its renewed vouch failed", error);
  }
  return answer;
}

const read = (env, id, computer) => database.read(env.DB, id, computer, database.seconds());
