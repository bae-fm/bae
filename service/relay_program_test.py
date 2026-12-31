"""Tests of relay.py with an SQLite database in place of Cloudflare's."""

import contextlib
import io
import json
import sqlite3
import unittest
import unittest.mock
import urllib.error
from pathlib import Path

import relay

PACKAGE = Path(__file__).absolute().parent / "bae-relay-worker"
NOW = 1_800_000_000
TODAY = "2027-01-15"


class Cloudflare:
    """Cloudflare's API as far as relay.py calls it."""

    account = "account"

    def __init__(self):
        self.databases = {}
        self.fails = False

    def call(self, path, body=None):
        if self.fails:
            raise urllib.error.URLError("the test has the read fail")
        if body is None:
            return [{"name": name, "uuid": name} for name in self.databases]
        if "name" in body:
            self.databases[body["name"]] = sqlite3.connect(":memory:")
            self.databases[body["name"]].row_factory = sqlite3.Row
            return {"uuid": body["name"]}
        database = self.databases[path.split("/")[-2]]
        rows = database.execute(body["sql"], body["params"]).fetchall()
        return [{"results": [dict(row) for row in rows]}]


def key(digit):
    return digit * 64


def printed(act, *arguments):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        act(*arguments)
    return output.getvalue()


class RelayTest(unittest.TestCase):
    def setUp(self):
        self.cloudflare = Cloudflare()
        self.relay = relay.Relay(self.cloudflare, PACKAGE)
        self.relay.create()

    def use(self, computer, most_open, opened, count):
        self.relay.query(
            "INSERT INTO computer_day VALUES (?, ?, ?, ?, ?, 0)",
            computer,
            TODAY,
            most_open,
            opened,
            count,
        )

    def test_a_second_release_keeps_the_database(self):
        self.use(key("a"), 1, 1, 1)
        again = relay.Relay(self.cloudflare, PACKAGE)
        again.create()
        self.assertEqual(len(again.query("SELECT * FROM computer_day")), 1)

    def test_the_list_names_what_stands_out(self):
        self.use(key("a"), 2, 10, 7_000_000_000)
        self.use(key("b"), 15, 900, 5)
        self.use(key("c"), 1, 1, 1)
        self.relay.query("INSERT INTO phone VALUES ('phone', 'apple', '', 0, 0, 0, 0)")
        for computer in (key("d"), key("e")):
            self.use(computer, 1, 1, 1)
            self.relay.query("INSERT INTO vouch VALUES ('phone', ?, 1, ?, 0)", computer, NOW)
        printed(relay.block, self.relay, key("f"), False, NOW)
        listed = printed(relay.computers, self.relay, NOW)
        self.assertIn(f"{key('a')}  7.0 GB in a day\n", listed)
        self.assertIn(
            f"{key('b')}  15 connections open at once, 900 connections in a day\n", listed
        )
        self.assertNotIn(key("c"), listed)
        self.assertIn(f"{key('d')}  its phones vouched for 1 more\n", listed)
        self.assertIn(f"{key('f')}  blocked\n", listed)
        self.assertIn("5 of the 6 computers", listed)

    def test_a_block_is_added_once_and_removed(self):
        for _ in range(2):
            printed(relay.block, self.relay, key("a"), False, NOW)
        self.assertEqual(len(self.relay.query("SELECT * FROM block")), 1)
        printed(relay.block, self.relay, key("a"), True, NOW)
        self.assertEqual(self.relay.query("SELECT * FROM block"), [])

    def test_a_key_that_is_none_is_refused(self):
        with self.assertRaises(SystemExit):
            relay.block(self.relay, "abc", False, NOW)

    def test_a_failed_read_is_no_empty_list(self):
        self.cloudflare.fails = True
        with self.assertRaises(urllib.error.URLError):
            relay.computers(self.relay, NOW)

    def test_a_login_that_fails_is_told_as_a_failed_read(self):
        arguments = ["relay.py", "--package", str(PACKAGE / "wrangler.json"), "computers"]
        fails = unittest.mock.Mock(side_effect=urllib.error.URLError("no network"))
        with (
            unittest.mock.patch.object(relay, "log_in", fails),
            unittest.mock.patch.object(relay.Path, "mkdir"),
            unittest.mock.patch("sys.argv", arguments),
            self.assertRaises(SystemExit) as ended,
        ):
            relay.main()
        self.assertIn("did not read the computers", str(ended.exception))

    def test_a_release_names_each_empty_setting(self):
        def connect():
            self.fail("the release went on")

        with self.assertRaises(SystemExit) as ended:
            relay.release(PACKAGE, None, connect)
        for name in json.loads((PACKAGE / "wrangler.json").read_text())["vars"]:
            self.assertIn(name, str(ended.exception))

    def test_the_settings_take_the_forms_that_the_vendors_print(self):
        settings = {
            "RELAY_NAME": "relay.example",
            "APPLE_TEAM_ID": "TEAM123456",
            "ANDROID_CERTIFICATE_DIGEST": ":".join(["AB"] * 32),
        }
        values = relay.ready({"vars": settings})
        self.assertEqual(values["ANDROID_CERTIFICATE_DIGEST"], "ab" * 32)
        with self.assertRaises(SystemExit):
            relay.ready({"vars": settings | {"RELAY_NAME": "relay.bae.fm"}})


if __name__ == "__main__":
    unittest.main()
