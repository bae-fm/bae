// The phones that vouch for computers.
import * as m from "../messages.js";
import { AGREEMENT_TIME, DAY, MINUTE, SECOND, VOUCH_SECONDS } from "../limits.js";
import { equal } from "./equal.js";
import { world } from "./outside.js";
import {
  advance,
  agreementTo,
  ask,
  connectComputer,
  connectDevice,
  database,
  eachMinute,
  eachSixHours,
  enroll,
  enrolled,
  household,
  joinDevice,
  newComputer,
  object,
  PhoneConnection,
  vouch,
} from "./sides.js";
import { androidPhone, iPhone, revoke } from "./vendors.js";

const seconds = () => world.time / SECOND;
const refused = (code, until = 0) => ({ is: "refused", code, until });
const id = (phone) => Uint8Array.fromHex(phone.id);

const vouchesOf = async (phone) =>
  (await database().prepare("SELECT * FROM vouch WHERE phone = ?1").bind(phone.id).all()).results;

async function vouches(phone) {
  const computer = await newComputer();
  const connection = await connectComputer(computer);
  const ends = seconds() + VOUCH_SECONDS;
  equal(await vouch(phone, computer, connection), { is: "vouched", ends });
  equal(connection.vouches, [{ phone: phone.id, ends }]);
  equal(await ask(phone, m.READ, computer), { is: "vouched", ends });
  await joinDevice(computer, connection);
}

export const an_iphone_vouches = async () => vouches(await enrolled(iPhone()));
export const an_android_phone_vouches = async () => vouches(await enrolled(androidPhone()));

export async function a_signature_for_another_computer_is_refused() {
  const phone = await enrolled(iPhone());
  const [computer, other] = [await newComputer(), await newComputer()];
  const connection = await connectComputer(computer);
  equal(await ask(phone, m.VOUCH, computer, other), refused(m.WRONG_SIGNATURE));
  equal(await connection.rest(), []);
}

export async function a_phone_that_is_not_enrolled_hears_nothing_of_a_computer() {
  const computer = await newComputer();
  await connectComputer(computer);
  equal(await ask(await iPhone(), m.VOUCH, computer), refused(m.NOT_ENROLLED));
}

export async function a_copy_of_a_phones_key_is_refused() {
  const phone = await enrolled(iPhone());
  const { computer } = await household(phone);
  phone.rewind();
  equal(await ask(phone, m.READ, computer), refused(m.WRONG_SIGNATURE));
}

export async function a_computer_that_is_not_connected_is_named() {
  const phone = await enrolled(iPhone());
  equal(await ask(phone, m.VOUCH, await newComputer()), refused(m.COMPUTER_NOT_CONNECTED));
}

export async function a_wrong_agreement_makes_no_vouch() {
  const phone = await enrolled(iPhone());
  const [computer, other] = [await newComputer(), await newComputer()];
  const connection = await connectComputer(computer);
  const answer = ask(phone, m.VOUCH, computer);
  const asked = await connection.next("asked");
  connection.send(m.AGREE, await agreementTo(other, asked));
  equal(await connection.closed(), m.WRONG_PROOF);
  equal(await answer, refused(m.COMPUTER_NOT_CONNECTED));
  equal(await vouchesOf(phone), []);
}

export async function a_vouch_that_the_computer_refuses_drops_or_leaves_takes_no_place() {
  const phone = await enrolled(iPhone());
  const computer = await newComputer();
  let connection = await connectComputer(computer);

  let answer = ask(phone, m.VOUCH, computer);
  let asked = await connection.next("asked");
  connection.send(m.DISAGREE, id(phone), asked.challenge);
  equal(await answer, refused(m.COMPUTER_DISAGREED));

  answer = ask(phone, m.VOUCH, computer);
  await connection.next("asked");
  connection.close();
  equal(await answer, refused(m.COMPUTER_NOT_CONNECTED));

  connection = await connectComputer(computer);
  answer = ask(phone, m.VOUCH, computer);
  asked = await connection.next("asked");
  await advance(AGREEMENT_TIME);
  equal(await answer, refused(m.COMPUTER_SILENT));
  // An agreement that comes too late makes no vouch.
  connection.send(m.AGREE, await agreementTo(computer, asked));
  equal(await connection.rest(), []);
  equal(await vouchesOf(phone), []);
}

export async function a_late_answer_does_not_touch_the_next_question() {
  const phone = await enrolled(iPhone());
  const computer = await newComputer();
  const connection = await connectComputer(computer);
  const first = ask(phone, m.VOUCH, computer);
  const early = await connection.next("asked");
  await advance(AGREEMENT_TIME);
  equal(await first, refused(m.COMPUTER_SILENT));
  const second = ask(phone, m.VOUCH, computer);
  const later = await connection.next("asked");
  connection.send(m.AGREE, await agreementTo(computer, early));
  connection.send(m.DISAGREE, id(phone), early.challenge);
  equal(await connection.rest(), []);
  connection.send(m.AGREE, await agreementTo(computer, later));
  equal((await second).is, "vouched");
}

export async function streams_stay_until_the_last_vouch_ends() {
  const [one, two] = [await enrolled(iPhone()), await enrolled(androidPhone())];
  const { computer, connection } = await household(one);
  await advance(DAY);
  await vouch(two, computer, connection);
  equal(connection.vouches.length, 2);
  const { device, stream } = await joinDevice(computer, connection);

  await advance((VOUCH_SECONDS * SECOND) - DAY);
  equal((await connection.next("vouches")).vouches.map(({ phone }) => phone), [two.id]);
  equal(await device.rest(), []);

  await advance(DAY);
  equal((await connection.next("vouches")).vouches, []);
  equal(await connection.next("ended"), { is: "ended", stream, code: m.LAST_VOUCH_ENDED, until: 0 });
  equal(await device.closed(), m.NOT_HERE);
  equal(await connection.rest(), []);
}

export async function an_ended_agreement_leaves_the_other_phones_vouch() {
  const [one, two] = [await enrolled(iPhone()), await enrolled(androidPhone())];
  const { computer, connection } = await household(one);
  await vouch(two, computer, connection);
  const { device } = await joinDevice(computer, connection);
  connection.send(m.END_AGREEMENT, id(one));
  equal((await connection.next("vouches")).vouches.map(({ phone }) => phone), [two.id]);
  equal(await connection.next("agreement ended"), { is: "agreement ended", phone: one.id });
  equal(await device.rest(), []);
  equal(await ask(one, m.READ, computer), refused(m.VOUCH_ENDED));
  // A repeat is confirmed again.
  connection.send(m.END_AGREEMENT, id(one));
  await connection.next("agreement ended");

  connection.send(m.END_AGREEMENT, id(two));
  equal((await connection.next("vouches")).vouches, []);
  equal((await connection.next("ended")).code, m.LAST_VOUCH_ENDED);
  await connection.next("agreement ended");
  equal(await device.closed(), m.NOT_HERE);
}

export async function an_end_that_fails_is_named_and_repeated() {
  const phone = await enrolled(iPhone());
  const { computer, connection } = await household(phone);
  world.failing = /UPDATE vouch/;
  connection.send(m.END_AGREEMENT, id(phone));
  equal(await connection.next("agreement not ended"), {
    is: "agreement not ended",
    phone: phone.id,
  });
  world.failing = null;
  connection.send(m.END_AGREEMENT, id(phone));
  await connection.next("vouches");
  await connection.next("agreement ended");
}

export async function a_repeated_end_joins_the_one_under_way() {
  const phone = await enrolled(iPhone());
  const { connection } = await household(phone);
  const { promise, resolve } = Promise.withResolvers();
  world.before = () => promise;
  for (let sent = 0; sent < 5; sent += 1) connection.send(m.END_AGREEMENT, id(phone));
  // The relay takes the ends of two phones in their order, so this one is last.
  const last = new Uint8Array(32);
  connection.send(m.END_AGREEMENT, last);
  equal(await connection.rest(), []);
  resolve();
  equal((await connection.next("vouches")).vouches, []);
  equal((await connection.next("agreement ended")).phone, phone.id);
  equal((await connection.next("agreement ended")).phone, m.hex(last));
}

export async function an_end_after_a_new_agreement_is_no_repeat() {
  const phone = await enrolled(iPhone());
  const { computer, connection } = await household(phone);
  const [begun, goOn] = [Promise.withResolvers(), Promise.withResolvers()];
  world.before = () => {
    begun.resolve();
    return goOn.promise;
  };
  connection.send(m.END_AGREEMENT, id(phone));
  // The first end is under way as the phone asks again.
  await begun.promise;
  const answer = ask(phone, m.VOUCH, computer);
  const asked = await connection.next("asked");
  connection.send(m.AGREE, await agreementTo(computer, asked));
  connection.send(m.END_AGREEMENT, id(phone));
  equal(await connection.rest(), []);
  goOn.resolve();
  equal((await answer).is, "vouched");
  for (let ended = 0; ended < 2; ended += 1) {
    while ((await connection.next()).is !== "agreement ended");
  }
  equal(await ask(phone, m.READ, computer), refused(m.VOUCH_ENDED));
}

export async function an_agreement_and_its_end_apply_in_their_order() {
  const phone = await enrolled(iPhone());
  const computer = await newComputer();
  const connection = await connectComputer(computer);
  const answer = ask(phone, m.VOUCH, computer);
  const asked = await connection.next("asked");
  connection.send(m.AGREE, await agreementTo(computer, asked));
  connection.send(m.END_AGREEMENT, id(phone));
  equal((await answer).is, "vouched");
  equal((await connection.next("vouches")).vouches.length, 1);
  equal((await connection.next("vouches")).vouches, []);
  await connection.next("agreement ended");
}

export async function a_renewed_vouch_goes_on() {
  const phone = await enrolled(iPhone());
  const { computer, connection } = await household(phone);
  const { device } = await joinDevice(computer, connection);
  await advance(80 * DAY);
  const ends = seconds() + VOUCH_SECONDS;
  equal(await ask(phone, m.RENEW, computer), { is: "vouched", ends });
  equal((await connection.next("vouches")).vouches, [{ phone: phone.id, ends }]);
  await advance(80 * DAY);
  equal(await device.rest(), []);
  equal(await ask(phone, m.READ, computer), { is: "vouched", ends });
}

export async function a_vouch_that_ended_is_not_renewed() {
  const phone = await enrolled(iPhone());
  const never = await newComputer();
  equal(await ask(phone, m.RENEW, never), refused(m.NO_VOUCH));
  equal(await ask(phone, m.READ, never), refused(m.NO_VOUCH));

  const { computer, connection } = await household(phone);
  await advance(VOUCH_SECONDS * SECOND);
  await connection.next("vouches");
  // The job that deletes old rows leaves the reason for a while.
  await advance(DAY);
  await eachSixHours();
  equal(await ask(phone, m.RENEW, computer), refused(m.VOUCH_EXPIRED));
  equal((await vouch(phone, computer, connection)).is, "vouched");

  connection.send(m.END_AGREEMENT, id(phone));
  await connection.next("vouches");
  await connection.next("agreement ended");
  equal(await ask(phone, m.RENEW, computer), refused(m.VOUCH_ENDED));
  equal((await vouch(phone, computer, connection)).is, "vouched");
}

export async function a_revoked_phone_loses_its_vouches_and_makes_no_new_one() {
  const phone = await enrolled(androidPhone());
  const { computer, connection } = await household(phone);
  const { device } = await joinDevice(computer, connection);
  revoke(phone.serial);
  await eachSixHours();
  await eachMinute();
  equal((await connection.next("vouches")).vouches, []);
  equal((await connection.next("ended")).code, m.LAST_VOUCH_ENDED);
  equal(await device.closed(), m.NOT_HERE);
  for (const kind of [m.VOUCH, m.RENEW, m.READ]) {
    equal(await ask(phone, kind, computer), refused(m.CERTIFICATE_REVOKED));
  }
  equal(await enroll(phone), refused(m.CERTIFICATE_REVOKED));
}

export async function a_phone_revoked_while_the_computer_decides_makes_no_vouch() {
  const phone = await enrolled(androidPhone());
  const computer = await newComputer();
  const connection = await connectComputer(computer);
  const answer = ask(phone, m.VOUCH, computer);
  const asked = await connection.next("asked");
  revoke(phone.serial);
  await eachSixHours();
  connection.send(m.AGREE, await agreementTo(computer, asked));
  equal(await answer, refused(m.CERTIFICATE_REVOKED));
}

export async function a_revocation_that_stops_partway_goes_on_in_the_next_run() {
  const phone = await enrolled(androidPhone());
  const { connection } = await household(phone);
  revoke(phone.serial);
  // The database fails: the run changes nothing, and says so.
  world.failing = /UPDATE phone SET revoked/;
  let failed = false;
  await eachSixHours().catch(() => {
    failed = true;
  });
  equal(failed, true);
  world.failing = null;
  equal((await vouchesOf(phone))[0].ends > seconds(), true);
  await eachSixHours();
  // The object cannot read the change, and hears of it in the next run.
  world.failing = /FROM vouch WHERE computer/;
  await eachMinute();
  equal(await connection.rest(), []);
  world.failing = null;
  await eachMinute();
  equal((await connection.next("vouches")).vouches, []);
}

export async function a_step_of_a_vouch_that_fails_is_named_and_repeated() {
  const phone = await enrolled(iPhone());
  const computer = await newComputer();
  const connection = await connectComputer(computer);
  world.failing = /INSERT INTO vouch/;
  equal(await vouch(phone, computer, connection), refused(m.RELAY_FAILED));
  equal(await vouchesOf(phone), []);
  // The row is written, and the answer is lost.
  world.failing = null;
  world.lost = /INSERT INTO vouch/;
  equal(await vouch(phone, computer, connection), refused(m.RELAY_FAILED));
  world.lost = null;
  const written = await vouchesOf(phone);
  equal(written.length, 1);
  equal(await ask(phone, m.READ, computer), { is: "vouched", ends: written[0].ends });
  await eachMinute();
  equal((await connection.next("vouches")).vouches.length, 1);

  world.failing = /UPDATE phone/;
  equal(await ask(phone, m.RENEW, computer), refused(m.RELAY_FAILED));
  world.failing = null;
  await advance(MINUTE);
  const ends = seconds() + VOUCH_SECONDS;
  equal(await ask(phone, m.RENEW, computer), { is: "vouched", ends });
  await connection.next("vouches");
  equal((await vouchesOf(phone)).length, 1);
}

export async function a_failed_read_is_not_told_as_no_vouch() {
  const phone = await enrolled(iPhone());
  const { computer, connection } = await household(phone);
  const { device } = await joinDevice(computer, connection);
  world.failing = /FROM vouch WHERE computer/;
  equal(await (await connectDevice(computer)).closed(), m.RELAY_FAILED);
  equal(await device.rest(), []);

  // Streams go on until the date that the object knows, and end by name then.
  await advance(VOUCH_SECONDS * SECOND);
  equal(await device.closed(), m.RELAY_FAILED);
  equal((await connection.next("ended")).code, m.RELAY_FAILED);
  world.failing = null;
  await advance(MINUTE);
  equal((await connection.next("vouches")).vouches, []);

  const other = await newComputer();
  world.failing = /FROM vouch WHERE computer/;
  let failed = "";
  await connectComputer(other).catch((error) => {
    failed = error.message;
  });
  equal(failed.includes(`"code":${m.RELAY_FAILED}`), true);
}

export async function a_phone_asks_more_than_once_on_one_connection() {
  const phone = await enrolled(iPhone());
  const { computer } = await household(phone);
  const session = await PhoneConnection.open(phone);
  equal((await session.ask(m.READ, computer)).is, "vouched");
  equal((await session.ask(m.RENEW, computer)).is, "vouched");
  await advance(2 * MINUTE);
  equal(await session.connection.closed(), m.TIME_UP);
  equal(await object(computer).tell(), undefined);
}
