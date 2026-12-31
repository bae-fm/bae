// The phones of the tests: chains of certificates and statements as Apple's and
// Google's hardware makes them, signed with roots of the tests' own.
import { world } from "./outside.js";

const utf8 = (text) => new TextEncoder().encode(text);

export function join(...parts) {
  const bytes = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of parts) {
    bytes.set(part, at);
    at += part.length;
  }
  return bytes;
}

export const sha256 = async (bytes) =>
  new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));

// DER.
function der(tag, ...parts) {
  const body = join(...parts);
  const { length } = body;
  const size = length < 128
    ? [length]
    : length < 256 ? [0x81, length] : [0x82, length >> 8, length & 255];
  return join(tag, new Uint8Array(size), body);
}
const plain = (tag) => (...parts) => der(new Uint8Array([tag]), ...parts);
const sequence = plain(0x30);
const set = plain(0x31);
const octets = plain(0x04);
const bits = (bytes) => plain(0x03)(new Uint8Array([0]), bytes);
const integer = (bytes) =>
  plain(0x02)(bytes[0] > 127 ? join(new Uint8Array([0]), bytes) : bytes);
const small = (value) =>
  integer(value > 255 ? new Uint8Array([value >> 8, value & 255]) : new Uint8Array([value]));
const enumerated = (value) => plain(0x0a)(new Uint8Array([value]));
const boolean = (value) => plain(0x01)(new Uint8Array([value ? 255 : 0]));
const tagged = (number, ...parts) =>
  der(
    new Uint8Array(
      number < 31
        ? [0xa0 | number]
        : number < 128 ? [0xbf, number] : [0xbf, 0x80 | (number >> 7), number & 127],
    ),
    ...parts,
  );

function oid(text) {
  const [first, second, ...rest] = text.split(".").map(Number);
  const bytes = [first * 40 + second];
  for (const part of rest) {
    const groups = [part & 127];
    for (let left = Math.floor(part / 128); left > 0; left = Math.floor(left / 128)) {
      groups.unshift(0x80 | (left & 127));
    }
    bytes.push(...groups);
  }
  return plain(0x06)(new Uint8Array(bytes));
}

const time = (ms) =>
  plain(0x18)(utf8(`${new Date(ms).toISOString().replace(/[-:T]/g, "").slice(0, 14)}Z`));

const name = (common) => sequence(set(sequence(oid("2.5.4.3"), plain(0x0c)(utf8(common)))));

const KINDS = {
  p256: { key: { name: "ECDSA", namedCurve: "P-256" }, hash: "SHA-256", oid: "1.2.840.10045.4.3.2" },
  p384: { key: { name: "ECDSA", namedCurve: "P-384" }, hash: "SHA-384", oid: "1.2.840.10045.4.3.3" },
  rsa: {
    key: {
      name: "RSASSA-PKCS1-v1_5",
      modulusLength: 2048,
      publicExponent: new Uint8Array([1, 0, 1]),
      hash: "SHA-256",
    },
    hash: "SHA-256",
    oid: "1.2.840.113549.1.1.11",
  },
};

const newKey = (kind) => crypto.subtle.generateKey(KINDS[kind].key, true, ["sign", "verify"]);

async function sign(kind, key, bytes) {
  const { hash, key: algorithm } = KINDS[kind];
  const signature = new Uint8Array(
    await crypto.subtle.sign({ name: algorithm.name, hash }, key.privateKey, bytes),
  );
  if (kind === "rsa") return signature;
  const half = signature.length / 2;
  return sequence(...[signature.slice(0, half), signature.slice(half)].map((part) => {
    const start = part.findIndex((byte) => byte !== 0);
    return integer(part.slice(start));
  }));
}

const DAY = 86_400_000;

// A certificate of `key` that `issuer` signs, or that signs itself.
async function certify({ kind = "p256", key, subject, issuer, extension }) {
  const self = { kind, key, subject };
  const by = issuer ?? self;
  const algorithm = sequence(oid(KINDS[by.kind].oid));
  const number = join(new Uint8Array([1]), crypto.getRandomValues(new Uint8Array(15)));
  const fields = sequence(
    tagged(0, small(2)),
    integer(number),
    algorithm,
    name(by.subject),
    sequence(time(world.time - DAY), time(world.time + 3650 * DAY)),
    name(subject),
    new Uint8Array(await crypto.subtle.exportKey("spki", key.publicKey)),
    ...(extension === undefined ? [] : [tagged(3, sequence(extension))]),
  );
  const signature = await sign(by.kind, by.key, fields);
  // Google's list writes a serial number with no zeros before it.
  const written = number.toHex().replace(/^0+/, "");
  return { ...self, serial: written, der: sequence(fields, algorithm, bits(signature)) };
}

async function root(kind, subject) {
  return certify({ kind, key: await newKey(kind), subject });
}

const pem = ({ der: bytes }) =>
  `-----BEGIN CERTIFICATE-----\n${bytes.toBase64().replace(/.{64}/g, "$&\n")}\n-----END CERTIFICATE-----\n`;

const apple = {};
const google = {};

// Make the vendors' roots, and answer as Google does.
export async function makeVendors() {
  apple.root = await root("p384", "Apple's root");
  apple.issuer = await certify({
    kind: "p384",
    key: await newKey("p384"),
    subject: "Apple's issuer",
    issuer: apple.root,
  });
  world.appleRoot = pem(apple.root);
  google.rsa = await root("rsa", "Google's older root");
  google.p384 = await root("p384", "Google's newer root");
  google.other = await root("p384", "Google's newer root");
  world.google.root = JSON.stringify([pem(google.rsa), pem(google.p384)]);
  revoke();
}

// Have Google's list name the certificates with these serial numbers.
export function revoke(...serials) {
  const entries = serials.map((serial) => [serial, { status: "REVOKED" }]);
  world.google.status = JSON.stringify({ entries: Object.fromEntries(entries) });
}

export const APPLE_TEAM = "TEAM123456";
export const ANDROID_DIGEST = "ab".repeat(32);

// CBOR, for what a statement contains.
function cbor(value) {
  const head = (major, length) =>
    new Uint8Array(
      length < 24
        ? [(major << 5) | length]
        : length < 256
          ? [(major << 5) | 24, length]
          : [(major << 5) | 25, length >> 8, length & 255],
    );
  if (typeof value === "string") return join(head(3, utf8(value).length), utf8(value));
  if (value instanceof Uint8Array) return join(head(2, value.length), value);
  if (Array.isArray(value)) return join(head(4, value.length), ...value.map(cbor));
  const entries = Object.entries(value);
  return join(head(5, entries.length), ...entries.flatMap((entry) => entry.map(cbor)));
}

const uint32 = (value) =>
  new Uint8Array([value >>> 24, (value >> 16) & 255, (value >> 8) & 255, value & 255]);

// A phone's key, which its hardware attests and signs with. `statement` is the
// SHA-256 of the bytes that the attestation is for.
async function phoneKey() {
  const key = await newKey("p256");
  const point = new Uint8Array(await crypto.subtle.exportKey("raw", key.publicKey));
  return { key, id: (await sha256(point)).toHex() };
}

export async function iPhone({
  app = `${APPLE_TEAM}.fm.bae.bae`,
  environment = "appattest\0\0\0\0\0\0\0",
} = {}) {
  const { key, id } = await phoneKey();
  const about = await sha256(utf8(app));
  let counter = 0;
  return {
    id,
    platform: 1,
    async attest(statement) {
      const data = join(
        about,
        new Uint8Array([0x40]),
        uint32(0),
        utf8(environment),
        new Uint8Array([0, 32]),
        Uint8Array.fromHex(id),
      );
      const nonce = await sha256(join(data, statement));
      const extension = sequence(
        oid("1.2.840.113635.100.8.2"),
        octets(sequence(tagged(1, octets(nonce)))),
      );
      const leaf = await certify({ key, subject: id, issuer: apple.issuer, extension });
      return cbor({
        fmt: "apple-appattest",
        attStmt: { x5c: [leaf.der, apple.issuer.der], receipt: new Uint8Array(0) },
        authData: data,
      });
    },
    async sign(signed) {
      counter += 1;
      const data = join(about, new Uint8Array([0x40]), uint32(counter));
      const nonce = await sha256(join(data, await sha256(signed)));
      return cbor({ signature: await sign("p256", key, nonce), authenticatorData: data });
    },
    // A copy of the key signs with the same count.
    rewind() {
      counter -= 1;
    },
  };
}

export async function androidPhone({
  app = "fm.bae.app",
  signer = ANDROID_DIGEST,
  locked = true,
  verified = 0,
  under = "p384",
} = {}) {
  const issuer = await certify({
    key: await newKey("p256"),
    subject: "a phone's issuer",
    issuer: google[under],
  });
  let key;
  return {
    // Android makes a key for a challenge that it has: there is none before.
    id: null,
    platform: 2,
    serial: issuer.serial,
    async attest(statement) {
      const made = await phoneKey();
      key = made.key;
      this.id = made.id;
      const description = sequence(
        small(300),
        enumerated(1),
        small(300),
        enumerated(1),
        octets(statement),
        octets(),
        sequence(
          tagged(
            709,
            octets(
              sequence(
                set(sequence(octets(utf8(app)), small(1))),
                set(octets(Uint8Array.fromHex(signer))),
              ),
            ),
          ),
        ),
        sequence(
          tagged(1, set(small(2))),
          tagged(702, small(0)),
          tagged(
            704,
            sequence(octets(new Uint8Array(32)), boolean(locked), enumerated(verified), octets()),
          ),
        ),
      );
      const extension = sequence(oid("1.3.6.1.4.1.11129.2.1.17"), octets(description));
      const leaf = await certify({ key, subject: "a key", issuer, extension });
      return join(
        ...[leaf, issuer, google[under]].flatMap(({ der: bytes }) => [
          new Uint8Array([bytes.length >> 8, bytes.length & 255]),
          bytes,
        ]),
      );
    },
    sign: (signed) => sign("p256", key, signed),
  };
}
