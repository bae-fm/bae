"""Runs the relay's tests (run.js) in workerd, Cloudflare's Workers runtime,
with the Worker's own settings, code and schema.

    relay_test.py <workerd> <wasm module> <the crate's wrangler.json> <schema.sql>

--test_filter names the tests to run, by a part of their names. Bazel runs the
test in shards at the same time, and each runs its part of the test files.
"""

import json
import os
import resource
import shutil
import subprocess
import sys
from pathlib import Path

workerd, module, settings_file, schema = (Path(argument).resolve() for argument in sys.argv[1:])
package = settings_file.parent
statements = schema.parent
staged = Path(os.environ["TEST_TMPDIR"]) / "relay"
tests = staged / "tests"
tests.mkdir(parents=True)

for source in (package / "worker").glob("*.js"):
    shutil.copyfile(source, staged / source.name)
for source in (package / "worker/tests").glob("*.js"):
    shutil.copyfile(source, tests / source.name)
shutil.copyfile(module, staged / "bae_relay_worker.wasm")
# The tests' clock and vendors, in place of the outside.
(staged / "outside.js").write_text('export * from "./tests/outside.js";\n')

# workerd finds modules under the folder of the first one.
(staged / "main.js").write_text('export { Computer, default } from "./tests/run.js";\n')

settings = json.loads(settings_file.read_text())
# Which workerd does not know.
del settings["limits"]
settings["main"] = "main.js"
settings["no_bundle"] = True
settings["compatibility_flags"] = ["unsafe_module"]
settings["d1_databases"][0]["database_id"] = "relay"
settings["vars"] = {
    "RELAY_NAME": "relay.test",
    "APPLE_TEAM_ID": "TEAM123456",
    "ANDROID_CERTIFICATE_DIGEST": "ab" * 32,
    "SCHEMA": schema.read_text(),
    "BLOCK": (statements / "block.sql").read_text(),
    "UNBLOCK": (statements / "unblock.sql").read_text(),
    "COMPUTERS_USED": (statements / "computers.sql").read_text(),
    "TEST_FILTER": os.environ.get("TESTBRIDGE_TEST_ONLY", ""),
    "SHARD": int(os.environ.get("TEST_SHARD_INDEX", "0")),
    "SHARDS": int(os.environ.get("TEST_TOTAL_SHARDS", "1")),
}
if "TEST_SHARD_STATUS_FILE" in os.environ:
    Path(os.environ["TEST_SHARD_STATUS_FILE"]).touch()
(staged / "wrangler.json").write_text(json.dumps(settings))

# workerd reserves more address space than a shell may allow.
_, most = resource.getrlimit(resource.RLIMIT_AS)
resource.setrlimit(resource.RLIMIT_AS, (most, most))
data = staged / "data"
data.mkdir()
# workerd opens a port for the Worker, which no test uses: a free one, as tests
# run at the same time.
options = ["--experimental", "--verbose", "--socket-addr", "http=127.0.0.1:0", "--data-dir", data]
command = [workerd, "test", "wrangler.json", *options]
sys.exit(subprocess.run(command, cwd=staged).returncode)
