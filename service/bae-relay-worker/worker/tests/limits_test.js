// The limits, and what the relay stores.
import unsafe from "workerd:unsafe";
import * as m from "../messages.js";
import {
  ANSWERS_A_MINUTE,
  BURST,
  COMPUTERS_AT_ONCE,
  COMPUTERS_IN_A_MONTH,
  DAY,
  DAY_BYTES,
  DEVICES,
  HOUR,
  MINUTE,
  MONTH_SECONDS,
  MOST_CREDIT,
  MOST_DATA,
  RATE,
  REQUESTS_AN_HOUR,
  SECOND,
  SILENCE,
  VOUCH_SECONDS,
} from "../limits.js";
import { network } from "../worker.js";
import relay from "../worker.js";
import { equal } from "./equal.js";
import { world } from "./outside.js";
import {
  advance,
  ask,
  connectComputer,
  connectDevice,
  Connection,
  database,
  enroll,
  enrolled,
  household,
  joinDevice,
  newComputer,
  object,
  PhoneConnection,
  storedOf,
  vouch,
} from "./sides.js";
import { iPhone } from "./vendors.js";

const seconds = () => world.time / SECOND;
const refused = (code, until = 0) => ({ is: "refused", code, until });

export async function a_sixth_computer_waits_for_a_place() {
  const phone = await enrolled(iPhone());
  const homes = [];
  for (let made = 0; made < COMPUTERS_AT_ONCE; made += 1) {
    homes.push(await household(phone));
    await advance(HOUR);
  }
  const sixth = await newComputer();
  const connection = await connectComputer(sixth);
  const until = seconds() + VOUCH_SECONDS - (COMPUTERS_AT_ONCE * HOUR) / SECOND;
  equal(await vouch(phone, sixth, connection), refused(m.FIVE_COMPUTERS, until));
  // A repeat for a computer that has a place takes none.
  equal((await vouch(phone, homes[4].computer, homes[4].connection)).is, "vouched");
  // A vouch whose agreement ended frees its place.
  homes[0].connection.send(m.END_AGREEMENT, Uint8Array.fromHex(phone.id));
  await homes[0].connection.next("vouches");
  equal((await vouch(phone, sixth, connection)).is, "vouched");
}

export async function an_eleventh_computer_in_30_days_waits_with_places_free() {
  const phone = await enrolled(iPhone());
  const began = seconds();
  let last;
  for (let made = 0; made < COMPUTERS_IN_A_MONTH; made += 1) {
    last = await household(phone);
    last.connection.send(m.END_AGREEMENT, Uint8Array.fromHex(phone.id));
    await last.connection.next("vouches");
    await last.connection.next("agreement ended");
    await advance(HOUR);
  }
  const eleventh = await newComputer();
  const connection = await connectComputer(eleventh);
  const wanted = refused(m.TEN_COMPUTERS, began + MONTH_SECONDS);
  equal(await vouch(phone, eleventh, connection), wanted);
  // A computer that counts already is no eleventh.
  equal((await vouch(phone, last.computer, last.connection)).is, "vouched");
  await advance((began + MONTH_SECONDS) * SECOND - world.time);
  equal((await vouch(phone, eleventh, connection)).is, "vouched");
}

export async function a_devices_connection_past_the_most_is_refused() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const joined = [];
  for (let made = 0; made < DEVICES; made += 1) {
    joined.push(await joinDevice(computer, connection));
  }
  equal(await (await connectDevice(computer)).closed(), m.TOO_MANY_DEVICES);
  equal(await joined[0].device.rest(), []);
  joined[0].device.close();
  await connection.next("ended");
  await joinDevice(computer, connection);
}

export async function streams_slow_down_at_the_rate_and_stay_open() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  // The relay's burst is full again after the household's first messages.
  await advance(10 * SECOND);
  const joined = [];
  for (let made = 0; made < DEVICES; made += 1) {
    joined.push(await joinDevice(computer, connection));
  }
  for (const { device, stream } of joined) {
    device.grant(0, MOST_CREDIT);
    connection.grant(stream, MOST_CREDIT);
  }
  const granted = async () => {
    let count = 0;
    for (const side of [connection, ...joined.map(({ device }) => device)]) {
      for (const message of await side.rest()) count += message.count;
    }
    return count;
  };
  const first = await granted();
  equal(first >= BURST && first < BURST + MOST_DATA, true);
  await advance(SECOND);
  const second = await granted();
  equal(second >= RATE - MOST_DATA && second <= RATE + MOST_DATA, true);
  // Each stream had a part, and all of the grants come in the end.
  await advance(10 * SECOND);
  equal(first + second + (await granted()), 2 * DEVICES * MOST_CREDIT);
}

export async function the_days_bytes_end_the_streams_until_the_next_day() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  await advance(DAY - (world.time % DAY));
  const day = new Date(world.time).toISOString().slice(0, 10);
  // A day that has 100 bytes left.
  await object(computer).used(day, DAY_BYTES - 100);
  const { device, stream } = await joinDevice(computer, connection);
  connection.grant(stream, 200);
  await device.next("grant");
  device.data(0, new Uint8Array(99));
  await connection.next("data");
  equal(await device.rest(), []);
  device.data(0, new Uint8Array(1));
  await connection.next("data");
  const until = seconds() + DAY / SECOND;
  equal(await connection.next("ended"), { is: "ended", stream, code: m.DAY_LIMIT, until });
  equal(await device.next("closed"), {
    is: "closed",
    code: m.DAY_LIMIT,
    reason: `day-limit ${until}`,
  });
  equal(await (await connectDevice(computer)).closed(), m.DAY_LIMIT);
  await advance(DAY);
  await joinDevice(computer, connection);
}

export async function a_phone_that_asks_too_often_hears_from_when() {
  const phone = await enrolled(iPhone());
  const computer = await newComputer();
  await advance(HOUR - (world.time % HOUR));
  const session = await PhoneConnection.open(phone);
  for (let made = 0; made < REQUESTS_AN_HOUR; made += 1) {
    equal((await session.ask(m.READ, computer)).code, m.NO_VOUCH);
  }
  const until = seconds() + HOUR / SECOND;
  equal(await session.ask(m.READ, computer), refused(m.TOO_MANY_REQUESTS, until));
  await advance(HOUR);
  equal((await ask(phone, m.READ, computer)).code, m.NO_VOUCH);
}

export async function a_connection_past_an_addresss_limit_reaches_no_object() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  world.counted = [];
  world.over = "connections";
  equal(await (await connectDevice(computer, "2001:db8::7")).closed(), m.TOO_MANY_CONNECTIONS);
  equal(world.counted, [["connections", "2001:db8:0:0"]]);
  equal(await connection.rest(), []);
  world.over = null;
  await joinDevice(computer, connection);
}

export async function an_enrollment_past_an_addresss_limit_gets_no_challenge() {
  world.counted = [];
  world.over = "enrollments";
  const connection = await Connection.open("/enroll", "192.0.2.7");
  equal(await connection.closed(), m.TOO_MANY_ENROLLMENTS);
  equal(world.counted, [
    ["connections", "192.0.2.7"],
    ["enrollments", "192.0.2.7"],
  ]);
}

export async function a_computer_that_says_too_much_about_phones_is_closed() {
  const connection = await connectComputer(await newComputer());
  const phone = new Uint8Array(32);
  for (let sent = 0; sent < ANSWERS_A_MINUTE; sent += 1) connection.send(m.END_AGREEMENT, phone);
  for (let sent = 0; sent < ANSWERS_A_MINUTE; sent += 1) await connection.next("agreement ended");
  await advance(MINUTE);
  connection.send(m.END_AGREEMENT, phone);
  await connection.next("agreement ended");
  for (let sent = 0; sent < ANSWERS_A_MINUTE; sent += 1) connection.send(m.DISAGREE, phone, phone);
  equal(await connection.closed(), m.BROKEN_MESSAGE);
}

export async function an_ipv6_address_counts_by_its_first_64_bits() {
  equal(network("192.0.2.7"), "192.0.2.7");
  equal(network("2001:db8:0:1:2:3:4:5"), "2001:db8:0:1");
  equal(network("2001:0db8::5"), "2001:db8:0:0");
  equal(network("::1"), "0:0:0:0");
}

export async function a_key_without_a_vouch_stores_nothing() {
  const computer = await newComputer();
  await (await connectDevice(computer)).closed();
  const connection = await connectComputer(computer);
  await (await connectDevice(computer)).closed();
  await advance(HOUR);
  equal(await storedOf(computer), []);
  connection.close();
  await advance(HOUR);
  equal(await storedOf(computer), []);
  const tables = ["vouch", "computer_day", "untold"].map((table) =>
    database().prepare(`SELECT 1 FROM ${table} WHERE computer = ?1`).bind(computer.id),
  );
  for (const { results } of await database().batch(tables)) equal(results, []);
}

export async function a_restart_leaves_no_vouches_of_a_computer_that_stays_away() {
  const { computer } = await household(await enrolled(iPhone()));
  equal(await storedOf(computer), ["vouches", "alarm"]);
  await unsafe.abortAllDurableObjects();
  equal(await storedOf(computer), ["alarm"]);
  await advance(VOUCH_SECONDS * SECOND);
  equal(await storedOf(computer), []);
}

export async function the_counts_of_a_day_reach_the_database_and_leave_the_object() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  const { device, stream } = await joinDevice(computer, connection);
  await joinDevice(computer, connection);
  connection.grant(stream, 100);
  await device.next("grant");
  device.data(0, new Uint8Array(30));
  await connection.next("data");
  device.grant(0, 100);
  await connection.next("grant");
  connection.data(stream, new Uint8Array(70));
  await device.next("data");
  const day = new Date(world.time).toISOString().slice(0, 10);
  const row = () =>
    database().prepare("SELECT * FROM computer_day WHERE computer = ?1").bind(computer.id).first();
  await advance(SECOND);
  // A write that fails is made again.
  world.failing = /INSERT INTO computer_day/;
  await advance(SILENCE);
  equal(await row(), null);
  world.failing = null;
  await advance(60 * SECOND);
  equal(await row(), {
    computer: computer.id,
    day,
    most_open: 2,
    opened: 2,
    to_computer: 30,
    to_devices: 70,
  });
  connection.close();
  await advance(DAY);
  await advance(DAY);
  equal(await storedOf(computer), []);
}

export async function other_requests_get_no_content() {
  const paths = ["/", "/enroll", `/device/${"0".repeat(64)}`, "/device/1", `/library/${"0".repeat(64)}`];
  for (const path of paths) {
    const answer = await relay.fetch(new Request(`https://relay.test${path}`), {});
    equal([answer.status, await answer.text()], [404, ""]);
  }
}

export async function an_enrollment_counts_no_request() {
  const phone = await iPhone();
  equal((await enroll(phone)).is, "enrolled");
  const { requests } = await database()
    .prepare("SELECT requests FROM phone WHERE id = ?1")
    .bind(phone.id)
    .first();
  equal(requests, 0);
}
