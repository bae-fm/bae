// A computer's Durable Object: the computer's connection, its devices'
// connections, and the bytes between them (spec/bae.md §12.4 and §12.5).
import { DurableObject } from "cloudflare:workers";
import { check } from "./check.js";
import * as database from "./database.js";
import {
  AGREEMENT_TIME,
  BURST,
  DAY,
  DAY_BYTES,
  DEVICES,
  HOUR,
  MINUTE,
  MOST_CREDIT,
  MOST_DATA,
  PROOF_TIME,
  RATE,
  SECOND,
  SILENCE,
} from "./limits.js";
import * as m from "./messages.js";
import { after, answeredAt, now } from "./outside.js";

// The object writes the day's counts after this many bytes, and when the
// connections rest.
const SAVED_BYTES = 16 * 1024 * 1024;

const DAY_KEY = "day:";
const VOUCHES_KEY = "vouches";

const dayOf = (time) => new Date(time).toISOString().slice(0, 10);

// What the object stores, beside its alarm:
// - "vouches", the computer's valid vouches while it is connected, so that the
//   object knows after hibernation when the last one ends;
// - "day:<YYYY-MM-DD>", the counts of a day until the database has them all.
// Each connection carries a copy of its entry in `#peers`, which the runtime
// keeps while the object hibernates.
export class Computer extends DurableObject {
  // The connections that are open: a computer's or a device's state by socket.
  #peers = new Map();
  // The connection that proved the computer's key, or null.
  #computer = null;
  // The devices' connections by the number of their stream.
  #streams = new Map();
  // The phones that wait for the computer's agreement.
  #asked = new Map();
  // The phones whose end of agreement the computer sent and has no answer to.
  #ending = new Set();
  // The changes of vouches that the computer sent, one after the other.
  #changes = Promise.resolve();
  // The count of reads of the database, and the newest one that was applied.
  #reads = 0;
  #applied = 0;
  // Which direction of which stream waits for the rate, the next one first.
  #waiting = new Set();
  #tokens = BURST;
  #filledAt = now();
  #pacing = false;
  // The counts of the current day, and the bytes since they were stored.
  #day = null;
  #unsaved = 0;
  #movedAt = 0;
  #resting = false;
  // When the alarm is set for.
  #wakesAt = Infinity;

  constructor(ctx, env) {
    super(ctx, env);
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair(m.PING, m.PONG));
    for (const socket of ctx.getWebSockets()) {
      const kept = socket.deserializeAttachment();
      if (socket.readyState !== WebSocket.OPEN || kept === null) continue;
      const { credit, ...rest } = kept;
      const peer = { ...rest, socket };
      this.#peers.set(socket, peer);
      if (credit !== undefined) this.#addStream(peer, credit);
      else if (peer.challenge === null) this.#computer = peer;
    }
    // A restart ended the computer's connection without a word.
    if (this.#computer === null) this.#forgetVouches();
    ctx.blockConcurrencyWhile(async () => {
      this.#wakesAt = (await ctx.storage.getAlarm()) ?? Infinity;
    });
  }

  get #name() {
    return this.ctx.id.name;
  }

  // A new connection, whose path says which side opened it. The answer to one
  // that the object refuses is the reason, for the Worker to close it with: the
  // object could not hibernate until the other side had closed too.
  async fetch(request) {
    const { 0: client, 1: socket } = new WebSocketPair();
    const refusal = new URL(request.url).pathname.startsWith("/computer/")
      ? this.#meetComputer(socket)
      : await this.#join(socket);
    if (refusal !== null) return Response.json(refusal);
    return new Response(null, { status: 101, webSocket: client });
  }

  // Take the connection of somebody who says to be the computer. No timer ends
  // one that proves nothing: the object would be awake, and billed, until then.
  #meetComputer(socket) {
    this.#dropLost();
    const challenge = m.newChallenge();
    this.ctx.acceptWebSocket(socket);
    const peer = { socket, seen: now(), challenge: m.hex(challenge), next: 1 };
    this.#peers.set(socket, peer);
    keep(peer);
    socket.send(m.message(m.CHALLENGE, challenge));
    return null;
  }

  // Add a device's stream, whose two directions have `credit`: the bytes that
  // the sender may send now.
  #addStream(peer, [toComputer, toDevice]) {
    peer.toComputer = { peer, credit: toComputer, held: 0 };
    peer.toDevice = { peer, credit: toDevice, held: 0 };
    this.#streams.set(peer.stream, peer);
  }

  // Join a device to the computer. Gives why not, or null.
  async #join(socket) {
    const notHere = { refused: m.NOT_HERE, until: 0 };
    this.#dropLost();
    if (this.#computer === null) return notHere;
    if (!(await this.#refresh())) return { refused: m.RELAY_FAILED, until: 0 };
    const computer = this.#computer;
    if (computer === null || this.#vouches().length === 0) return notHere;
    if (this.#streams.size >= DEVICES) return { refused: m.TOO_MANY_DEVICES, until: 0 };
    if (this.#today().toComputer + this.#today().toDevices >= DAY_BYTES) return dayLimit();

    const peer = { socket, seen: now(), stream: computer.next };
    computer.next += 1;
    this.ctx.acceptWebSocket(socket);
    this.#peers.set(socket, peer);
    this.#addStream(peer, [0, 0]);
    keep(peer);
    keep(computer);
    socket.send(m.message(m.OPENED, [0, 4]));
    computer.socket.send(m.message(m.OPENED, [peer.stream, 4]));

    const today = this.#today();
    today.opened += 1;
    today.mostOpen = Math.max(today.mostOpen, this.#streams.size);
    this.#save();
    this.#rest();
    return null;
  }

  async webSocketMessage(socket, sent) {
    const peer = this.#peers.get(socket);
    // The relay closed the connection while the message was on its way.
    if (peer === undefined) return;
    if (isLate(peer)) return this.#drop(peer, m.TIME_UP);
    peer.seen = now();
    const bytes = typeof sent === "string" ? new Uint8Array(0) : new Uint8Array(sent);
    const fits = peer.stream === undefined
      ? await this.#fromComputer(peer, bytes)
      : this.#fromDevice(peer, bytes);
    if (!fits) this.#drop(peer, m.BROKEN_MESSAGE);
  }

  webSocketClose(socket, code, _reason, clean) {
    socket.close();
    const peer = this.#peers.get(socket);
    if (peer !== undefined) this.#left(peer, clean && code === m.FINISHED);
  }

  webSocketError(socket) {
    const peer = this.#peers.get(socket);
    if (peer !== undefined) this.#left(peer, false);
  }

  // Do what the computer's message says. Gives false when it is no message of a
  // computer, or none that may come now.
  async #fromComputer(peer, bytes) {
    const kind = bytes[0];
    if (peer !== this.#computer) {
      if (kind !== m.PROOF || bytes.length !== 65 || peer.challenge === null) return false;
      await this.#prove(peer, bytes.subarray(1));
      return true;
    }
    if (kind === m.DATA || kind === m.GRANT || kind === m.END_STREAM) {
      if (bytes.length < m.STREAM_HEAD) return false;
      const number = m.view(bytes).getUint32(1);
      if (number === 0 || number >= peer.next) return false;
      const stream = this.#streams.get(number);
      // The stream ended while the message was on its way.
      if (stream === undefined) return true;
      if (kind === m.DATA) return this.#pass(stream, bytes, stream.toDevice);
      if (kind === m.GRANT) return this.#grant(bytes, stream.toComputer);
      if (bytes.length !== m.STREAM_HEAD) return false;
      this.#forget(stream);
      m.close(stream.socket, m.FINISHED);
      return true;
    }
    const lengths = { [m.AGREE]: 129, [m.DISAGREE]: 65, [m.END_AGREEMENT]: 33 };
    if (bytes.length !== lengths[kind]) return false;
    const phone = m.hex(bytes.subarray(1, 33));
    if (kind === m.END_AGREEMENT) {
      this.#endAgreement(phone);
      return true;
    }
    // An answer to a question that is over has no effect.
    const challenge = m.hex(bytes.subarray(33, 65));
    if (this.#asked.get(phone)?.challenge !== challenge) return true;
    if (kind === m.AGREE) this.#agree(phone, bytes.subarray(65));
    else this.#answer(phone, { refused: m.COMPUTER_DISAGREED, until: 0 });
    return true;
  }

  #fromDevice(peer, bytes) {
    if (bytes.length < m.STREAM_HEAD || m.view(bytes).getUint32(1) !== 0) return false;
    if (bytes[0] === m.DATA) return this.#pass(peer, bytes, peer.toComputer);
    if (bytes[0] === m.GRANT) return this.#grant(bytes, peer.toDevice);
    return false;
  }

  // The computer's connection answers the challenge.
  async #prove(peer, signature) {
    const { challenge } = peer;
    peer.challenge = null;
    const relay = this.env.RELAY_NAME;
    const computer = this.#name;
    const proof = { check: "computer", computer, relay, challenge, signature: m.hex(signature) };
    if (check(proof).refused !== undefined) return this.#drop(peer, m.WRONG_PROOF);
    let read;
    do {
      read = await this.#read();
      if (!this.#peers.has(peer.socket)) return;
      // Another read began later and ended before this one.
    } while (read !== null && read.read < this.#applied);
    if (read === null) return this.#drop(peer, m.RELAY_FAILED);
    if (read.blocked) return this.#drop(peer, m.BLOCKED);
    if (this.#computer !== null) this.#drop(this.#computer, m.REPLACED);
    this.#computer = peer;
    keep(peer);
    this.#apply(read, true);
  }

  // Send the message `bytes` on, a stream's bytes in the direction `way`.
  #pass(stream, bytes, way) {
    const count = bytes.length - m.STREAM_HEAD;
    if (count < 1 || count > MOST_DATA || count > way.credit) return false;
    way.credit -= count;
    keep(stream);
    const toDevice = way === stream.toDevice;
    m.view(bytes).setUint32(1, toDevice ? 0 : stream.stream);
    (toDevice ? stream : this.#computer).socket.send(bytes);

    const today = this.#today();
    today[toDevice ? "toDevices" : "toComputer"] += count;
    this.#unsaved += count;
    if (this.#unsaved >= SAVED_BYTES) this.#save();
    this.#rest();
    if (today.toDevices + today.toComputer >= DAY_BYTES) {
      this.#save();
      const { refused, until } = dayLimit();
      this.#endAll(refused, refused, until);
    }
    return true;
  }

  // The receiver of the direction `way` has room for more bytes. The sender
  // hears of it when the computer's rate allows them.
  #grant(bytes, way) {
    if (bytes.length !== m.STREAM_HEAD + 4) return false;
    const count = m.view(bytes).getUint32(m.STREAM_HEAD);
    if (count === 0 || way.credit + way.held + count > MOST_CREDIT) return false;
    way.held += count;
    this.#waiting.add(way);
    this.#release();
    return true;
  }

  // Pass on the grants that wait, a part of each in turn, while the rate allows
  // more bytes.
  #release() {
    const time = now();
    this.#tokens = Math.min(BURST, this.#tokens + ((time - this.#filledAt) * RATE) / SECOND);
    this.#filledAt = time;
    const given = new Map();
    for (const way of this.#waiting) {
      if (this.#tokens <= 0) break;
      const count = Math.min(way.held, MOST_DATA);
      way.held -= count;
      way.credit += count;
      this.#tokens -= count;
      given.set(way, (given.get(way) ?? 0) + count);
      // A set gives what is added again at its end.
      this.#waiting.delete(way);
      if (way.held > 0) this.#waiting.add(way);
    }
    for (const [way, count] of given) {
      const { peer } = way;
      keep(peer);
      const toDevice = way === peer.toDevice;
      const [sender, number] = toDevice ? [this.#computer, peer.stream] : [peer, 0];
      sender.socket.send(m.message(m.GRANT, [number, 4], [count, 4]));
    }
    if (this.#waiting.size > 0 && !this.#pacing) {
      this.#pacing = true;
      after(this.ctx, Math.ceil(((1 - this.#tokens) * SECOND) / RATE), () => {
        this.#pacing = false;
        this.#release();
      });
    }
  }

  // End a stream. The device hears `toDevice`, and the computer `toComputer`.
  #end(stream, toDevice, toComputer = toDevice, until = 0) {
    this.#forget(stream);
    m.close(stream.socket, toDevice, until);
    this.#computer?.socket.send(
      m.message(m.ENDED, [stream.stream, 4], [toComputer, 2], [until, 8]),
    );
  }

  #endAll(toDevice, toComputer, until = 0) {
    for (const stream of [...this.#streams.values()]) {
      this.#end(stream, toDevice, toComputer, until);
    }
  }

  // Close a connection for the reason `code`.
  #drop(peer, code) {
    if (peer.stream !== undefined) return this.#end(peer, code);
    m.close(peer.socket, code);
    this.#computerLeft(peer, code === m.REPLACED ? m.REPLACED : m.NOT_HERE);
  }

  // The other side closed its connection, or lost it.
  #left(peer, finished) {
    if (peer.stream === undefined) return this.#computerLeft(peer, m.NOT_HERE);
    this.#forget(peer);
    const code = finished ? m.FINISHED : m.DEVICE_LOST;
    this.#computer?.socket.send(m.message(m.ENDED, [peer.stream, 4], [code, 2], [0, 8]));
  }

  #computerLeft(peer, toDevices) {
    this.#forget(peer);
    if (peer !== this.#computer) return;
    this.#computer = null;
    this.#endAll(toDevices, toDevices);
    for (const phone of [...this.#asked.keys()]) {
      this.#answer(phone, { refused: m.COMPUTER_NOT_CONNECTED, until: 0 });
    }
    this.#forgetVouches();
  }

  #forget(peer) {
    this.#peers.delete(peer.socket);
    if (peer.stream === undefined) return;
    this.#streams.delete(peer.stream);
    this.#waiting.delete(peer.toDevice);
    this.#waiting.delete(peer.toComputer);
  }

  // Take the connections as lost that sent neither a message nor a ping for a
  // while, and close those that proved no key in their time.
  #dropLost() {
    for (const peer of [...this.#peers.values()]) {
      const seen = Math.max(peer.seen, answeredAt(this.ctx, peer.socket) ?? 0);
      if (now() - seen < SILENCE && !isLate(peer)) continue;
      // The computer's end took this one along.
      if (!this.#peers.has(peer.socket)) continue;
      m.close(peer.socket, m.TIME_UP);
      this.#left(peer, false);
    }
  }

  #vouches() {
    return this.ctx.storage.kv.get(VOUCHES_KEY) ?? [];
  }

  #forgetVouches() {
    if (this.#vouches().length > 0) this.ctx.storage.kv.delete(VOUCHES_KEY);
  }

  // What the database says of the computer now, or null when the read fails.
  async #read() {
    this.#reads += 1;
    const read = this.#reads;
    try {
      return { read, ...(await database.computer(this.env.DB, this.#name, database.seconds())) };
    } catch (error) {
      console.error("reading the computer's vouches failed", error);
      return null;
    }
  }

  // Take what the database says. `first` is the read of a computer that has
  // just connected.
  #apply({ read, vouches, blocked, change }, first = false) {
    // A read that began later ended before this one, and may be the older of the
    // two. The change stays in the list, and the job has the object read again.
    if (read < this.#applied) return;
    this.#applied = read;
    if (change !== null) {
      this.ctx.waitUntil(database.told(this.env.DB, this.#name, change));
    }
    if (this.#computer === null) return;
    if (blocked) return this.#drop(this.#computer, m.BLOCKED);
    const known = this.#vouches();
    if (!first && JSON.stringify(known) === JSON.stringify(vouches)) return;
    if (vouches.length > 0) this.ctx.storage.kv.put(VOUCHES_KEY, vouches);
    else this.#forgetVouches();
    this.#computer.socket.send(
      m.message(m.VOUCHES, ...vouches.flatMap(({ phone, ends }) => [m.unhex(phone), [ends, 8]])),
    );
    if (vouches.length === 0) this.#endAll(m.NOT_HERE, m.LAST_VOUCH_ENDED);
    else this.#wakeBy(this.#firstEnd());
  }

  // Read the computer's vouches and block again. Gives whether that worked.
  async #refresh() {
    const read = await this.#read();
    if (read !== null) this.#apply(read);
    return read !== null;
  }

  // The Worker calls this after a change of the computer's vouches or block.
  async tell() {
    if (!(await this.#refresh())) throw new Error("the object did not read the change");
  }

  // The Worker asks for the computer's agreement to `phone`, and the row that
  // follows. The answer has `ends`, or `refused` and `until`.
  async ask(phone) {
    this.#dropLost();
    if (this.#computer === null) return { refused: m.COMPUTER_NOT_CONNECTED, until: 0 };
    let asked = this.#asked.get(phone);
    if (asked === undefined) {
      const challenge = m.newChallenge();
      asked = { ...Promise.withResolvers(), challenge: m.hex(challenge) };
      asked.stopWaiting = after(this.ctx, AGREEMENT_TIME, () =>
        this.#answer(phone, { refused: m.COMPUTER_SILENT, until: 0 }),
      );
      this.#asked.set(phone, asked);
      this.#computer.socket.send(m.message(m.AGREEMENT_ASKED, m.unhex(phone), challenge));
    }
    return asked.promise;
  }

  // Answer the phone that waits for the computer, if it still does.
  #answer(phone, answer) {
    const asked = this.#asked.get(phone);
    asked?.stopWaiting();
    this.#asked.delete(phone);
    asked?.resolve(answer);
  }

  #agree(phone, signature) {
    const asked = this.#asked.get(phone);
    const agreement = {
      check: "agreement",
      computer: this.#name,
      relay: this.env.RELAY_NAME,
      challenge: asked.challenge,
      phone,
      signature: m.hex(signature),
    };
    if (check(agreement).refused !== undefined) return this.#drop(this.#computer, m.WRONG_PROOF);
    asked.stopWaiting();
    this.#asked.delete(phone);
    // An end that the computer sends after this agreement is a new one.
    this.#ending.delete(phone);
    this.#change(async () => {
      try {
        const answer = await database.vouch(this.env.DB, phone, this.#name, database.seconds());
        if (answer.ends !== undefined) await this.#refresh();
        asked.resolve(answer);
      } catch (error) {
        console.error("writing a vouch failed", error);
        asked.resolve({ refused: m.RELAY_FAILED, until: 0 });
      }
    });
  }

  #endAgreement(phone) {
    this.#answer(phone, { refused: m.COMPUTER_DISAGREED, until: 0 });
    // A repeat gets the answer of the one that is under way.
    if (this.#ending.has(phone)) return;
    this.#ending.add(phone);
    this.#change(async () => {
      let ended = m.AGREEMENT_ENDED;
      try {
        await database.endAgreement(this.env.DB, phone, this.#name, database.seconds());
        await this.tell();
      } catch (error) {
        console.error("ending an agreement failed", error);
        ended = m.AGREEMENT_NOT_ENDED;
      }
      this.#ending.delete(phone);
      this.#computer?.socket.send(m.message(ended, m.unhex(phone)));
    });
  }

  // Do `change` after the changes before it, so that an agreement and its end
  // reach the database in the order in which the computer sent them.
  #change(change) {
    this.#changes = this.#changes.then(change);
    this.ctx.waitUntil(this.#changes);
  }

  // The counts of the current day. A connection that stayed open from the day
  // before counts as open.
  #today() {
    const day = dayOf(now());
    if (this.#day?.day !== day) {
      if (this.#unsaved > 0) this.#save();
      this.#day = this.ctx.storage.kv.get(DAY_KEY + day) ?? {
        day,
        mostOpen: this.#streams.size,
        opened: 0,
        toComputer: 0,
        toDevices: 0,
        reported: 0,
      };
    }
    return this.#day;
  }

  #save() {
    this.ctx.storage.kv.put(DAY_KEY + this.#day.day, this.#day);
    this.#unsaved = 0;
  }

  // Bytes moved, or a device joined. Once the connections rest for a second,
  // store the counts and have the alarm look whether they are still alive. The
  // timer that runs until then keeps the object from hibernating.
  #rest() {
    this.#movedAt = now();
    if (this.#resting) return;
    this.#resting = true;
    const look = () => {
      const rested = now() - this.#movedAt;
      if (rested < SECOND) return after(this.ctx, SECOND - rested, look);
      this.#resting = false;
      if (this.#unsaved > 0) this.#save();
      this.#wakeBy(now() + SILENCE);
    };
    after(this.ctx, SECOND, look);
  }

  // Have the alarm run at `time`, or before. The runtime holds back what the
  // object sends until it has stored the alarm.
  #wakeBy(time) {
    if (this.#wakesAt <= time) return;
    this.#wakesAt = time;
    this.ctx.storage.setAlarm(time);
  }

  // When the first of the vouches ends.
  #firstEnd() {
    return Math.min(...this.#vouches().map(({ ends }) => ends * SECOND));
  }

  // The object's one alarm: drops lost connections, reads the vouches again
  // when one has ended, writes the counts to the database, and sets the next.
  async alarm() {
    this.#wakesAt = Infinity;
    this.#dropLost();
    const wakes = [];
    if (this.#firstEnd() <= now() && !(await this.#refresh())) {
      if (this.#vouches().every(({ ends }) => ends * SECOND <= now())) {
        this.#endAll(m.RELAY_FAILED, m.RELAY_FAILED);
      }
      wakes.push(now() + MINUTE);
    }
    if (this.#firstEnd() > now()) wakes.push(this.#firstEnd());
    if (!(await this.#report())) wakes.push(now() + MINUTE);
    if (this.#streams.size > 0) wakes.push(now() + HOUR);
    const days = [...this.ctx.storage.kv.list({ prefix: DAY_KEY })];
    if (days.length > 0) wakes.push(endOfDay());
    const next = Math.min(...wakes);
    if (next !== Infinity) this.#wakeBy(next);
    else if (this.#computer === null) await this.ctx.storage.deleteAll();
  }

  // Write the counts that the database lacks. Gives whether it has them all.
  async #report() {
    if (this.#unsaved > 0) this.#save();
    const { kv } = this.ctx.storage;
    const sum = ({ opened, toComputer, toDevices }) => opened + toComputer + toDevices;
    const days = [...kv.list({ prefix: DAY_KEY })].map(([key, day]) => ({ key, day }));
    const missing = days.filter(({ day }) => sum(day) !== day.reported);
    if (missing.length > 0) {
      try {
        await database.report(
          this.env.DB,
          this.#name,
          missing.map(({ day }) => day),
        );
      } catch (error) {
        console.error("writing the computer's counts failed", error);
        return false;
      }
    }
    for (const { key, day } of days) {
      if (day.day !== dayOf(now())) {
        kv.delete(key);
      } else if (sum(day) !== day.reported) {
        // The object may have counted more in the meantime.
        this.#today().reported = sum(day);
        this.#save();
      }
    }
    return true;
  }
}

// Whether a connection should have proved its key by now. The proof is its first
// message, so nothing was seen of it since the challenge.
const isLate = ({ challenge, seen }) =>
  typeof challenge === "string" && now() - seen >= PROOF_TIME;

// Store what a connection needs after the object hibernated. No grant waits
// then: the timer that would pass it on keeps the object from hibernating.
function keep(peer) {
  const { socket, seen, challenge, next, stream, toComputer, toDevice } = peer;
  socket.serializeAttachment(
    stream === undefined
      ? { seen, challenge, next }
      : { seen, stream, credit: [toComputer.credit, toDevice.credit] },
  );
}

const endOfDay = () => (Math.floor(now() / DAY) + 1) * DAY;

const dayLimit = () => ({ refused: m.DAY_LIMIT, until: endOfDay() / SECOND });
