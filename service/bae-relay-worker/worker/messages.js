// The messages between the relay and its three kinds of caller, and the reasons
// it refuses or ends something with (spec/bae.md §12.4 to §12.6). A message is
// a byte for its kind and then its fields. Numbers have their high byte first.

export const PING = "ping";
export const PONG = "pong";

export const CHALLENGE = 1;
export const VOUCHES = 2;
export const AGREEMENT_ASKED = 3;
export const AGREEMENT_ENDED = 4;
export const OPENED = 5;
export const ENDED = 6;
export const REFUSED = 7;
export const ENROLLED = 8;
export const VOUCHED = 9;
export const AGREEMENT_NOT_ENDED = 10;

export const DATA = 16;
export const GRANT = 17;

export const PROOF = 32;
export const AGREE = 33;
export const DISAGREE = 34;
export const END_AGREEMENT = 35;
export const END_STREAM = 36;

export const ENROLL = 48;
export const VOUCH = 49;
export const RENEW = 50;
export const READ = 51;

// The bytes of a stream message before its bytes: the kind and the stream.
export const STREAM_HEAD = 5;

// A reason is the code that a connection closes with, or a field of a message.
export const FINISHED = 1000;
export const BROKEN_MESSAGE = 4000;
export const WRONG_PROOF = 4001;
export const TIME_UP = 4002;
export const REPLACED = 4003;
export const BLOCKED = 4004;
export const RELAY_FAILED = 4005;
export const TOO_MANY_CONNECTIONS = 4006;
export const NOT_HERE = 4010;
export const TOO_MANY_DEVICES = 4011;
export const DAY_LIMIT = 4012;
export const LAST_VOUCH_ENDED = 4013;
export const DEVICE_LOST = 4014;
export const TOO_MANY_ENROLLMENTS = 4020;
export const PLATFORM_OFF = 4021;
export const GOOGLE_COPY_OLD = 4022;
export const WRONG_ATTESTATION = 4023;
export const OTHER_APP = 4024;
export const DEVELOPMENT_APP = 4025;
export const PHONE_NOT_VERIFIED = 4026;
export const CERTIFICATE_REVOKED = 4027;
export const NOT_ENROLLED = 4030;
export const WRONG_SIGNATURE = 4031;
export const TOO_MANY_REQUESTS = 4032;
export const FIVE_COMPUTERS = 4033;
export const TEN_COMPUTERS = 4034;
export const COMPUTER_NOT_CONNECTED = 4035;
export const COMPUTER_DISAGREED = 4036;
export const COMPUTER_SILENT = 4037;
export const VOUCH_EXPIRED = 4038;
export const VOUCH_ENDED = 4039;
export const NO_VOUCH = 4040;

const NAMES = new Map([
  [FINISHED, "finished"],
  [BROKEN_MESSAGE, "broken-message"],
  [WRONG_PROOF, "wrong-proof"],
  [TIME_UP, "time-up"],
  [REPLACED, "replaced"],
  [BLOCKED, "blocked"],
  [RELAY_FAILED, "relay-failed"],
  [TOO_MANY_CONNECTIONS, "too-many-connections"],
  [NOT_HERE, "not-here"],
  [TOO_MANY_DEVICES, "too-many-devices"],
  [DAY_LIMIT, "day-limit"],
  [TOO_MANY_ENROLLMENTS, "too-many-enrollments"],
]);

// Close `socket` for the reason `code`. Its text is the reason's name, and
// after it the time from which the relay accepts again, if there is one.
export function close(socket, code, until = 0) {
  const name = NAMES.get(code);
  socket.close(code, until === 0 ? name : `${name} ${until}`);
}

// A message of `kind` with `fields`: an array of bytes, or a number and how many
// bytes it takes.
export function message(kind, ...fields) {
  const parts = fields.map((field) => (Array.isArray(field) ? number(...field) : field));
  const length = parts.reduce((sum, part) => sum + part.length, 1);
  const bytes = new Uint8Array(length);
  bytes[0] = kind;
  let at = 1;
  for (const part of parts) {
    bytes.set(part, at);
    at += part.length;
  }
  return bytes;
}

function number(value, length) {
  const bytes = new Uint8Array(8);
  new DataView(bytes.buffer).setBigUint64(0, BigInt(value));
  return bytes.subarray(8 - length);
}

export const refused = (code, until = 0) => message(REFUSED, [code, 2], [until, 8]);

export const newChallenge = () => crypto.getRandomValues(new Uint8Array(32));

export const hex = (bytes) => bytes.toHex();
export const unhex = (text) => Uint8Array.fromHex(text);

// The fields of a message.
export const view = (bytes) => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
