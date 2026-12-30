// The catalog service's Worker. The lookup code is the WebAssembly module that
// bae-catalog-worker builds, which states the calls between it and this file.
// This file reads the storage buckets, counts requests against the limit and
// answers.
//
// The service keeps no record of who asked for what: it logs only what failed
// in the service itself.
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

// Call into the module, and drop an instance that traps.
function call(used, name, ...args) {
  if (used.trapped) {
    throw new Error("the module trapped");
  }
  try {
    return used.exports[name](...args);
  } catch (error) {
    used.trapped = true;
    if (current === used) {
      current = null;
    }
    throw error;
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

// The bucket each continent's requests read the data from, where there is a
// copy there.
const NEAR = { EU: "DATA_WEUR", AF: "DATA_WEUR", AS: "DATA_APAC", OC: "DATA_APAC" };

function bucket(env, request, name) {
  if (name === "primary") {
    return env.DATA;
  }
  if (name === "near") {
    return env[NEAR[request.cf?.continent]] ?? env.DATA;
  }
  const copy = name.slice("copy:".length);
  const bound = copy === "primary" ? env.DATA : env[`DATA_${copy.toUpperCase()}`];
  if (bound === undefined) {
    throw new Error(`there is no copy named ${copy}`);
  }
  return bound;
}

async function perform(env, request, read) {
  if (read.kind === "limit") {
    const { success } = await env.LIMIT.limit({ key: `${read.catalog}:${read.address}` });
    return new Uint8Array([success ? 1 : 0]);
  }
  const range = read.range && { offset: read.range[0], length: read.range[1] };
  const object = await bucket(env, request, read.bucket).get(read.key, range ? { range } : {});
  if (object === null) {
    throw new Error(`the object ${read.key} is missing`);
  }
  return new Uint8Array(await object.arrayBuffer());
}

async function answer(env, request) {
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
        check: request.headers.get("x-bae-mirror-check"),
        now_ms: Date.now(),
      }),
    ),
  );
  const id = call(used, "bae_start");
  const reading = new Map();
  for (;;) {
    const { reads, response, body } = step(used, id);
    if (response !== undefined) {
      return { response, body };
    }
    for (const read of reads) {
      reading.set(
        read.id,
        perform(env, request, read).then(
          (bytes) => ({ id: read.id, succeeded: 1, bytes }),
          (error) => ({ id: read.id, succeeded: 0, bytes: encoder.encode(String(error)) }),
        ),
      );
    }
    if (reading.size === 0) {
      throw new Error("the module waits and wants no read");
    }
    const done = await Promise.race(reading.values());
    reading.delete(done.id);
    write(used, done.bytes);
    call(used, "bae_fulfill", id, done.id, done.succeeded, Date.now());
  }
}

const JSON_TYPE = { "content-type": "application/json; charset=utf-8" };

export default {
  async fetch(request, env) {
    try {
      const { response, body } = await answer(env, request);
      if (response.fault !== null) {
        console.error(response.fault);
      }
      return new Response(body, {
        status: response.status,
        headers: { ...JSON_TYPE, ...Object.fromEntries(response.headers) },
      });
    } catch (error) {
      // A failure of the service is a 5xx with no rate zone, which bae reads as
      // a server that fails.
      console.error(String(error));
      const failed = { error: "The service failed to answer.", message: "The service failed to answer." };
      return new Response(JSON.stringify(failed), { status: 500, headers: JSON_TYPE });
    }
  },
};
