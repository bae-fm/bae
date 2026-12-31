"""Releases bae's relay (spec/bae.md §12) from the source it is run from, lists
the computers that stand out by what they use, and blocks one.

    builds-next bazel run //service:relay_release
    builds-next bazel run //service:relay_computers
    builds-next bazel run //service:relay_block -- <a computer's key> [--remove]

Each uses the login that `wrangler login` made on this Mac.
"""

import argparse
import datetime
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
from pathlib import Path

# Python that runs isolated from its environment looks for no module beside the
# program.
sys.path.insert(0, str(Path(__file__).absolute().parent))
from release import log_in, raise_address_space  # noqa: E402

# The database's tables, and the statements of the commands.
STATEMENTS = Path(__file__).absolute().parent / "relay"

# How far back the list looks, and what of a computer it takes for unusual: half
# of a day's bytes, three quarters of the connections that may be open at once,
# and a new connection about every three minutes for a whole day.
DAYS = 30
MANY_BYTES = 6_000_000_000
MANY_OPEN = 12
MANY_OPENED = 500


class Relay:
    """The relay's database at Cloudflare, by the name in its settings."""

    def __init__(self, cloudflare, package):
        self.cloudflare = cloudflare
        self.settings = json.loads((package / "wrangler.json").read_text())
        self.id = None

    def find(self):
        name = self.settings["d1_databases"][0]["database_name"]
        path = f"/accounts/{self.cloudflare.account}/d1/database"
        for database in self.cloudflare.call(f"{path}?name={name}"):
            if database["name"] == name:
                self.id = database["uuid"]
        return self.id is not None

    def create(self):
        """Create the database unless the account has it, and its tables."""
        if not self.find():
            name = self.settings["d1_databases"][0]["database_name"]
            path = f"/accounts/{self.cloudflare.account}/d1/database"
            self.id = self.cloudflare.call(path, {"name": name})["uuid"]
        schema = (STATEMENTS / "schema.sql").read_text()
        for statement in re.split(r"\n\n+", schema):
            self.query(statement)

    def query(self, sql, *values):
        path = f"/accounts/{self.cloudflare.account}/d1/database/{self.id}/query"
        [answer] = self.cloudflare.call(path, {"sql": sql, "params": list(values)})
        return answer["results"]

    def run(self, file, *values):
        """Run the statement of the file `file`."""
        if not self.find():
            raise SystemExit("The Cloudflare account has no relay: release it first.")
        return self.query((STATEMENTS / file).read_text(), *values)


def ready(settings):
    """The relay's settings as the Worker takes them, or an end of the program
    that names what is missing."""
    values = dict(settings["vars"])
    values["ANDROID_CERTIFICATE_DIGEST"] = (
        values["ANDROID_CERTIFICATE_DIGEST"].replace(":", "").lower()
    )
    wanted = {
        "RELAY_NAME": (
            r"(?!(.*\.)?bae\.fm$)([a-z0-9-]+\.)+[a-z]+",
            "the relay's domain name, which is not under bae.fm",
        ),
        "APPLE_TEAM_ID": (
            r"[A-Z0-9]{10}",
            "the 10 characters of the team id on the membership page of the Apple "
            "developer account",
        ),
        "ANDROID_CERTIFICATE_DIGEST": (
            r"[0-9a-f]{64}",
            "the SHA-256 digest that `apksigner verify --print-certs` prints for a "
            "published APK of bae",
        ),
    }
    missing = [
        f"  {name}: {what}"
        for name, (form, what) in wanted.items()
        if re.fullmatch(form, values[name]) is None
    ]
    if missing:
        raise SystemExit(
            "Fill these settings in service/bae-relay-worker/wrangler.json, commit "
            "them, and release again:\n" + "\n".join(missing)
        )
    return values


def release(package, module, connect):
    settings = json.loads((package / "wrangler.json").read_text())
    values = ready(settings)
    wrangler, cloudflare = connect()
    relay = Relay(cloudflare, package)
    relay.create()
    settings["vars"] = values
    settings["d1_databases"][0]["database_id"] = relay.id
    settings["routes"] = [{"pattern": values["RELAY_NAME"], "custom_domain": True}]
    with tempfile.TemporaryDirectory() as folder:
        staged = Path(folder)
        for source in (package / "worker").glob("*.js"):
            shutil.copyfile(source, staged / source.name)
        shutil.copyfile(module, staged / "bae_relay_worker.wasm")
        (staged / "wrangler.json").write_text(json.dumps(settings))
        subprocess.run(
            [*wrangler, "deploy"],
            cwd=staged,
            env=os.environ | {"CLOUDFLARE_ACCOUNT_ID": cloudflare.account},
            check=True,
        )
    print(f"The relay runs at {values['RELAY_NAME']}.")


def unusual(row):
    """What makes a computer stand out, each as a few words."""
    reasons = []
    if row["blocked"] is not None:
        reasons.append("blocked")
    if row["most_bytes"] >= MANY_BYTES:
        reasons.append(f"{row['most_bytes'] / 1e9:.1f} GB in a day")
    if row["most_open"] >= MANY_OPEN:
        reasons.append(f"{row['most_open']} connections open at once")
    if row["most_opened"] >= MANY_OPENED:
        reasons.append(f"{row['most_opened']} connections in a day")
    if row["shared"] > 0:
        reasons.append(f"its phones vouched for {row['shared']} more")
    return reasons


def computers(relay, now):
    """Print the computers that stand out in the last 30 days, and by what."""
    since = datetime.datetime.fromtimestamp(now, datetime.timezone.utc)
    since -= datetime.timedelta(days=DAYS)
    rows = relay.run("computers.sql", since.date().isoformat())
    stand_out = [(row, reasons) for row in rows if (reasons := unusual(row))]
    for row, reasons in stand_out:
        print(f"{row['computer']}  {', '.join(reasons)}")
        print(
            f"    {row['bytes'] / 1e9:.1f} GB and {row['opened']} connections on "
            f"{row['days']} days"
        )
    print(
        f"{len(stand_out)} of the {len(rows)} computers of the last {DAYS} days stand out."
    )


def block(relay, key, remove, now):
    if re.fullmatch(r"[0-9a-f]{64}", key) is None:
        raise SystemExit("A computer's key is 64 hexadecimal digits, as the list prints it.")
    if remove:
        relay.run("unblock.sql", key)
        print("The relay has no block for this computer now and accepts its next connection.")
    else:
        relay.run("block.sql", key, now)
        print(
            "The database contains the block. The relay refuses new connections of this "
            "computer and its devices from now on, and closes the open ones within two "
            "minutes."
        )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--package", required=True, type=lambda path: Path(path).parent)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("release").add_argument("--module", required=True, type=Path)
    commands.add_parser("computers")
    blocking = commands.add_parser("block")
    blocking.add_argument("key")
    blocking.add_argument("--remove", action="store_true")
    arguments = parser.parse_args()

    def connect():
        raise_address_space()
        support = Path.home() / "Library/Application Support/bae-relay"
        support.mkdir(parents=True, exist_ok=True)
        wrangler, _, cloudflare = log_in(support)
        return wrangler, cloudflare

    if arguments.command == "release":
        release(arguments.package, arguments.module, connect)
        return
    now = int(time.time())
    relay = Relay(connect()[1], arguments.package)
    try:
        if arguments.command == "computers":
            computers(relay, now)
        else:
            block(relay, arguments.key, arguments.remove, now)
    except urllib.error.URLError as error:
        done = "read the computers" if arguments.command == "computers" else "change the block"
        raise SystemExit(f"Cloudflare did not {done}: {error}") from error


if __name__ == "__main__":
    main()
