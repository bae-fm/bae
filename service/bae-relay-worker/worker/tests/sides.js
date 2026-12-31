// The three kinds of caller of the relay, as other programs write them from
// spec/bae.md §12: they build and read each message themselves.
import relay, { Computer as Relayed } from "../worker.js";
import * as m from "../messages.js";
import { runTimers, world } from "./outside.js";
import { join, sha256 } from "./vendors.js";

export const NAME = "relay.test";

const utf8 = (text) => new TextEncoder().encode(text);

// The database, whose statements fail as a test says.
function failing(db) {
  const lost = new WeakSet();
  return {
    prepare(sql) {
      if (world.failing?.test(sql)) throw new Error("the test has D1 fail");
      const statement = db.prepare(sql);
      if (!world.lost?.test(sql)) return statement;
      return {
        bind(...values) {
          const bound = statement.bind(...values);
          lost.add(bound);
          return bound;
        },
      };
    },
    async batch(statements) {
      const { before } = world;
      world.before = null;
      await before?.();
      const answer = await db.batch(statements);
      const { holding } = world;
      world.holding = null;
      await holding?.();
      if (statements.some((statement) => lost.has(statement))) {
        throw new Error("the test has D1's answer lost");
      }
      return answer;
    },
  };
}

// A limit of connections for each address, whose answer a test gives.
const limit = (name) => ({
  async limit({ key }) {
    world.counted.push([name, key]);
    return { success: world.over !== name };
  },
});

const outsideOf = (env) => ({
  ...env,
  DB: failing(env.DB),
  CONNECTIONS: limit("connections"),
  ENROLLMENTS: limit("enrollments"),
});

// The object as production runs it, with a way for a test to run its timers and
// its alarm.
export class Computer extends Relayed {
  constructor(ctx, env) {
    super(ctx, outsideOf(env));
  }

  async wake() {
    runTimers((owner) => owner === this.ctx);
    const set = await this.ctx.storage.getAlarm();
    if (set === null || set > world.time) return;
    await this.ctx.storage.deleteAlarm();
    await this.alarm();
  }

  // Read a change while the first read of a computer that connects is under way.
  readTwice() {
    world.holding = () => this.tell();
  }

  // Read the rows, which change after another read that began later is done.
  readBefore(computer) {
    world.before = async () => {
      await this.tell();
      await block({ id: computer });
    };
    return this.tell();
  }

  // Have the object count `bytes` of a day that has yet to begin.
  used(day, bytes) {
    const counts = { day, mostOpen: 0, opened: 0, toComputer: bytes, toDevices: 0, reported: 0 };
    this.ctx.storage.kv.put(`day:${day}`, counts);
  }

  // What the object stores.
  async stored() {
    const kept = [...this.ctx.storage.kv.list()].map(([key]) => key);
    return (await this.ctx.storage.getAlarm()) === null ? kept : [...kept, "alarm"];
  }
}

let env;
export const setEnvironment = (given) => {
  env = given;
};
export const settings = (changed) => {
  env = { ...env, ...changed };
};
export const database = () => env.DB;
// The owner's statements, which the tests' settings contain.
export const statements = () => env;
export const block = ({ id }) =>
  env.DB.prepare(env.BLOCK).bind(id, world.time / 1000).run();
export const object = (computer) => env.COMPUTERS.getByName(computer.id);
export const storedOf = (computer) => object(computer).stored();

// Run one of the Worker's two scheduled jobs.
export const eachMinute = () => relay.scheduled({ cron: "* * * * *" }, outsideOf(env));
export const eachSixHours = () => relay.scheduled({ cron: "17 */6 * * *" }, outsideOf(env));

const awake = new Set();

// Let `ms` pass: run the timers and the alarms that are due by then.
export async function advance(ms) {
  world.time += ms;
  runTimers((owner) => owner instanceof WebSocket);
  for (const computer of awake) await object(computer).wake();
}

let addresses = 0;
// An address of the internet that no other test uses.
export const newAddress = () => {
  addresses += 1;
  return `10.0.${addresses >> 8}.${addresses & 255}`;
};

const bytes = (value, length) => {
  const all = new Uint8Array(8);
  new DataView(all.buffer).setBigUint64(0, BigInt(value));
  return all.slice(8 - length);
};

export const signedBytes = (label, name, ...fields) =>
  join(utf8(label), new Uint8Array([0, name.length]), utf8(name), ...fields);

// Read a message of the relay.
function parse(data) {
  if (typeof data === "string") return { is: data };
  const all = new Uint8Array(data);
  const view = new DataView(data);
  const u64 = (at) => Number(view.getBigUint64(at));
  const phone = () => all.slice(1, 33).toHex();
  switch (all[0]) {
    case 1:
      return { is: "challenge", challenge: all.slice(1) };
    case 2: {
      const vouches = [];
      for (let at = 1; at < all.length; at += 40) {
        vouches.push({ phone: all.slice(at, at + 32).toHex(), ends: u64(at + 32) });
      }
      return { is: "vouches", vouches };
    }
    case 3:
      return { is: "asked", phone: phone(), challenge: all.slice(33) };
    case 4:
      return { is: "agreement ended", phone: phone() };
    case 5:
      return { is: "opened", stream: view.getUint32(1) };
    case 6:
      return { is: "ended", stream: view.getUint32(1), code: view.getUint16(5), until: u64(7) };
    case 7:
      return { is: "refused", code: view.getUint16(1), until: u64(3) };
    case 8:
      return { is: "enrolled" };
    case 9:
      return { is: "vouched", ends: u64(1) };
    case 10:
      return { is: "agreement not ended", phone: phone() };
    case 16:
      return { is: "data", stream: view.getUint32(1), bytes: all.slice(5) };
    case 17:
      return { is: "grant", stream: view.getUint32(1), count: view.getUint32(5) };
    default:
      throw new Error(`the relay sent a message of kind ${all[0]}`);
  }
}

const connections = new Set();

// Close the connections that a test left open.
export function closeAll() {
  for (const { socket } of connections) {
    if (socket.readyState === WebSocket.OPEN) socket.close();
  }
  connections.clear();
  awake.clear();
}

// A connection to the relay, whose messages a test takes in their order.
export class Connection {
  #came = [];
  #waits = [];

  static async open(path, address = newAddress()) {
    const headers = { Upgrade: "websocket", "CF-Connecting-IP": address };
    const request = new Request(`https://${NAME}${path}`, { headers });
    const response = await relay.fetch(request, outsideOf(env));
    return new this(response.webSocket);
  }

  constructor(socket) {
    this.socket = socket;
    connections.add(this);
    socket.binaryType = "arraybuffer";
    socket.addEventListener("message", ({ data }) => this.#arrive(parse(data)));
    socket.addEventListener("close", ({ code, reason }) =>
      this.#arrive({ is: "closed", code, reason }),
    );
    socket.accept();
  }

  #arrive(message) {
    const wait = this.#waits.shift();
    if (wait === undefined) this.#came.push(message);
    else wait(message);
  }

  // The next message, which has to be one of the kind `is` if that is given.
  async next(is) {
    const message = this.#came.shift() ?? (await this.#wait(is ?? "message"));
    if (is !== undefined && message.is !== is) {
      throw new Error(`instead of "${is}" came ${JSON.stringify(message)}`);
    }
    return message;
  }

  #wait(is) {
    const { promise, resolve, reject } = Promise.withResolvers();
    this.#waits.push(resolve);
    const timer = setTimeout(() => reject(new Error(`no "${is}" came`)), 5000);
    return promise.finally(() => clearTimeout(timer));
  }

  // The code that the relay closes with next.
  async closed() {
    return (await this.next("closed")).code;
  }

  // The messages that have come, once the relay has done what was sent before.
  async rest() {
    this.socket.send(m.PING);
    const messages = [];
    for (;;) {
      const message = this.#came.shift() ?? (await this.#wait(m.PONG));
      if (message.is === m.PONG) return messages;
      messages.push(message);
    }
  }

  send(kind, ...fields) {
    this.socket.send(join(new Uint8Array([kind]), ...fields));
  }

  data(stream, sent) {
    this.send(m.DATA, bytes(stream, 4), typeof sent === "string" ? utf8(sent) : sent);
  }

  grant(stream, count) {
    this.send(m.GRANT, bytes(stream, 4), bytes(count, 4));
  }

  endStream(stream) {
    this.send(m.END_STREAM, bytes(stream, 4));
  }

  close() {
    this.socket.close(1000, "finished");
  }
}

// A computer that keeps a library: its key.
export async function newComputer() {
  const key = await crypto.subtle.generateKey("Ed25519", true, ["sign", "verify"]);
  const id = new Uint8Array(await crypto.subtle.exportKey("raw", key.publicKey)).toHex();
  const sign = async (label, name, ...fields) =>
    new Uint8Array(
      await crypto.subtle.sign("Ed25519", key.privateKey, signedBytes(label, name, ...fields)),
    );
  const computer = { id, sign };
  awake.add(computer);
  return computer;
}

// Connect `computer` and prove its key. The relay's first answer is in
// `vouches`.
export async function connectComputer(computer) {
  const connection = await Connection.open(`/computer/${computer.id}`);
  const { challenge } = await connection.next("challenge");
  connection.send(m.PROOF, await computer.sign("bae relay computer", NAME, challenge));
  connection.vouches = (await connection.next("vouches")).vouches;
  return connection;
}

// The fields of the message with which `computer` agrees to what the relay asked.
export async function agreementTo(computer, { phone, challenge }) {
  const id = Uint8Array.fromHex(phone);
  return join(id, challenge, await computer.sign("bae relay agreement", NAME, challenge, id));
}

export const connectDevice = (computer, address) =>
  Connection.open(`/device/${computer.id}`, address);

// Connect a device, and give both sides' ends of its stream.
export async function joinDevice(computer, connection) {
  const device = await connectDevice(computer);
  await device.next("opened");
  const { stream } = await connection.next("opened");
  return { device, stream };
}

// Enroll the key of `phone`, and give the relay's answer.
export async function enroll(phone, name = NAME) {
  const connection = await Connection.open("/enroll");
  const { challenge } = await connection.next("challenge");
  const statement = await sha256(signedBytes("bae relay enrollment", name, challenge));
  return attested(connection, phone, await phone.attest(statement));
}

export async function attested(connection, phone, attestation) {
  connection.send(m.ENROLL, new Uint8Array([phone.platform]), attestation);
  const answer = await connection.next();
  const code = await connection.closed();
  if (code !== m.FINISHED) throw new Error(`the relay closed with ${code}`);
  return answer;
}

// The connection of an enrolled phone.
export class PhoneConnection {
  static async open(phone) {
    const connection = await Connection.open(`/phone/${phone.id}`);
    const { challenge } = await connection.next("challenge");
    return new this(phone, connection, challenge);
  }

  constructor(phone, connection, challenge) {
    this.phone = phone;
    this.connection = connection;
    this.challenge = challenge;
  }

  // Ask for `kind` of `computer`, with a signature over a request for `signed`.
  async ask(kind, computer, signed = computer) {
    const request = (of) => join(new Uint8Array([kind]), Uint8Array.fromHex(of.id));
    const signature = await this.phone.sign(
      signedBytes("bae relay request", NAME, this.challenge, request(signed)),
    );
    this.connection.socket.send(join(request(computer), signature));
    const answer = await this.connection.next();
    this.challenge = (await this.connection.next("challenge")).challenge;
    return answer;
  }
}

// What the relay answers to one request of `phone`.
export async function ask(phone, kind, computer, signed = computer) {
  const session = await PhoneConnection.open(phone);
  const answer = await session.ask(kind, computer, signed);
  session.connection.close();
  return answer;
}

// Have `phone` vouch for `computer`, which agrees over its `connection`. Gives
// the relay's answer to the phone.
export async function vouch(phone, computer, connection) {
  const answer = ask(phone, m.VOUCH, computer);
  const asked = await connection.next("asked");
  connection.send(m.AGREE, await agreementTo(computer, asked));
  const given = await answer;
  if (given.is === "vouched") connection.vouches = (await connection.next("vouches")).vouches;
  return given;
}

// A connected computer that an enrolled phone vouches for.
export async function household(phone) {
  const computer = await newComputer();
  const connection = await connectComputer(computer);
  await vouch(phone, computer, connection);
  return { computer, connection };
}

export async function enrolled(phone) {
  const made = await phone;
  const { is } = await enroll(made);
  if (is !== "enrolled") throw new Error("the phone did not enroll");
  return made;
}
