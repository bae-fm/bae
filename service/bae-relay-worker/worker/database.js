// The relay's statements over its database, D1 (service/relay/schema.sql). Times are seconds
// since 1970. A batch is one transaction.
import {
  COMPUTERS_AT_ONCE,
  COMPUTERS_IN_A_MONTH,
  GOOGLE_SECONDS,
  HOUR,
  KEPT_SECONDS,
  MONTH_SECONDS,
  REQUESTS_AN_HOUR,
  SECOND,
  VOUCH_SECONDS,
} from "./limits.js";
import {
  CERTIFICATE_REVOKED,
  COMPUTER_NOT_CONNECTED,
  FIVE_COMPUTERS,
  GOOGLE_COPY_OLD,
  NO_VOUCH,
  NOT_ENROLLED,
  TEN_COMPUTERS,
  TOO_MANY_REQUESTS,
  VOUCH_ENDED,
  VOUCH_EXPIRED,
  WRONG_SIGNATURE,
} from "./messages.js";
import { now } from "./outside.js";

const HOUR_SECONDS = HOUR / SECOND;

// The time now, as the database counts it.
export const seconds = () => Math.floor(now() / SECOND);

// A block of a vouch's computer that was set while the vouch was valid keeps the
// phone's place for as long as the block lasts.
const BLOCK_KEEPS_ITS_PLACE = `EXISTS (
  SELECT 1 FROM block WHERE block.computer = vouch.computer AND vouch.ends > block.since)`;

// Whether a vouch takes one of its phone's places at the time ?3.
const TAKES_A_PLACE = `(vouch.ends > ?3 OR ${BLOCK_KEEPS_ITS_PLACE})`;

// What the database says of a computer: whether it is blocked, its valid
// vouches, and the last change that its object has yet to read, or null.
export async function computer(db, name, time) {
  const [vouches, blocks, changes] = await db.batch([
    db
      .prepare("SELECT phone, ends FROM vouch WHERE computer = ?1 AND ends > ?2 ORDER BY phone")
      .bind(name, time),
    db.prepare("SELECT 1 FROM block WHERE computer = ?1").bind(name),
    db.prepare("SELECT max(id) AS last FROM untold WHERE computer = ?1").bind(name),
  ]);
  return {
    vouches: vouches.results,
    blocked: blocks.results.length > 0,
    change: changes.results[0].last,
  };
}

// The object of `name` has read the rows after the change `last`.
export const told = (db, name, last) =>
  db.prepare("DELETE FROM untold WHERE computer = ?1 AND id <= ?2").bind(name, last).run();

// The computers whose objects have yet to read a change, the oldest first.
export async function untold(db, most) {
  const { results } = await db
    .prepare("SELECT computer FROM untold GROUP BY computer ORDER BY min(id) LIMIT ?1")
    .bind(most)
    .all();
  return results.map((row) => row.computer);
}

// Vouch: the row, with both limits checked in the statement that writes it. A
// repeat for a vouch that is valid keeps the day it began. The answer has
// `ends`, or `refused` and `until`.
export async function vouch(db, phone, name, time) {
  const [written, phones, blocks, others] = await db.batch([
    db
      .prepare(
        `INSERT INTO vouch (phone, computer, vouched_at, ends, agreement_ended)
         SELECT ?1, ?2, ?3, ?3 + ${VOUCH_SECONDS}, 0
         WHERE EXISTS (SELECT 1 FROM phone WHERE id = ?1 AND revoked = 0)
           AND NOT EXISTS (SELECT 1 FROM block WHERE computer = ?2)
           AND (SELECT count(*) FROM vouch
                WHERE phone = ?1 AND computer <> ?2 AND ${TAKES_A_PLACE}) < ${COMPUTERS_AT_ONCE}
           AND (EXISTS (SELECT 1 FROM vouch WHERE phone = ?1 AND computer = ?2 AND ends > ?3)
             OR (SELECT count(*) FROM vouch
                 WHERE phone = ?1 AND computer <> ?2 AND vouched_at > ?3 - ${MONTH_SECONDS})
                < ${COMPUTERS_IN_A_MONTH})
         ON CONFLICT (phone, computer) DO UPDATE SET
           vouched_at = CASE WHEN vouch.ends > ?3 THEN vouch.vouched_at ELSE ?3 END,
           ends = excluded.ends,
           agreement_ended = 0
         RETURNING ends`,
      )
      .bind(phone, name, time),
    db.prepare("SELECT revoked FROM phone WHERE id = ?1").bind(phone),
    db.prepare("SELECT 1 FROM block WHERE computer = ?1").bind(name),
    db
      .prepare(
        `SELECT vouched_at, ends, ${TAKES_A_PLACE} AS taken,
           EXISTS (SELECT 1 FROM block WHERE computer = vouch.computer) AS blocked
         FROM vouch WHERE phone = ?1 AND computer <> ?2`,
      )
      .bind(phone, name, time),
  ]);
  if (written.results.length > 0) return { ends: written.results[0].ends };
  if (phones.results.length === 0) return { refused: NOT_ENROLLED, until: 0 };
  if (phones.results[0].revoked) return { refused: CERTIFICATE_REVOKED, until: 0 };
  // The object closes a blocked computer's connection.
  if (blocks.results.length > 0) return { refused: COMPUTER_NOT_CONNECTED, until: 0 };
  return overALimit(others.results, time);
}

// Which limit refuses a phone with the vouches `others`, and from when the
// relay would accept. Where both do, the answer names the one that ends later.
// A place that a block takes has no end: `until` is then 0.
function overALimit(others, time) {
  const places = others
    .filter((row) => row.taken)
    .map((row) => (row.blocked ? Infinity : row.ends));
  const month = others
    .map((row) => row.vouched_at + MONTH_SECONDS)
    .filter((leaves) => leaves > time);
  const five = freeFrom(places, COMPUTERS_AT_ONCE);
  const ten = freeFrom(month, COMPUTERS_IN_A_MONTH);
  const until = Math.max(five, ten);
  return {
    refused: five >= ten ? FIVE_COMPUTERS : TEN_COMPUTERS,
    until: until === Infinity ? 0 : until,
  };
}

// When fewer than `most` of `ends` are left, or 0 when that is so time.
function freeFrom(ends, most) {
  if (ends.length < most) return 0;
  return ends.sort((a, b) => a - b)[ends.length - most];
}

const A_VOUCH = "SELECT ends, agreement_ended FROM vouch WHERE phone = ?1 AND computer = ?2";

// Renew a vouch that is valid.
export async function renew(db, phone, name, time) {
  const [, phones, vouches] = await db.batch([
    db
      .prepare(
        `UPDATE vouch SET ends = ?3 + ${VOUCH_SECONDS}
         WHERE phone = ?1 AND computer = ?2 AND ends > ?3
           AND EXISTS (SELECT 1 FROM phone WHERE id = ?1 AND revoked = 0)`,
      )
      .bind(phone, name, time),
    db.prepare("SELECT revoked FROM phone WHERE id = ?1").bind(phone),
    db.prepare(A_VOUCH).bind(phone, name),
  ]);
  if (phones.results[0]?.revoked) return { refused: CERTIFICATE_REVOKED, until: 0 };
  return stateOf(vouches.results[0], time);
}

// When a vouch ends, or why it is over.
export async function read(db, phone, name, time) {
  return stateOf(await db.prepare(A_VOUCH).bind(phone, name).first(), time);
}

function stateOf(row, time) {
  if (!row) return { refused: NO_VOUCH, until: 0 };
  if (row.ends > time) return { ends: row.ends };
  return { refused: row.agreement_ended ? VOUCH_ENDED : VOUCH_EXPIRED, until: 0 };
}

// The computer `name` no longer agrees to `phone`.
export const endAgreement = (db, phone, name, time) =>
  db
    .prepare(
      `UPDATE vouch SET ends = ?3, agreement_ended = 1
       WHERE phone = ?1 AND computer = ?2 AND ends > ?3`,
    )
    .bind(phone, name, time)
    .run();

export const phone = (db, id) =>
  db.prepare("SELECT platform, key FROM phone WHERE id = ?1").bind(id).first();

// Count a request that the phone `id` signed, with Apple's count of the key's
// signatures, or null for an Android phone. Gives null, or `refused` and
// `until`.
export async function admit(db, id, counter, time) {
  const hour = Math.floor(time / HOUR_SECONDS);
  const [counted, phones] = await db.batch([
    db
      .prepare(
        `UPDATE phone SET counter = coalesce(?2, counter), hour = ?3,
           requests = CASE WHEN hour = ?3 THEN requests + 1 ELSE 1 END
         WHERE id = ?1 AND revoked = 0 AND (?2 IS NULL OR counter < ?2)
           AND (hour <> ?3 OR requests < ${REQUESTS_AN_HOUR})
         RETURNING id`,
      )
      .bind(id, counter, hour),
    db.prepare("SELECT revoked, counter FROM phone WHERE id = ?1").bind(id),
  ]);
  if (counted.results.length > 0) return null;
  const row = phones.results[0];
  if (row === undefined) return { refused: NOT_ENROLLED, until: 0 };
  if (row.revoked) return { refused: CERTIFICATE_REVOKED, until: 0 };
  // A key whose count does not grow is a copy of another.
  if (counter !== null && counter <= row.counter) return { refused: WRONG_SIGNATURE, until: 0 };
  return { refused: TOO_MANY_REQUESTS, until: (hour + 1) * HOUR_SECONDS };
}

// Enroll the phone `id`. Its certificates are checked against Google's copy in
// the statement that adds it, so a copy that arrives in between counts. A
// repeat changes nothing. Gives null, or `refused` and `until`.
export async function enroll(db, { id, platform, key, serials }, time) {
  const certificates = JSON.stringify(serials);
  const [, , phones, copies] = await db.batch([
    db
      .prepare(
        `INSERT INTO phone (id, platform, key, counter, revoked, hour, requests)
         SELECT ?1, ?2, ?3, 0, 0, ?4, 0
         WHERE ?2 = 'apple' OR EXISTS (
           SELECT 1 FROM google WHERE fetched_at > ?5 AND NOT EXISTS (
             SELECT 1 FROM json_each(google.revoked) AS gone
             JOIN json_each(?6) AS held ON held.value = gone.value))
         ON CONFLICT (id) DO NOTHING`,
      )
      .bind(id, platform, key, Math.floor(time / HOUR_SECONDS), time - GOOGLE_SECONDS, certificates),
    db
      .prepare(
        `INSERT INTO certificate (serial, phone)
         SELECT value, ?1 FROM json_each(?2) WHERE EXISTS (SELECT 1 FROM phone WHERE id = ?1)
         ON CONFLICT DO NOTHING`,
      )
      .bind(id, certificates),
    db.prepare("SELECT revoked FROM phone WHERE id = ?1").bind(id),
    db.prepare("SELECT 1 FROM google WHERE fetched_at > ?1").bind(time - GOOGLE_SECONDS),
  ]);
  if (phones.results[0]?.revoked === 0) return null;
  const old = phones.results.length === 0 && copies.results.length === 0;
  return { refused: old ? GOOGLE_COPY_OLD : CERTIFICATE_REVOKED, until: 0 };
}

// The keys of Google's roots in the last good copy, or null when it is older
// than 7 days.
export async function googleRoots(db, time) {
  const row = await db
    .prepare("SELECT roots FROM google WHERE fetched_at > ?1")
    .bind(time - GOOGLE_SECONDS)
    .first();
  return row === null ? null : JSON.parse(row.roots);
}

export const hasGoogle = async (db) =>
  (await db.prepare("SELECT 1 FROM google").first()) !== null;

// Keep a new copy of what Google publishes, and with it mark the phones that it
// revokes and end their vouches.
export const keepGoogle = (db, { roots, revoked }, time) =>
  db.batch([
    db
      .prepare(
        `INSERT INTO google (one, fetched_at, roots, revoked) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT (one) DO UPDATE SET
           fetched_at = excluded.fetched_at, roots = excluded.roots, revoked = excluded.revoked`,
      )
      .bind(time, JSON.stringify(roots), JSON.stringify(revoked)),
    db.prepare(
      `UPDATE phone SET revoked = 1 WHERE revoked = 0 AND id IN (
         SELECT certificate.phone FROM google, json_each(google.revoked) AS gone
         JOIN certificate ON certificate.serial = gone.value)`,
    ),
    db
      .prepare(
        `UPDATE vouch SET ends = ?1
         WHERE ends > ?1 AND phone IN (SELECT id FROM phone WHERE revoked = 1)`,
      )
      .bind(time),
  ]);

// Write a computer's counts of some days. A repeat writes the same rows.
export const report = (db, name, days) =>
  db.batch(
    days.map((day) =>
      db
        .prepare(
          `INSERT INTO computer_day (computer, day, most_open, opened, to_computer, to_devices)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6)
           ON CONFLICT (computer, day) DO UPDATE SET
             most_open = excluded.most_open, opened = excluded.opened,
             to_computer = excluded.to_computer, to_devices = excluded.to_devices`,
        )
        .bind(name, day.day, day.mostOpen, day.opened, day.toComputer, day.toDevices),
    ),
  );

// Delete what is 90 days old: counts, vouches that ended then, which a phone may
// have asked about until time, and phones without a vouch that asked for nothing.
// A vouch that ended so long ago is in neither limit, unless a block keeps its
// place.
export const clean = (db, time) =>
  db.batch([
    db
      .prepare("DELETE FROM computer_day WHERE day < date(?1, 'unixepoch')")
      .bind(time - KEPT_SECONDS),
    db
      .prepare(`DELETE FROM vouch WHERE ends <= ?1 AND NOT ${BLOCK_KEEPS_ITS_PLACE}`)
      .bind(time - KEPT_SECONDS),
    db
      .prepare(
        `DELETE FROM phone WHERE hour < ?1
           AND NOT EXISTS (SELECT 1 FROM vouch WHERE vouch.phone = phone.id)`,
      )
      .bind(Math.floor((time - KEPT_SECONDS) / HOUR_SECONDS)),
  ]);
