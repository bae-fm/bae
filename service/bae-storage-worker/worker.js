// bae's storage service (spec/bae.md §10.2): the Cloudflare Worker that devices
// ask, and the Durable Object that each library has. The rules are coven's, in
// the WebAssembly module that bae-storage-worker builds, which states the calls
// between it and this file. This file keeps the library's records and sends the
// module's requests to the storage supplier.
//
// The service keeps no record of who asked for what: of a failure of its own it
// keeps the failure's text alone. Cloudflare's logs of a Worker record each
// request's address and headers, so they are off (wrangler.json).
import { DurableObject } from "cloudflare:workers";
import module from "./bae_storage_worker.wasm";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

// The most characters kept of a failure's text. Cloudflare refuses a data point
// with more than 16 KB of text.
const MOST_KEPT = 2000;

// Keep what failed in the service. The module calls this too, and an exception
// would end the module's run, so a failure to keep the text goes to the console.
function keep(env, fault) {
  const text = fault.slice(0, MOST_KEPT);
  console.error(text);
  try {
    env.FAULTS.writeDataPoint({ blobs: [text] });
  } catch (error) {
    console.error(described(error));
  }
}

// A failure's text without the links in it, which have signatures.
function described(error) {
  return String(error).replaceAll(/https?:\S+/g, "(a link)");
}

// Lists of byte strings, each after its length in 4 bytes, little end first.
function joined(pieces) {
  const length = pieces.reduce((sum, piece) => sum + 4 + piece.length, 0);
  const bytes = new Uint8Array(length);
  const view = new DataView(bytes.buffer);
  let at = 0;
  for (const piece of pieces) {
    view.setUint32(at, piece.length, true);
    bytes.set(piece, at + 4);
    at += 4 + piece.length;
  }
  return bytes;
}

class Pieces {
  constructor(bytes) {
    this.bytes = bytes;
    this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
    this.at = 0;
  }

  get left() {
    return this.at < this.bytes.length;
  }

  byte() {
    this.at += 1;
    return this.bytes[this.at - 1];
  }

  // A copy: the module's memory is used again once its call returns.
  piece() {
    const start = this.at + 4;
    this.at = start + this.view.getUint32(this.at, true);
    return this.bytes.slice(start, this.at);
  }

  text() {
    return decoder.decode(this.piece());
  }
}

// What a function that the module imports returns.
const DONE = 1;
const NOTHING = 0;
const FAILED = -1;

// An instance of the module, with one library open.
class Instance {
  constructor(storage, env, store) {
    this.trapped = false;
    const records = storage.kv;
    const did = (work) => {
      try {
        return work() ? DONE : NOTHING;
      } catch (error) {
        this.write(encoder.encode(described(error)));
        return FAILED;
      }
    };
    const imports = {
      bae_now: () => Date.now(),
      bae_random: (at, length) => {
        crypto.getRandomValues(this.memory(at, length));
      },
      bae_read: (at, length) =>
        did(() => {
          const record = records.get(decoder.decode(this.memory(at, length)));
          if (record === undefined) {
            return false;
          }
          this.write(record);
          return true;
        }),
      bae_list: (at, length, limit) =>
        did(() => {
          const asked = new Pieces(this.memory(at, length));
          const options = { prefix: asked.text() };
          if (limit !== 0) {
            options.limit = limit;
          }
          if (asked.left) {
            options.startAfter = asked.text();
          }
          const listed = [];
          for (const [key, record] of records.list(options)) {
            listed.push(encoder.encode(key), record);
          }
          this.write(joined(listed));
          return true;
        }),
      bae_commit: (at, length) =>
        did(() => {
          const changes = new Pieces(this.memory(at, length));
          storage.transactionSync(() => {
            while (changes.left) {
              const key = changes.text();
              if (changes.byte() === 1) {
                records.put(key, changes.piece());
              } else {
                records.delete(key);
              }
            }
          });
          return true;
        }),
      bae_tidy_at: (time) =>
        did(() => {
          // Cloudflare makes it last together with the changes before it.
          storage.setAlarm(time);
          return true;
        }),
      bae_failed: (at, length) => keep(env, decoder.decode(this.memory(at, length))),
    };
    this.exports = new WebAssembly.Instance(module, { env: imports }).exports;
    const bucket = (stated) => (stated === undefined ? null : JSON.parse(stated));
    this.write(
      encoder.encode(
        JSON.stringify({
          store,
          address: env.ADDRESS,
          permit_key: env.PERMIT_KEY,
          europe: bucket(env.BUCKET_EUROPE),
          united_states: bucket(env.BUCKET_UNITED_STATES),
        }),
      ),
    );
    this.call("bae_open");
  }

  memory(at, length) {
    return new Uint8Array(this.exports.memory.buffer, at, length);
  }

  write(bytes) {
    const at = this.exports.bae_input(bytes.length);
    this.memory(at, bytes.length).set(bytes);
  }

  // Where the module panicked, or nothing when the trap left no such text.
  panicked() {
    try {
      const at = this.exports.bae_panic();
      return decoder.decode(this.memory(at, this.exports.bae_output_length()));
    } catch {
      return "";
    }
  }

  // Call into the module. A trap leaves its memory unusable.
  call(name, ...args) {
    if (this.trapped) {
      throw new Error("the module trapped");
    }
    try {
      return this.exports[name](...args);
    } catch (error) {
      this.trapped = true;
      throw new Error(`${error} ${this.panicked()}`);
    }
  }

  // The output at `at`.
  output(at) {
    const output = this.memory(at, this.call("bae_output_length"));
    const json = new DataView(output.buffer, at, 4).getUint32(0, true);
    return {
      ...JSON.parse(decoder.decode(output.subarray(4, 4 + json))),
      // A copy: the module's memory is used again for the next request.
      body: output.slice(4 + json),
    };
  }

  // Run to the end what the module began with `input`.
  async run(input, name, ...args) {
    this.write(input);
    let { send, done, body } = this.output(this.call(name, ...args));
    while (done === undefined) {
      const [succeeded, answer] = await supplier(send, body).then(
        (response) => [1, response],
        (error) => [0, encoder.encode(described(error))],
      );
      this.write(answer);
      ({ send, done, body } = this.output(this.call("bae_go_on", send.run, succeeded)));
    }
    return { succeeded: done.succeeded, body };
  }
}

// The supplier's response to a request of the module.
async function supplier({ method, url }, body) {
  const response = await fetch(url, { method, body: body.length === 0 ? undefined : body });
  const head = encoder.encode(
    JSON.stringify({ status: response.status, headers: [...response.headers] }),
  );
  const bytes = new Uint8Array(await response.arrayBuffer());
  const whole = new Uint8Array(4 + head.length + bytes.length);
  new DataView(whole.buffer).setUint32(0, head.length, true);
  whole.set(head, 4);
  whole.set(bytes, 4 + head.length);
  return whole;
}

const AN_HOUR = 60 * 60 * 1000;

// One library: its records, and the one place where its requests go in order.
export class StoredLibrary extends DurableObject {
  instance = null;

  // The module's instance, which a trap replaces.
  opened() {
    if (this.instance === null || this.instance.trapped) {
      this.instance = new Instance(this.ctx.storage, this.env, this.ctx.id.name);
    }
    return this.instance;
  }

  async answer(inEurope, body) {
    return (await this.opened().run(body, "bae_answer", inEurope ? 1 : 0)).body;
  }

  // Remove from the supplier what the library no longer has there. After a
  // failure the same work runs again in an hour: Cloudflare runs an alarm that
  // throws a few times more and then drops it.
  async alarm() {
    if (!(await this.tidied())) {
      await this.ctx.storage.setAlarm(Date.now() + AN_HOUR);
    }
  }

  // Whether the work is done. The module keeps what fails in it, and this keeps
  // a trap.
  async tidied() {
    try {
      return (await this.opened().run(new Uint8Array(), "bae_tidy")).succeeded;
    } catch (error) {
      keep(this.env, described(error));
      return false;
    }
  }
}

const LIBRARY = /^\/stores\/([0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})$/;

// More bytes than a request of the protocol has. The rules know its limit.
const TOO_LONG = 200_000;

function refused(status, headers) {
  return new Response(null, { status, headers });
}

async function respond(env, request) {
  const library = LIBRARY.exec(new URL(request.url).pathname);
  if (library === null) {
    return refused(404);
  }
  if (request.method !== "POST") {
    return refused(405, { allow: "POST" });
  }
  const length = request.headers.get("content-length");
  if (length === null) {
    return refused(411);
  }
  if (Number(length) > TOO_LONG) {
    return refused(413);
  }
  const body = new Uint8Array(await request.arrayBuffer());
  const answered = await env.LIBRARIES.getByName(library[1]).answer(
    request.cf?.continent === "EU",
    body,
  );
  return new Response(answered, {
    headers: { "content-type": "application/octet-stream", "cache-control": "no-store" },
  });
}

export default {
  fetch(request, env, ctx) {
    const response = respond(env, request).catch((error) => {
      keep(env, described(error));
      return refused(500);
    });
    // Cloudflare stops a request's work when its client leaves, which would
    // leave the request in the module's memory: the work runs to its end.
    ctx.waitUntil(response);
    return response;
  },
};
