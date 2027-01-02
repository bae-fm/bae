"""Releases the catalog service (spec/bae.md §10.1) from the source it is run from:
creates the buckets that are missing, deploys the Worker that answers requests
and the one that updates the data, with the image of its container, and starts
an update.

    builds-next bazel run //service:release [-- --again]

With `--again` the update builds each catalog's newest dump although the service
has it. Before the first release of the job's Worker, give it the address that
its emails go to: `wrangler secret put EMAIL_TO --name bae-mirror-job`.
"""

import argparse
import base64
import gzip
import hashlib
import io
import json
import os
import resource
import shutil
import subprocess
import tarfile
import tempfile
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

WRANGLER = "wrangler@4.172.1"
API = "https://api.cloudflare.com/client/v4"
REGISTRY = "registry.cloudflare.com"
MANIFEST = "application/vnd.oci.image.manifest.v1+json"


def program(name):
    path = shutil.which(name)
    if path is None:
        raise SystemExit(f"{name} is not on the PATH")
    return path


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

    def has_secret(self, worker, name):
        """Whether the Worker `worker` has the secret `name`."""
        try:
            path = f"/accounts/{self.account}/workers/scripts/{worker}/secrets"
            return any(secret["name"] == name for secret in self.call(path))
        except urllib.error.HTTPError as error:
            if error.code != 404:
                raise
            return False

    def has_updated(self, job):
        """Whether the job's Worker `job` was deployed before, with the object
        that runs its updates."""
        path = f"/accounts/{self.account}/workers/durable_objects/namespaces"
        return any(
            space["script"] == job for space in self.call(path + "?per_page=1000")
        )


class Wrangler:
    """Cloudflare's program, installed in the folder `support`."""

    def __init__(self, support):
        subprocess.run(
            [program("npm"), "install", "--prefix", support / "wrangler", WRANGLER],
            check=True,
        )
        self.node = program("node")
        self.package = support / "wrangler/node_modules/wrangler"
        self.environment = dict(os.environ)
        token = self.printed("auth", "token").split()[-1]
        self.cloudflare = Cloudflare(token, os.environ.get("CLOUDFLARE_ACCOUNT_ID"))
        self.environment["CLOUDFLARE_ACCOUNT_ID"] = self.cloudflare.account

    def command(self, *arguments):
        return [self.node, str(self.package / "bin/wrangler.js"), *arguments]

    def printed(self, *arguments):
        return subprocess.run(
            self.command(*arguments),
            env=self.environment,
            stdout=subprocess.PIPE,
            text=True,
            check=True,
        ).stdout

    def deploy(self, settings, files, secrets=None):
        """Deploy the Worker with `settings` and `files`, by their names. Its
        `secrets`, by their names, go to wrangler through a pipe and to no
        file."""
        command, stated = self.command("deploy"), None
        if secrets is not None:
            command += ["--secrets-file", "/dev/stdin"]
            stated = json.dumps(secrets)
        with tempfile.TemporaryDirectory() as staged:
            for name, source in files.items():
                shutil.copyfile(source, Path(staged) / name)
            (Path(staged) / "wrangler.json").write_text(json.dumps(settings))
            subprocess.run(
                command,
                input=stated,
                text=True,
                cwd=staged,
                env=self.environment,
                check=True,
            )

    def call_job(self, script, job, method, *arguments):
        """Call `method` of the job's Worker `job`, which no address on the
        internet reaches."""
        settings = {
            "name": "release",
            "compatibility_date": "2026-12-01",
            "services": [
                {
                    "binding": "RELEASE",
                    "service": job,
                    "entrypoint": "Release",
                    "remote": True,
                }
            ],
        }
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "wrangler.json"
            path.write_text(json.dumps(settings))
            answer = subprocess.run(
                [
                    self.node,
                    script.resolve(),
                    self.package / "wrangler-dist/cli.js",
                    path,
                    method,
                    *map(json.dumps, arguments),
                ],
                env=self.environment,
                stdout=subprocess.PIPE,
                text=True,
                check=True,
            ).stdout
        return json.loads(answer.splitlines()[-1])


class Registry:
    """Cloudflare's registry of images, in the repository `name`."""

    def __init__(self, wrangler, name):
        login = json.loads(
            wrangler.printed(
                "containers",
                "registries",
                "credentials",
                REGISTRY,
                "--push",
                "--json",
            )
        )
        pair = f"{login['username']}:{login['password']}".encode()
        self.authorization = "Basic " + base64.b64encode(pair).decode()
        self.repository = f"{wrangler.cloudflare.account}/{name}"

    def call(self, method, url, data=None, kind="application/octet-stream"):
        request = urllib.request.Request(
            url,
            data=data,
            method=method,
            headers={"Authorization": self.authorization, "Content-Type": kind},
        )
        with urllib.request.urlopen(request) as response:
            return response.headers

    def push_blob(self, data):
        """Store `data`, and give how a manifest names it."""
        digest = "sha256:" + hashlib.sha256(data).hexdigest()
        address = f"https://{REGISTRY}/v2/{self.repository}/blobs/"
        upload = self.call("POST", address + "uploads/", b"")["Location"]
        upload = urllib.parse.urljoin(address, upload)
        separator = "&" if "?" in upload else "?"
        self.call("PUT", f"{upload}{separator}digest={digest}", data)
        return {"digest": digest, "size": len(data)}

    def push(self, files):
        """Store an image for x86-64 Linux with `files`, by their paths in it.
        Gives the image's reference."""
        layer = io.BytesIO()
        with tarfile.open(fileobj=layer, mode="w") as archive:
            for path, source in files.items():
                entry = tarfile.TarInfo(path)
                data = source.read_bytes()
                entry.size = len(data)
                entry.mode = 0o755
                archive.addfile(entry, io.BytesIO(data))
        unpacked = layer.getvalue()
        config = {
            "architecture": "amd64",
            "os": "linux",
            "config": {"Entrypoint": ["/catalog-job"]},
            "rootfs": {
                "type": "layers",
                "diff_ids": ["sha256:" + hashlib.sha256(unpacked).hexdigest()],
            },
        }
        manifest = json.dumps(
            {
                "schemaVersion": 2,
                "mediaType": MANIFEST,
                "config": {
                    "mediaType": "application/vnd.oci.image.config.v1+json",
                    **self.push_blob(json.dumps(config).encode()),
                },
                "layers": [
                    {
                        "mediaType": "application/vnd.oci.image.layer.v1.tar+gzip",
                        **self.push_blob(gzip.compress(unpacked, mtime=0)),
                    }
                ],
            }
        ).encode()
        digest = hashlib.sha256(manifest).hexdigest()
        address = f"https://{REGISTRY}/v2/{self.repository}/manifests/{digest[:12]}"
        self.call("PUT", address, manifest, MANIFEST)
        return f"{REGISTRY}/{self.repository}@sha256:{digest}"


def raise_address_space():
    """Wrangler's runtime reserves more address space than a shell may allow."""
    _, most = resource.getrlimit(resource.RLIMIT_AS)
    resource.setrlimit(resource.RLIMIT_AS, (most, most))


def container_files(arguments):
    """The files of the job's container, by their paths in it."""
    files = {
        "catalog-job": arguments.job,
        "etc/ssl/certs/ca-certificates.crt": arguments.certificates,
    }
    for library in arguments.libraries:
        loader = library.name.startswith("ld-")
        folder = "lib64" if loader else "lib/x86_64-linux-gnu"
        files[f"{folder}/{library.name}"] = library
    return files


def main():
    parser = argparse.ArgumentParser()
    for argument in (
        "--module",
        "--worker",
        "--settings",
        "--job",
        "--certificates",
        "--job-worker",
        "--job-settings",
        "--call",
    ):
        parser.add_argument(argument, required=True, type=Path)
    parser.add_argument("--libraries", required=True, type=Path, nargs="+")
    parser.add_argument("--again", action="store_true")
    arguments = parser.parse_args()
    settings = json.loads(arguments.settings.read_text())
    job_settings = json.loads(arguments.job_settings.read_text())
    job = job_settings["name"]

    raise_address_space()
    support = Path.home() / "Library/Application Support/bae-catalog-service"
    support.mkdir(parents=True, exist_ok=True)
    wrangler = Wrangler(support)
    cloudflare = wrangler.cloudflare

    if not cloudflare.has_secret(job, "EMAIL_TO"):
        raise SystemExit(
            f"{job} has no address for its emails: wrangler secret put EMAIL_TO --name {job}"
        )
    # A change of the files' format that is deployed during an update would have
    # the update's checks fail.
    if cloudflare.has_updated(job) and wrangler.call_job(
        arguments.call, job, "running"
    ):
        raise SystemExit("An update is running. Release after it ends.")

    for bucket in settings["r2_buckets"]:
        # `DATA` is the primary copy, and `DATA_<REGION>` the one in that region.
        region = bucket["binding"].partition("_")[2].lower()
        cloudflare.create_bucket(bucket["bucket_name"], region or None)

    image = Registry(wrangler, job).push(container_files(arguments))
    job_settings["containers"][0]["images"]["job"]["image"] = image
    # The job fills the buckets that the service reads, and looks releases up at
    # the service's address.
    job_settings["r2_buckets"] = settings["r2_buckets"]
    job_settings["vars"]["SERVICE"] = "https://" + settings["routes"][0]["pattern"]

    # Both are deployed before the update starts, which looks releases up in the
    # service. After a change of the files' format the service therefore fails
    # each catalog's requests until the update has switched that catalog.
    wrangler.deploy(
        settings,
        {"bae_catalog_worker.wasm": arguments.module, "worker.js": arguments.worker},
    )
    wrangler.deploy(job_settings, {"worker.js": arguments.job_worker})

    why = wrangler.call_job(arguments.call, job, "start", arguments.again)
    if why is not None:
        raise SystemExit(f"Both Workers are deployed, and no update started. {why}")
    print("An update runs now. Its log is the newest object under runs/ in")
    print(f"the bucket {settings['r2_buckets'][0]['bucket_name']}.")


if __name__ == "__main__":
    main()
