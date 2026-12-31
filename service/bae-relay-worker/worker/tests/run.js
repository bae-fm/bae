// Runs the relay's tests in workerd: each case of the files below, or those
// whose name contains the text TEST_FILTER, one after the other.
import unsafe from "workerd:unsafe";
import * as bytes from "./bytes_test.js";
import * as enrolling from "./enrolling_test.js";
import * as limits from "./limits_test.js";
import * as owner from "./owner_test.js";
import { closeAll, eachSixHours, setEnvironment } from "./sides.js";
import { makeVendors, revoke } from "./vendors.js";
import * as vouching from "./vouching_test.js";
import { world } from "./outside.js";

export { Computer } from "./sides.js";

const FILES = { bytes, enrolling, limits, owner, vouching };

const usual = { ...world };
// The clock goes on, and Google's answers are those of `makeVendors`.
delete usual.time;
delete usual.google;
delete usual.appleRoot;

export default {
  async test(_controller, env) {
    for (const statement of env.SCHEMA.split(/\n\n+/)) await env.DB.prepare(statement).run();
    await makeVendors();
    let ran = 0;
    const failed = [];
    let matched = 0;
    for (const [index, [file, cases]] of Object.entries(FILES).entries()) {
      for (const [name, run] of Object.entries(cases)) {
        const title = `${file} ${name}`;
        if (!title.includes(env.TEST_FILTER)) continue;
        matched += 1;
        if (index % env.SHARDS !== env.SHARD) continue;
        // Each test starts with the relay's settings and a new copy of Google's
        // lists.
        Object.assign(world, usual);
        setEnvironment(env);
        revoke();
        ran += 1;
        const began = performance.now();
        try {
          await eachSixHours();
          await run();
          console.log(`passed: ${title}, ${Math.round(performance.now() - began)} ms`);
        } catch (error) {
          console.log(`FAILED: ${title}: ${error.stack}`);
          failed.push(title);
        }
        closeAll();
      }
    }
    // Objects that the cases left keep workerd running.
    await unsafe.abortAllDurableObjects();
    if (matched === 0) throw new Error(`no test has "${env.TEST_FILTER}" in its name`);
    if (failed.length > 0) throw new Error(`${failed.length} of ${ran} tests failed`);
    console.log(`${ran} tests passed`);
  },
};
