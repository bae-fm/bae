// The job's Worker. It starts the container that updates the catalog service's
// data, each day and when a release asks for it. It stores what the container
// writes, stops a run at its time limit, and emails what failed in a run.
//
// It has no address on the internet: Cloudflare's schedule starts it, the
// release calls `Release` with the account's login, and the container reaches
// `Run` at catalog.worker, a name that exists in the container alone.
import { DurableObject, WorkerEntrypoint } from "cloudflare:workers";

const MINUTE = 60 * 1000;

// In January 2027 an update took 16.2 GB of memory and 29 GB of disk at most.
// Cloudflare gives no container more disk than this, and charges for the time
// that its processors work, not for how many it has.
const SIZE = { vcpu: 8, memoryMib: 20480, diskMb: 40000 };
// How long a run may take. With both catalogs built it took 3.75 hours.
const LIMIT = 12 * 60 * MINUTE;
// Cloudflare ends an alarm after 15 minutes, so each one watches the run for
// less and sets the next.
const WATCH = 10 * MINUTE;
// How long the container outlives an object that Cloudflare restarts. The next
// alarm watches it again before then.
const UNWATCHED = 60 * MINUTE;
// How many times the schedule tries to start a run, a minute apart, and then to
// send the email that says that none started.
const TRIES = 5;
// How often an email that wasn't sent is tried, and how many times.
const RESEND = 30 * MINUTE;
const SENDS = 48;

// The buckets by the names of their copies: `DATA` is the primary one, and
// `DATA_<REGION>` the copy in that region.
function copies(env) {
  const found = { primary: env.DATA };
  for (const binding of Object.keys(env)) {
    if (binding.startsWith("DATA_")) {
      found[binding.slice("DATA_".length).toLowerCase()] = env[binding];
    }
  }
  return found;
}

function updates(env) {
  return env.UPDATES.getByName("updates");
}

const at = (time) => `${new Date(time).toISOString().slice(0, 16).replace("T", " ")} UTC`;

// The email about a run in which `failures` failed.
function email(run, failures) {
  const parts = [
    `The run that started at ${at(run.started)} ended at ${at(Date.now())}.`,
    ...failures.map(({ title, text }) => `${title}. ${text}`),
    `The run's log is the object ${run.log} in the service's primary bucket.`,
  ];
  return {
    subject: failures.map(({ title }) => title).join(". "),
    text: parts.join("\n\n"),
  };
}

function send(env, { subject, text }) {
  return env.EMAIL.send({ to: env.EMAIL_TO, from: env.EMAIL_FROM, subject, text });
}

// What an email says of a run whose container never ran.
function unstarted(why) {
  return {
    title: "The update of MusicBrainz and Discogs couldn't start",
    text: `${why} The service stays on the version it has.`,
  };
}

// What an email says of a run that ended before it said how.
function early(why) {
  return {
    title: "The update of MusicBrainz and Discogs ended early",
    text:
      `${why} The service is on the version it had or on the new one, and the next run removes ` +
      "what this one left.",
  };
}

// An error's text, to end a sentence with.
const said = (error) => String(error).replace(/\.$/, "");

const logAt = (started) => `runs/${new Date(started).toISOString()}.log`;

// Add a line to the log of a run that has no container now.
async function addToLog(env, log, what) {
  // Cloudflare's errors may name the address, which no log has.
  const line = what.replaceAll(env.EMAIL_TO, "the address");
  const stored = await env.DATA.get(log);
  const text = stored === null ? "" : await stored.text();
  await env.DATA.put(log, `${text}${new Date().toISOString()} ERROR ${line}\n`);
}

// Do `what` until it succeeds, `TRIES` times at most and a minute apart.
async function repeating(what) {
  for (let tries = 1; ; tries += 1) {
    try {
      return await what();
    } catch (error) {
      if (tries === TRIES) {
        throw error;
      }
    }
    await scheduler.wait(MINUTE);
  }
}

// The one object that starts the container and watches it. `run` in its storage
// is the run that goes on. It is there until the container has stopped, and no
// other run starts before then. Its `why` says why this object ended it, or
// couldn't start it, and its `failures` are what the container said of its end.
export class Updates extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    if (ctx.container.running) {
      ctx.blockConcurrencyWhile(() => ctx.container.setInactivityTimeout(UNWATCHED));
    }
  }

  running() {
    return this.ctx.storage.kv.get("run") !== undefined;
  }

  // Start a run, and give null or why it didn't start. With `again` the run
  // builds each catalog's newest dump although the service has it.
  start(again) {
    return this.ctx.blockConcurrencyWhile(async () => {
      if (this.running()) {
        return "An update is running.";
      }
      const { container, exports, storage } = this.ctx;
      const started = Date.now();
      const run = { started, log: logAt(started) };
      // Both are written in one step, so a run that is stored is watched.
      storage.kv.put("run", run);
      storage.setAlarm(started);
      try {
        await container.interceptOutboundHttp(
          "catalog.worker",
          exports.Run({ props: { log: run.log } }),
        );
        container.start({
          image: container.images.job,
          instance: SIZE,
          entrypoint: ["/catalog-job", "run", ...(again ? ["again"] : [])],
          env: { COPIES: Object.keys(copies(this.env)).join(" "), SERVICE: this.env.SERVICE },
          enableInternet: true,
        });
        await container.setInactivityTimeout(UNWATCHED);
        return null;
      } catch (error) {
        const why = `The container couldn't start: ${said(error)}.`;
        storage.kv.put("run", { ...run, unstarted: true, why });
        return why;
      }
    });
  }

  // The container says that the run with this log has done its updates, and what
  // failed in them. It may say so again when it got no answer.
  end(log, failures) {
    const run = this.ctx.storage.kv.get("run");
    if (run?.log === log) {
      this.ctx.storage.kv.put("run", { ...run, failures });
    }
  }

  // Wait until the container has stopped, and give what was wrong with its end,
  // or null. Gives undefined when it still runs after `WATCH`.
  async stopped(run) {
    const { container, storage } = this.ctx;
    if (run.why !== undefined) {
      if (container.running) {
        await container.destroy();
      }
      return run.why;
    }
    // It may have stopped between two alarms. What it said then tells how.
    if (!container.running) {
      return null;
    }
    const exited = (async () => {
      try {
        await container.monitor();
        return null;
      } catch (error) {
        return `The container stopped: ${said(error)}.`;
      }
    })();
    const left = run.started + LIMIT - Date.now();
    const waited = scheduler.wait(Math.max(0, Math.min(left, WATCH)));
    const end = await Promise.race([exited, waited]);
    if (end !== undefined || left > WATCH) {
      return end;
    }
    const why = `The job's Worker stopped the run at its limit of ${LIMIT / MINUTE / 60} hours.`;
    storage.kv.put("run", { ...storage.kv.get("run"), why });
    await container.destroy();
    return why;
  }

  // What failed in a run whose container has stopped, with what was wrong with
  // the container's end, or null.
  failures(run, wrong) {
    if (run.unstarted) {
      return [unstarted(wrong)];
    }
    if (run.failures === undefined) {
      return [early(wrong ?? "The container stopped before it said how the updates ended.")];
    }
    if (wrong === null) {
      return run.failures;
    }
    return [...run.failures, { title: "The run ended badly after its updates", text: wrong }];
  }

  async alarm() {
    const { storage } = this.ctx;
    // Set first, so that an alarm that Cloudflare ends is followed by another.
    await storage.setAlarm(Date.now() + WATCH);
    const watched = storage.kv.get("run");
    if (watched !== undefined) {
      const wrong = await this.stopped(watched);
      if (wrong !== undefined) {
        // The container may have said since how its updates ended.
        const run = storage.kv.get("run");
        if (run.why !== undefined) {
          await addToLog(this.env, run.log, run.why);
        }
        const failures = this.failures(run, wrong);
        if (failures.length > 0) {
          const unsent = { ...email(run, failures), log: run.log, sends: 0, next: Date.now() };
          storage.kv.put(`email/${run.log}`, unsent);
        }
        storage.kv.delete("run");
      }
    }
    const next = await this.sendEmails();
    if (this.running()) {
      await storage.setAlarm(Date.now());
    } else if (next === null) {
      await storage.deleteAlarm();
    } else {
      await storage.setAlarm(next);
    }
  }

  // Send each email that is due, and give when the next one is, or null.
  async sendEmails() {
    const { storage } = this.ctx;
    let next = null;
    for (const [key, unsent] of [...storage.kv.list({ prefix: "email/" })]) {
      if (unsent.next <= Date.now()) {
        try {
          await send(this.env, unsent);
          storage.kv.delete(key);
          continue;
        } catch (error) {
          unsent.sends += 1;
          unsent.next = Date.now() + RESEND;
          const last = unsent.sends === SENDS;
          const ending = last ? ". It is not tried again." : "";
          await addToLog(this.env, unsent.log, `sending the email failed: ${said(error)}${ending}`);
          if (last) {
            storage.kv.delete(key);
            continue;
          }
          storage.kv.put(key, unsent);
        }
      }
      next = Math.min(next ?? Infinity, unsent.next);
    }
    return next;
  }
}

// What the run's container reaches: the buckets, the run's log and its end.
export class Run extends WorkerEntrypoint {
  async fetch(request) {
    try {
      return await this.answer(request, new URL(request.url));
    } catch (error) {
      return new Response(String(error), { status: 500 });
    }
  }

  async answer(request, url) {
    const [what, copy, ...rest] = url.pathname.slice(1).split("/").map(decodeURIComponent);
    const call = `${request.method} ${what}`;
    if (call === "PUT log") {
      await this.env.DATA.put(this.ctx.props.log, request.body);
      return new Response(null, { status: 204 });
    }
    if (call === "PUT ended") {
      await updates(this.env).end(this.ctx.props.log, await request.json());
      return new Response(null, { status: 204 });
    }
    const bucket = what === "objects" ? copies(this.env)[copy] : undefined;
    if (bucket === undefined) {
      return new Response("there is no such address", { status: 400 });
    }
    const key = rest.join("/");
    if (key === "" && request.method === "GET") {
      const listed = await bucket.list({
        prefix: url.searchParams.get("prefix") ?? undefined,
        cursor: url.searchParams.get("cursor") ?? undefined,
      });
      return Response.json({
        keys: listed.objects.map((object) => object.key),
        cursor: listed.truncated ? listed.cursor : null,
      });
    }
    switch (request.method) {
      case "GET": {
        const object = await bucket.get(key);
        return object === null ? new Response(null, { status: 404 }) : new Response(object.body);
      }
      case "PUT":
        return Response.json({ etag: (await bucket.put(key, request.body)).etag });
      case "DELETE":
        await bucket.delete(key);
        return new Response(null, { status: 204 });
      default:
        return new Response("there is no such call", { status: 405 });
    }
  }
}

// What the release calls, with the login of Cloudflare's account.
export class Release extends WorkerEntrypoint {
  running() {
    return updates(this.env).running();
  }

  start(again) {
    return updates(this.env).start(again);
  }
}

export default {
  // A run that goes on already is left to end. The object sends the email about
  // a run that it couldn't start. When it doesn't answer, this sends it.
  async scheduled(_event, env) {
    const started = Date.now();
    try {
      await repeating(() => updates(env).start(false));
    } catch (error) {
      const run = { started, log: logAt(started) };
      const why = `The object that starts the container didn't answer: ${said(error)}.`;
      const lines = [why];
      try {
        await repeating(() => send(env, email(run, [unstarted(why)])));
      } catch (refused) {
        lines.push(`sending the email failed: ${said(refused)}`);
      }
      // Written last, so that the email goes out when storage doesn't answer.
      await addToLog(env, run.log, lines.join(" "));
    }
  },
};
