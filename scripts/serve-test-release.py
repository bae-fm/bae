#!/usr/bin/env python3
"""Stand in for GitHub in the desktop app's upgrade tests (upgrade-linux-app.sh,
upgrade-windows-app.ps1).

Serves over HTTPS the three requests of the app's updater
(apps/bae-gpui/src/updates/transport.rs): the list of releases, which has the one
release of the tag, that release's files, which are the files of the folder, and
the download of one of them.
"""

import argparse
import json
import ssl
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

REPOSITORY = "bae-fm/bae"
RELEASE_ID = 1


def handler(folder, tag):
    listing = f"/repos/{REPOSITORY}/releases"
    assets = f"{listing}/{RELEASE_ID}/assets"
    downloads = f"/{REPOSITORY}/releases/download/{tag}/"

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            path = urlsplit(self.path).path
            if path == listing:
                self.send_json([{"id": RELEASE_ID, "tag_name": tag, "draft": False, "prerelease": False}])
            elif path == assets:
                self.send_json([{"name": file.name, "size": file.stat().st_size} for file in folder.iterdir()])
            elif path.startswith(downloads) and (file := folder / path.removeprefix(downloads)).is_file():
                self.send_body("application/octet-stream", file.read_bytes())
            else:
                self.send_error(HTTPStatus.NOT_FOUND)

        def send_json(self, value):
            self.send_body("application/json", json.dumps(value).encode())

        def send_body(self, content_type, body):
            self.send_response(HTTPStatus.OK)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    return Handler


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--folder", type=Path, required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--certificate", type=Path, required=True)
    parser.add_argument("--key", type=Path, required=True)
    args = parser.parse_args()

    server = ThreadingHTTPServer(("127.0.0.1", 443), handler(args.folder, args.tag))
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(args.certificate, args.key)
    server.socket = context.wrap_socket(server.socket, server_side=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
