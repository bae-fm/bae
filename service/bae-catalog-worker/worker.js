// The catalog service's Worker. The lookup code is the WebAssembly module that
// bae-catalog-worker builds, which states the calls between it and this file.
// This file reads the storage buckets, counts requests against the limit and
// answers.
//
// The service keeps no record of who asked for what: of a failure of its own it
// keeps the failure's text alone. Cloudflare's logs of a Worker record each
// request's address and headers, so they are off (wrangler.json).
import module from "./bae_catalog_worker.wasm";

// The module's instance, which keeps each catalog's indexes and the blocks read
// lately. A trap leaves an instance's memory unusable, so the next request
// starts a new one.
let current = null;

function instance() {
  if (current === null) {
    current = { exports: new WebAssembly.Instance(module, {}).exports, trapped: false };
  }
  return current;
}

// Make no further request use this instance, and fail the ones it has.
function drop(used) {
  used.trapped = true;
  if (current === used) {
    current = null;
  }
}

// Where the module panicked, or nothing when the trap left no such text.
function panicked(used) {
  try {
    const at = used.exports.bae_panic();
    const length = used.exports.bae_output_length();
    return decoder.decode(new Uint8Array(used.exports.memory.buffer, at, length));
  } catch {
    return "";
  }
}

// Call into the module, and drop an instance that traps.
function call(used, name, ...args) {
  if (used.trapped) {
    throw new Error("the module trapped");
  }
  try {
    return used.exports[name](...args);
  } catch (error) {
    drop(used);
    throw new Error(`${error} ${panicked(used)}`);
  }
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();

function write(used, bytes) {
  const at = call(used, "bae_input", bytes.length);
  new Uint8Array(used.exports.memory.buffer, at, bytes.length).set(bytes);
}

function step(used, id) {
  const at = call(used, "bae_step", id);
  const length = call(used, "bae_output_length");
  const output = new Uint8Array(used.exports.memory.buffer, at, length);
  const json = new DataView(output.buffer, at, 4).getUint32(0, true);
  return {
    ...JSON.parse(decoder.decode(output.subarray(4, 4 + json))),
    // A copy: the module's memory is used again for the next request.
    body: output.slice(4 + json),
  };
}

// The copy of the data near each continent's requests, where one is nearer than
// the primary bucket.
const NEAR = { EU: "weur", AF: "weur", AS: "apac", OC: "apac" };

function bucket(env, name) {
  const bound = name === "primary" ? env.DATA : env[`DATA_${name.toUpperCase()}`];
  if (bound === undefined) {
    throw new Error(`there is no copy named ${name}`);
  }
  return bound;
}

async function perform(env, read) {
  if (read.kind === "limit") {
    // The failure is kept, and Cloudflare's text of it could quote the key,
    // which has the caller's address.
    const key = `${read.catalog}:${read.address}`;
    const { success } = await env.LIMIT.limit({ key }).catch(() => {
      throw new Error("counting the request failed");
    });
    return new Uint8Array([success ? 1 : 0]);
  }
  const range = read.range && { offset: read.range[0], length: read.range[1] };
  const object = await bucket(env, read.bucket).get(read.key, range ? { range } : {});
  if (object === null) {
    throw new Error(`the object ${read.key} is missing`);
  }
  return new Uint8Array(await object.arrayBuffer());
}

// Start answering `request` in the module.
function start(env, request) {
  const url = new URL(request.url);
  const address = request.headers.get("cf-connecting-ip");
  if (address === null) {
    throw new Error("the request states no address");
  }
  const used = instance();
  write(
    used,
    encoder.encode(
      JSON.stringify({
        method: request.method,
        path: url.pathname,
        query: url.search.slice(1),
        address,
        near: NEAR[request.cf?.continent] ?? null,
        check: request.headers.get("x-bae-mirror-check"),
        now_ms: Date.now(),
      }),
    ),
  );
  return { used, id: call(used, "bae_start"), reading: new Map() };
}

// Go on with the request until it has a part of its body or its response.
async function advance(env, running) {
  const { used, id, reading } = running;
  for (;;) {
    const { reads, part, response, body } = step(used, id);
    if (response !== undefined) {
      return { response, body };
    }
    if (part !== undefined) {
      return { body };
    }
    for (const read of reads) {
      reading.set(
        read.id,
        perform(env, read).then(
          (bytes) => ({ id: read.id, succeeded: 1, bytes }),
          (error) => ({ id: read.id, succeeded: 0, bytes: encoder.encode(String(error)) }),
        ),
      );
    }
    if (reading.size === 0) {
      // The request stays in the module's memory, which goes with the instance.
      drop(used);
      throw new Error("the module waits and wants no read");
    }
    const done = await Promise.race(reading.values());
    reading.delete(done.id);
    write(used, done.bytes);
    call(used, "bae_fulfill", id, done.id, done.succeeded, Date.now());
  }
}

const JSON_TYPE = { "content-type": "application/json; charset=utf-8" };

// Keep what failed in the service.
function keep(env, fault) {
  console.error(fault);
  env.FAULTS.writeDataPoint({ blobs: [fault] });
}

// Write a long answer's body, from its first part on. A failure after the
// first part breaks the body off, as its status is sent already.
async function stream(env, running, first, writer) {
  let next = first;
  let ended = false;
  try {
    for (;;) {
      const { response, body } = next;
      if (response !== undefined) {
        ended = true;
        if (response.fault !== null) {
          keep(env, response.fault);
        }
        // A write, a close or an abort fails when the caller has left, which
        // is no failure of the service.
        if (response.status !== 200) {
          await writer.abort().catch(() => {});
          return;
        }
        await writer
          .write(body)
          .then(() => writer.close())
          .catch(() => {});
        return;
      }
      // A write fails when the caller has left.
      try {
        await writer.write(body);
      } catch {
        call(running.used, "bae_cancel", running.id);
        return;
      }
      next = await advance(env, running);
    }
  } catch (error) {
    keep(env, String(error));
    if (!ended) {
      await writer.abort().catch(() => {});
    }
  }
}

async function respond(env, request, ctx) {
  try {
    const running = start(env, request);
    const first = await advance(env, running);
    const { response, body } = first;
    if (response === undefined) {
      const { readable, writable } = new TransformStream();
      ctx.waitUntil(stream(env, running, first, writable.getWriter()));
      return new Response(readable, { status: 200, headers: JSON_TYPE });
    }
    if (response.fault !== null) {
      keep(env, response.fault);
    }
    return new Response(body, {
      status: response.status,
      headers: { ...JSON_TYPE, ...Object.fromEntries(response.headers) },
    });
  } catch (error) {
    // A failure of the service is a 5xx with no rate zone, which bae reads as
    // a server that fails.
    keep(env, String(error));
    const failed = { error: "The service failed to answer.", message: "The service failed to answer." };
    return new Response(JSON.stringify(failed), { status: 500, headers: JSON_TYPE });
  }
}

export default {
  fetch(request, env, ctx) {
    const response = respond(env, request, ctx);
    // Cloudflare stops a request's work when its client leaves, which would
    // leave the request in the module's memory: the work runs to its end.
    ctx.waitUntil(response);
    return response;
  },
};
