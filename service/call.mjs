// Calls a method of the `Release` entrypoint of the catalog service's job
// Worker with the login of `wrangler`, and prints its answer as JSON:
// node call.mjs <wrangler's package> <settings that bind RELEASE> <method> [<argument as JSON>...]
import { pathToFileURL } from "node:url";

const [wrangler, settings, method, ...args] = process.argv.slice(2);
const { getPlatformProxy } = await import(pathToFileURL(wrangler));
const proxy = await getPlatformProxy({ configPath: settings, persist: false });
try {
  console.log(JSON.stringify(await proxy.env.RELEASE[method](...args.map(JSON.parse))));
} finally {
  await proxy.dispose();
}
