"""Releases the storage service (spec/bae.md §10.2) from the source it is run
from: deploys its Worker with the settings in a file on this Mac.

    builds-next bazel run //service:release_storage
    builds-next bazel run //service:release_storage -- --name <name> --secrets <file>

The second form deploys the Worker under another name for a test, at that name's
address on workers.dev. It is a service of its own with its own libraries.

The file is JSON: `PERMIT_KEY`, the public half of the pair that signs the
permits, which `storage-permit make-key` prints; and for each region that has a
bucket, `BUCKET_EUROPE` and `BUCKET_UNITED_STATES`, an object with the bucket's
`endpoint`, `region`, `bucket`, `access_key_id` and `secret_access_key`.
"""

import argparse
import json
import sys
from pathlib import Path

# Python is isolated (release.sh), so it finds no module beside this file itself.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from release import Wrangler, raise_address_space  # noqa: E402

SECRETS = Path.home() / ".config/bae-plus/storage-service.json"
REGIONS = ("BUCKET_EUROPE", "BUCKET_UNITED_STATES")
BUCKET = {"endpoint", "region", "bucket", "access_key_id", "secret_access_key"}


def secrets(file):
    """The Worker's secrets, each a text, from the settings in `file`."""
    stated = json.loads(file.read_text())
    buckets = {region: stated[region] for region in REGIONS if region in stated}
    if "PERMIT_KEY" not in stated or not buckets or stated.keys() - {"PERMIT_KEY", *REGIONS}:
        raise SystemExit(
            f"{file} must have PERMIT_KEY and at least one of {' and '.join(REGIONS)}, "
            "and no other key"
        )
    for region, bucket in buckets.items():
        if bucket.keys() != BUCKET:
            fields = ", ".join(sorted(BUCKET))
            raise SystemExit(f"{region} in {file} must have exactly these fields: {fields}")
    return {"PERMIT_KEY": stated["PERMIT_KEY"]} | {
        region: json.dumps(bucket) for region, bucket in buckets.items()
    }


def named(settings, name, cloudflare):
    """The settings of the same Worker under another name, on workers.dev."""
    domain = cloudflare.call(f"/accounts/{cloudflare.account}/workers/subdomain")
    address = f"https://{name}.{domain['subdomain']}.workers.dev"
    settings = {key: value for key, value in settings.items() if key != "routes"}
    return settings | {"name": name, "workers_dev": True, "vars": {"ADDRESS": address}}


def main():
    parser = argparse.ArgumentParser()
    for argument in ("--module", "--worker", "--settings"):
        parser.add_argument(argument, required=True, type=Path)
    parser.add_argument("--secrets", type=Path, default=SECRETS)
    parser.add_argument("--name")
    arguments = parser.parse_args()
    settings = json.loads(arguments.settings.read_text())
    stated = secrets(arguments.secrets)

    raise_address_space()
    support = Path.home() / "Library/Application Support/bae-storage-service"
    support.mkdir(parents=True, exist_ok=True)
    wrangler = Wrangler(support)
    if arguments.name is not None:
        settings = named(settings, arguments.name, wrangler.cloudflare)

    wrangler.deploy(
        settings,
        {"bae_storage_worker.wasm": arguments.module, "worker.js": arguments.worker},
        stated,
    )
    print(f"The storage service is at {settings['vars']['ADDRESS']}")


if __name__ == "__main__":
    main()
