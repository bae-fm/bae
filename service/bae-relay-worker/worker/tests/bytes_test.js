// The bytes between a computer and its devices, and what ends them.
import unsafe from "workerd:unsafe";
import * as m from "../messages.js";
import { MOST_CREDIT, MOST_DATA, PROOF_TIME, SECOND, SILENCE } from "../limits.js";
import { equal } from "./equal.js";
import { world } from "./outside.js";
import {
  advance,
  connectComputer,
  connectDevice,
  Connection,
  enrolled,
  household,
  joinDevice,
  NAME,
  newComputer,
  object,
} from "./sides.js";
import { iPhone } from "./vendors.js";

const text = ({ bytes }) => new TextDecoder().decode(bytes);

export async function two_devices_have_a_stream_each() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const one = await joinDevice(computer, connection);
  const two = await joinDevice(computer, connection);
  for (const { device, stream } of [one, two]) {
    connection.grant(stream, 100);
    equal((await device.next("grant")).count, 100);
    device.grant(0, 200);
    equal(await connection.next("grant"), { is: "grant", stream, count: 200 });
    device.data(0, `to the computer ${stream}`);
    const came = await connection.next("data");
    equal([came.stream, text(came)], [stream, `to the computer ${stream}`]);
    connection.data(stream, `to the device ${stream}`);
    equal(text(await device.next("data")), `to the device ${stream}`);
  }
  one.device.close();
  equal(await connection.next("ended"), {
    is: "ended",
    stream: one.stream,
    code: m.FINISHED,
    until: 0,
  });
  connection.endStream(two.stream);
  equal(await two.device.closed(), m.FINISHED);
  // The computer hears of no end that it asked for.
  equal(await connection.rest(), []);
}

export async function a_slow_device_holds_up_no_other() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const slow = await joinDevice(computer, connection);
  const other = await joinDevice(computer, connection);
  slow.device.grant(0, 1000);
  equal((await connection.next("grant")).count, 1000);
  connection.data(slow.stream, new Uint8Array(1000));
  // The slow device grants no more, and the other's bytes go on.
  other.device.grant(0, 3 * MOST_DATA);
  equal((await connection.next("grant")).count, 3 * MOST_DATA);
  for (let sent = 0; sent < 3; sent += 1) {
    connection.data(other.stream, new Uint8Array(MOST_DATA));
    equal((await other.device.next("data")).bytes.length, MOST_DATA);
  }
}

export async function bytes_without_a_grant_end_the_senders_connection() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device, stream } = await joinDevice(computer, connection);
  connection.grant(stream, 10);
  await device.next("grant");
  device.data(0, new Uint8Array(11));
  equal(await device.closed(), m.BROKEN_MESSAGE);
  equal((await connection.next("ended")).code, m.BROKEN_MESSAGE);
}

export async function a_grant_past_the_most_credit_ends_the_connection() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device } = await joinDevice(computer, connection);
  device.grant(0, MOST_CREDIT);
  device.grant(0, 1);
  equal(await device.closed(), m.BROKEN_MESSAGE);
}

export async function a_device_hears_not_here_when_the_computer_drops() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device } = await joinDevice(computer, connection);
  connection.close();
  equal(await device.closed(), m.NOT_HERE);
  equal(await (await connectDevice(computer)).closed(), m.NOT_HERE);
}

export async function a_device_hears_not_here_without_a_vouch_or_a_computer() {
  const computer = await newComputer();
  equal(await (await connectDevice(computer)).closed(), m.NOT_HERE);
  const connection = await connectComputer(computer);
  equal(connection.vouches, []);
  equal(await (await connectDevice(computer)).closed(), m.NOT_HERE);
  equal(await connection.rest(), []);
}

async function prove(computer, sign) {
  const connection = await Connection.open(`/computer/${computer.id}`);
  const { challenge } = await connection.next("challenge");
  connection.send(m.PROOF, await sign(challenge));
  return connection.closed();
}

export async function a_proof_of_another_key_is_refused() {
  const [computer, other] = [await newComputer(), await newComputer()];
  const label = "bae relay computer";
  equal(await prove(computer, (challenge) => other.sign(label, NAME, challenge)), m.WRONG_PROOF);
}

export async function a_proof_for_another_relay_is_refused() {
  const computer = await newComputer();
  const label = "bae relay computer";
  const sign = (challenge) => computer.sign(label, "other.test", challenge);
  equal(await prove(computer, sign), m.WRONG_PROOF);
}

export async function a_challenge_proves_a_key_once() {
  const computer = await newComputer();
  const label = "bae relay computer";
  let first;
  const sign = async (challenge) => {
    first ??= await computer.sign(label, NAME, challenge);
    return first;
  };
  const connection = await Connection.open(`/computer/${computer.id}`);
  const { challenge } = await connection.next("challenge");
  connection.send(m.PROOF, await sign(challenge));
  await connection.next("vouches");
  equal(await prove(computer, sign), m.WRONG_PROOF);
  connection.send(m.PROOF, first);
  equal(await connection.closed(), m.BROKEN_MESSAGE);
}

export async function a_proof_that_comes_too_late_is_refused() {
  const computer = await newComputer();
  const connection = await Connection.open(`/computer/${computer.id}`);
  const { challenge } = await connection.next("challenge");
  await advance(PROOF_TIME);
  connection.send(m.PROOF, await computer.sign("bae relay computer", NAME, challenge));
  equal(await connection.closed(), m.TIME_UP);
}

export async function a_connection_without_a_proof_ends_when_the_next_comes() {
  const computer = await newComputer();
  const idle = await Connection.open(`/computer/${computer.id}`);
  await idle.next("challenge");
  await advance(PROOF_TIME);
  await connectComputer(computer);
  equal(await idle.closed(), m.TIME_UP);
}

export async function a_newer_connection_replaces_the_older() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device } = await joinDevice(computer, connection);
  const newer = await connectComputer(computer);
  equal(newer.vouches, connection.vouches);
  equal(await connection.closed(), m.REPLACED);
  equal(await device.closed(), m.REPLACED);
  await joinDevice(computer, newer);
}

export async function a_change_read_as_the_computer_connects_keeps_its_vouches() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  connection.close();
  await object(computer).readTwice();
  const again = await connectComputer(computer);
  equal(again.vouches, connection.vouches);
  await joinDevice(computer, again);
}

export async function an_unproved_connection_replaces_nothing() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device } = await joinDevice(computer, connection);
  const other = await newComputer();
  const label = "bae relay computer";
  await prove(computer, (challenge) => other.sign(label, NAME, challenge));
  equal(await device.rest(), []);
  equal(await connection.rest(), []);
}

export async function bytes_pass_after_hibernation() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device, stream } = await joinDevice(computer, connection);
  connection.grant(stream, 10);
  await device.next("grant");
  device.data(0, "1234");
  await connection.next("data");
  await advance(SECOND);
  await unsafe.evictAllDurableObjects({ webSockets: "hibernate" });
  // Six bytes of the grant are left.
  device.data(0, "567890");
  equal(text(await connection.next("data")), "567890");
  device.grant(0, 5);
  equal(await connection.next("grant"), { is: "grant", stream, count: 5 });
  equal((await joinDevice(computer, connection)).stream, stream + 1);
  device.data(0, "1");
  equal(await device.closed(), m.BROKEN_MESSAGE);
}

export async function a_restart_ends_the_connections_and_both_sides_return() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device } = await joinDevice(computer, connection);
  await advance(SECOND);
  await unsafe.abortAllDurableObjects();
  // The runtime closes with no code of the relay's.
  for (const side of [connection, device]) equal((await side.closed()) < 4000, true);
  const again = await connectComputer(computer);
  equal(again.vouches, connection.vouches);
  await joinDevice(computer, again);
}

export async function a_silent_computer_is_gone_for_the_next_device() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  await advance(SECOND);
  world.silent = (kept) => kept.stream === undefined;
  world.time += SILENCE;
  equal(await (await connectDevice(computer)).closed(), m.NOT_HERE);
  equal(await connection.closed(), m.TIME_UP);
}

export async function a_silent_device_loses_its_stream() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device, stream } = await joinDevice(computer, connection);
  await advance(SECOND);
  world.silent = (kept) => kept.stream !== undefined;
  await advance(SILENCE);
  equal(await connection.next("ended"), { is: "ended", stream, code: m.DEVICE_LOST, until: 0 });
  equal(await device.closed(), m.TIME_UP);
}
