// What the relay's owner does with service/relay.py: blocks a computer, and
// lists what the computers used. The statements are the program's own.
import * as m from "../messages.js";
import { COMPUTERS_AT_ONCE, DAY, HOUR, KEPT_SECONDS, SECOND, VOUCH_SECONDS } from "../limits.js";
import { equal } from "./equal.js";
import { world } from "./outside.js";
import {
  advance,
  agreementTo,
  ask,
  block,
  connectComputer,
  connectDevice,
  Connection,
  database,
  eachMinute,
  eachSixHours,
  enrolled,
  household,
  joinDevice,
  NAME,
  newComputer,
  object,
  statements,
  vouch,
} from "./sides.js";
import { iPhone } from "./vendors.js";

const seconds = () => world.time / SECOND;
const refused = (code, until = 0) => ({ is: "refused", code, until });

const run = (statement, ...values) =>
  database()
    .prepare(statements()[statement])
    .bind(...values)
    .all();
const unblock = ({ id }) => run("UNBLOCK", id);

export async function a_block_reaches_an_open_connection_in_the_next_run() {
  const phone = await enrolled(iPhone());
  const { computer, connection } = await household(phone);
  const { device } = await joinDevice(computer, connection);
  await block(computer);
  await eachMinute();
  equal(await connection.closed(), m.BLOCKED);
  equal(await device.closed(), m.NOT_HERE);
  equal(await (await connectDevice(computer)).closed(), m.NOT_HERE);

  const refusedOne = await Connection.open(`/computer/${computer.id}`);
  const { challenge } = await refusedOne.next("challenge");
  refusedOne.send(m.PROOF, await computer.sign("bae relay computer", NAME, challenge));
  equal(await refusedOne.closed(), m.BLOCKED);

  await unblock(computer);
  await joinDevice(computer, await connectComputer(computer));
}

export async function a_block_that_a_newer_read_missed_reaches_the_next_run() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  await object(computer).readBefore(computer.id);
  equal(await connection.rest(), []);
  await eachMinute();
  equal(await connection.closed(), m.BLOCKED);
}

export async function a_block_is_read_when_a_device_connects() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  await block(computer);
  equal(await (await connectDevice(computer)).closed(), m.NOT_HERE);
  equal(await connection.closed(), m.BLOCKED);
}

export async function a_vouch_for_a_blocked_computer_is_renewed_and_none_is_made() {
  const phone = await enrolled(iPhone());
  const { computer } = await household(phone);
  await block(computer);
  await eachMinute();
  await advance(DAY);
  const ends = seconds() + VOUCH_SECONDS;
  equal(await ask(phone, m.RENEW, computer), { is: "vouched", ends });
  equal(await ask(phone, m.READ, computer), { is: "vouched", ends });
  const other = await enrolled(iPhone());
  equal(await ask(other, m.VOUCH, computer), refused(m.COMPUTER_NOT_CONNECTED));
}

export async function a_block_while_the_computer_decides_makes_no_vouch() {
  const phone = await enrolled(iPhone());
  const computer = await newComputer();
  const connection = await connectComputer(computer);
  const answer = ask(phone, m.VOUCH, computer);
  const asked = await connection.next("asked");
  await block(computer);
  connection.send(m.AGREE, await agreementTo(computer, asked));
  equal(await answer, refused(m.COMPUTER_NOT_CONNECTED));
}

export async function a_block_keeps_the_phones_place_while_it_lasts() {
  const phone = await enrolled(iPhone());
  const blocked = [];
  for (let made = 0; made < COMPUTERS_AT_ONCE; made += 1) {
    blocked.push((await household(phone)).computer);
  }
  for (const computer of blocked) await block(computer);
  // The vouches end, and the job deletes the old rows that nothing counts.
  await advance((VOUCH_SECONDS + KEPT_SECONDS) * SECOND);
  await eachSixHours();
  const sixth = await newComputer();
  const connection = await connectComputer(sixth);
  // No time: a block has no end.
  equal(await vouch(phone, sixth, connection), refused(m.FIVE_COMPUTERS));
  await unblock(blocked[0]);
  equal((await vouch(phone, sixth, connection)).is, "vouched");
}

export async function a_vouch_that_ended_before_the_block_keeps_no_place() {
  const phone = await enrolled(iPhone());
  const homes = [];
  for (let made = 0; made < COMPUTERS_AT_ONCE; made += 1) homes.push(await household(phone));
  const [{ computer, connection }] = homes;
  connection.send(m.END_AGREEMENT, Uint8Array.fromHex(phone.id));
  await connection.next("vouches");
  await advance(SECOND);
  await block(computer);
  const sixth = await newComputer();
  equal((await vouch(phone, sixth, await connectComputer(sixth))).is, "vouched");
}

export async function the_list_counts_no_computer_whose_vouch_ended_before_its_days() {
  const phone = await enrolled(iPhone());
  const { computer: old, connection } = await household(phone);
  const { computer } = await household(phone);
  connection.send(m.END_AGREEMENT, Uint8Array.fromHex(phone.id));
  await connection.next("vouches");
  await connection.next("agreement ended");
  await block(computer);
  const shared = async (days) => {
    const day = new Date(world.time - days * DAY).toISOString().slice(0, 10);
    const { results } = await run("COMPUTERS_USED", day);
    equal(results.some((row) => row.computer === old.id), false);
    return results.find((row) => row.computer === computer.id).shared;
  };
  await advance(29 * DAY);
  equal(await shared(30), 1);
  await advance(2 * DAY);
  equal(await shared(30), 0);
}

export async function the_list_shows_what_each_computer_used() {
  const phone = await enrolled(iPhone());
  const { computer, connection } = await household(phone);
  const { computer: shared } = await household(phone);
  const { device, stream } = await joinDevice(computer, connection);
  connection.grant(stream, 100);
  await device.next("grant");
  device.data(0, new Uint8Array(40));
  await connection.next("data");
  await advance(SECOND);
  await advance(HOUR);
  await block(shared);
  const day = new Date(world.time - DAY).toISOString().slice(0, 10);
  const { results } = await run("COMPUTERS_USED", day);
  const of = ({ id }) => results.find((row) => row.computer === id);
  equal(of(computer), {
    computer: computer.id,
    days: 1,
    opened: 1,
    most_opened: 1,
    most_open: 1,
    bytes: 40,
    most_bytes: 40,
    shared: 1,
    blocked: null,
  });
  equal([of(shared).bytes, of(shared).blocked], [0, seconds()]);
}
