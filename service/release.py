"""Releases the catalog service (spec/bae.md §10) from the source it is run from:
creates the buckets the Worker reads that are missing, deploys the Worker, and
installs the update job on this Mac with a schedule that runs it every day.

    builds-next bazel run //service:release

The job runs on a Mac because building MusicBrainz's files takes about 18 GB of
memory, the upload goes to Cloudflare with the login that `wrangler login` made
there, and a failure is reported with that Mac's `builds-next`.
"""

import argparse
import json
import os
import plistlib
import re
import resource
import shutil
import subprocess
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

WRANGLER = "wrangler@4.172.1"
API = "https://api.cloudflare.com/client/v4"
AGENT = "fm.bae.catalog-job"
# The time of day the job looks for a new dump.
HOUR = 4

# Releases that each catalog has had since its first years, and an artist of one
# of them with an entry in each of its lists, which the job looks up in each new
# version before requests read it.
KNOWN = {
    "musicbrainz": {
        "releases": [
            "425cf29a-1490-43ab-abfa-7b17a2cec351",
            "a96e1d03-e685-3627-8cba-f5b96be7158f",
            "9660928f-7cd8-4fef-852d-5599dc4ad3ec",
        ],
        "artist": "c0b2500e-0cef-4130-869d-732b23ed9df5",
    },
    "discogs": {"releases": ["1", "2", "3"], "artist": "1"},
}


def program(name):
    path = shutil.which(name)
    if path is None:
        raise SystemExit(f"{name} is not on the PATH")
    return path


def replace(path, data, mode=0o644):
    """Write `data` to `path` in one step, so that a reader sees a whole file."""
    new = path.with_name(path.name + ".new")
    new.write_bytes(data)
    new.chmod(mode)
    os.replace(new, path)


class Cloudflare:
    def __init__(self, token, account):
        self.token = token
        self.account = account or self.only_account()

    def call(self, path, body=None):
        request = urllib.request.Request(
            API + path,
            data=None if body is None else json.dumps(body).encode(),
            headers={
                "Authorization": f"Bearer {self.token}",
                "Content-Type": "application/json",
            },
        )
        with urllib.request.urlopen(request) as response:
            return json.load(response)["result"]

    def only_account(self):
        accounts = self.call("/accounts")
        if len(accounts) != 1:
            raise SystemExit(
                f"the login has {len(accounts)} accounts: set CLOUDFLARE_ACCOUNT_ID"
            )
        return accounts[0]["id"]

    def create_bucket(self, name, location):
        """Create the bucket `name` unless the account has it."""
        try:
            self.call(f"/accounts/{self.account}/r2/buckets/{name}")
        except urllib.error.HTTPError as error:
            if error.code != 404:
                raise
            body = {"name": name}
            if location is not None:
                body["locationHint"] = location
            self.call(f"/accounts/{self.account}/r2/buckets", body)


def log_in(support):
    """Install wrangler in the folder `support`. Gives the command that runs it,
    the one that prints the login's token, and Cloudflare's API with that login."""
    subprocess.run(
        [program("npm"), "install", "--prefix", support / "wrangler", WRANGLER],
        check=True,
    )
    wrangler = [
        program("node"),
        str(support / "wrangler/node_modules/wrangler/bin/wrangler.js"),
    ]
    token_command = [*wrangler, "auth", "token"]
    token = subprocess.run(
        token_command, check=True, capture_output=True, text=True
    ).stdout.split()[-1]
    cloudflare = Cloudflare(token, os.environ.get("CLOUDFLARE_ACCOUNT_ID"))
    return wrangler, token_command, cloudflare


def deploy(wrangler, cloudflare, staged):
    """Deploy the Worker whose files the folder `staged` contains."""
    subprocess.run(
        [*wrangler, "deploy"],
        cwd=staged,
        env=os.environ | {"CLOUDFLARE_ACCOUNT_ID": cloudflare.account},
        check=True,
    )


def raise_address_space():
    """Wrangler's runtime reserves more address space than a shell may allow."""
    _, most = resource.getrlimit(resource.RLIMIT_AS)
    resource.setrlimit(resource.RLIMIT_AS, (most, most))


def copies(settings):
    """The copies of the data, from the buckets the Worker binds: `DATA`, the
    primary one, and `DATA_<REGION>`, each a copy in that region."""
    named = []
    for binding in settings["r2_buckets"]:
        region = binding["binding"].removeprefix("DATA").removeprefix("_").lower()
        named.append(
            {"name": region or "primary", "bucket": binding["bucket_name"]}
        )
    named.sort(key=lambda copy: copy["name"] != "primary")
    return named


def refuse_during_an_update(domain, log):
    """End the release while the job runs: replacing its schedule would end the
    update under way."""
    printed = subprocess.run(
        ["launchctl", "print", f"{domain}/{AGENT}"], capture_output=True, text=True
    )
    if re.search(r"^\s*state = running$", printed.stdout, re.MULTILINE):
        raise SystemExit(f"The update job is running. Release after it ends: {log}")


def main():
    parser = argparse.ArgumentParser()
    for argument in ("--module", "--job", "--worker", "--settings"):
        parser.add_argument(argument, required=True, type=Path)
    arguments = parser.parse_args()
    settings = json.loads(arguments.settings.read_text())

    raise_address_space()

    home = Path.home()
    log = str(home / "Library/Logs/bae-catalog-job.log")
    domain = f"gui/{os.getuid()}"
    refuse_during_an_update(domain, log)
    support = home / "Library/Application Support/bae-catalog-service"
    support.mkdir(parents=True, exist_ok=True)
    node = program("node")
    builds_next = program("builds-next")
    wrangler, token_command, cloudflare = log_in(support)

    data = copies(settings)
    for copy in data:
        region = None if copy["name"] == "primary" else copy["name"]
        cloudflare.create_bucket(copy["bucket"], region)

    # The Worker is deployed before the job runs, which looks releases up through
    # it. After a change of the files' format the service therefore fails each
    # catalog's requests until the job has switched that catalog.
    with tempfile.TemporaryDirectory() as staged:
        for source, name in (
            (arguments.module, "bae_catalog_worker.wasm"),
            (arguments.worker, "worker.js"),
            (arguments.settings, "wrangler.json"),
        ):
            shutil.copyfile(source, Path(staged) / name)
        deploy(wrangler, cloudflare, staged)

    job = support / "catalog-job"
    replace(job, arguments.job.read_bytes(), 0o755)
    job_settings = support / "settings.json"
    replace(
        job_settings,
        json.dumps(
            {
                "api": API,
                "account": cloudflare.account,
                "copies": data,
                "service": "https://" + settings["routes"][0]["pattern"],
                "token_command": token_command,
                "work": str(home / "Library/Caches/bae-catalog-service"),
                "report_command": [
                    builds_next,
                    "issue",
                    "--project",
                    "bae",
                    "--area",
                    "catalog service",
                ],
                "known": KNOWN,
            },
            indent=2,
        ).encode(),
    )

    # One catalog after the other, as each build takes much of the memory. Each
    # run's time and peak memory go to the log.
    run = '/usr/bin/time -l "$0" musicbrainz "$1"; /usr/bin/time -l "$0" discogs "$1"'
    path = [str(Path(node).parent), str(Path(builds_next).parent), "/usr/bin", "/bin"]
    agents = home / "Library/LaunchAgents"
    agents.mkdir(parents=True, exist_ok=True)
    agent = agents / f"{AGENT}.plist"
    replace(
        agent,
        plistlib.dumps(
            {
                "Label": AGENT,
                "ProgramArguments": ["/bin/sh", "-c", run, str(job), str(job_settings)],
                "StartCalendarInterval": {"Hour": HOUR, "Minute": 0},
                "EnvironmentVariables": {"PATH": ":".join(path)},
                "WorkingDirectory": str(support),
                "StandardOutPath": log,
                "StandardErrorPath": log,
                "Nice": 10,
            }
        ),
    )
    loaded = subprocess.run(
        ["launchctl", "print", f"{domain}/{AGENT}"], capture_output=True
    )
    if loaded.returncode == 0:
        subprocess.run(["launchctl", "bootout", f"{domain}/{AGENT}"], check=True)
    subprocess.run(["launchctl", "bootstrap", domain, agent], check=True)
    # A first release, or one that changes the files' format, has no data until
    # the job runs.
    subprocess.run(["launchctl", "kickstart", f"{domain}/{AGENT}"], check=True)
    print(f"The job runs now, and every day at {HOUR}:00. Its log is {log}.")


if __name__ == "__main__":
    main()
