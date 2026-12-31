// The keys that phones enroll.
import * as m from "../messages.js";
import { DAY, PHONE_BYTES } from "../limits.js";
import { equal } from "./equal.js";
import { world } from "./outside.js";
import {
  advance,
  ask,
  attested,
  block,
  Connection,
  database,
  eachMinute,
  eachSixHours,
  enroll,
  enrolled,
  household,
  NAME,
  settings,
  signedBytes,
} from "./sides.js";
import { androidPhone, iPhone, revoke, sha256 } from "./vendors.js";

const refused = (code, until = 0) => ({ is: "refused", code, until });
const isEnrolled = { is: "enrolled" };

const enrolls = async (phone) => equal(await enroll(await phone), isEnrolled);
export const an_iphone_enrolls = () => enrolls(iPhone());
export const a_phone_under_googles_rsa_root_enrolls = () => enrolls(androidPhone({ under: "rsa" }));
export const a_phone_under_googles_p384_root_enrolls = () =>
  enrolls(androidPhone({ under: "p384" }));

export async function a_repeated_enrollment_changes_nothing() {
  const phone = await enrolled(iPhone());
  const { computer } = await household(phone);
  equal(await enroll(phone), isEnrolled);
  equal((await ask(phone, m.READ, computer)).is, "vouched");
}

export async function an_attestation_under_another_root_is_refused() {
  equal(await enroll(await androidPhone({ under: "other" })), refused(m.WRONG_ATTESTATION));
}

async function changed(phone) {
  const connection = await Connection.open("/enroll");
  const { challenge } = await connection.next("challenge");
  const attestation = await phone.attest(await statementFor(challenge));
  // A byte of the certificate that the hardware signed.
  attestation[attestation.length >> 2] ^= 1;
  equal(await attested(connection, phone, attestation), refused(m.WRONG_ATTESTATION));
}
export const a_changed_iphone_attestation_is_refused = async () => changed(await iPhone());
export const a_changed_android_attestation_is_refused = async () => changed(await androidPhone());

const statementFor = (challenge) =>
  sha256(signedBytes("bae relay enrollment", NAME, challenge));

const elsewhere = async (phone) =>
  equal(await enroll(await phone, "other.test"), refused(m.WRONG_ATTESTATION));
export const an_iphone_attestation_for_another_relay_is_refused = () => elsewhere(iPhone());
export const an_android_attestation_for_another_relay_is_refused = () => elsewhere(androidPhone());

async function replayed(phone) {
  const seen = await Connection.open("/enroll");
  const { challenge } = await seen.next("challenge");
  const attestation = await phone.attest(await statementFor(challenge));
  const other = await Connection.open("/enroll");
  await other.next("challenge");
  equal(await attested(other, phone, attestation), refused(m.WRONG_ATTESTATION));
}
export const a_replayed_iphone_attestation_is_refused = async () => replayed(await iPhone());
export const a_replayed_android_attestation_is_refused = async () => replayed(await androidPhone());

export async function a_message_past_the_most_bytes_ends_the_connection() {
  const connection = await Connection.open("/enroll");
  await connection.next("challenge");
  connection.send(m.ENROLL, new Uint8Array(PHONE_BYTES));
  equal(await connection.closed(), m.BROKEN_MESSAGE);
}

const otherApp = async (phone) => equal(await enroll(await phone), refused(m.OTHER_APP));
export const an_iphone_app_of_another_team_is_refused = () =>
  otherApp(iPhone({ app: "OTHERTEAM1.fm.bae.bae" }));
export const another_iphone_app_is_refused = () =>
  otherApp(iPhone({ app: "TEAM123456.fm.bae.other" }));
export const another_android_app_is_refused = () => otherApp(androidPhone({ app: "fm.bae.other" }));
export const an_android_app_that_another_signed_is_refused = () =>
  otherApp(androidPhone({ signer: "cd".repeat(32) }));

export async function a_development_build_is_refused() {
  const phone = await iPhone({ environment: "appattestdevelop" });
  equal(await enroll(phone), refused(m.DEVELOPMENT_APP));
}

const notVerified = async (phone) =>
  equal(await enroll(await phone), refused(m.PHONE_NOT_VERIFIED));
export const an_unlocked_phone_is_refused = () => notVerified(androidPhone({ locked: false }));
export const a_phone_with_another_system_is_refused = () =>
  notVerified(androidPhone({ verified: 1 }));

export async function a_revoked_certificate_is_refused() {
  const phone = await androidPhone();
  revoke(phone.serial);
  await eachSixHours();
  equal(await enroll(phone), refused(m.CERTIFICATE_REVOKED));
}

export async function a_platform_without_a_setting_is_off() {
  settings({ APPLE_TEAM_ID: "" });
  equal(await enroll(await iPhone()), refused(m.PLATFORM_OFF));
  equal(await enroll(await androidPhone()), isEnrolled);
  settings({ ANDROID_CERTIFICATE_DIGEST: "" });
  equal(await enroll(await androidPhone()), refused(m.PLATFORM_OFF));
}

async function keepsTheCopy(answer) {
  const { status } = world.google;
  const row = () => database().prepare("SELECT * FROM google").first();
  const kept = await row();
  world.google.status = answer;
  const failed = await eachSixHours().then(
    () => false,
    () => true,
  );
  world.google.status = status;
  equal([failed, await row()], [true, kept]);
}
export const a_failed_fetch_keeps_the_copy = () => keepsTheCopy(null);
export const an_answer_that_is_no_json_keeps_the_copy = () => keepsTheCopy("a page");
export const an_answer_without_a_list_keeps_the_copy = () => keepsTheCopy('{"entries":[]}');

export async function a_copy_older_than_7_days_enrolls_no_android_phone() {
  await advance(6 * DAY);
  await enrolls(androidPhone());
  await advance(DAY);
  equal(await enroll(await androidPhone()), refused(m.GOOGLE_COPY_OLD));
  await enrolls(iPhone());
  await eachSixHours();
  await enrolls(androidPhone());
}

export async function a_new_relay_tells_of_blocks_while_google_fails() {
  const { computer, connection } = await household(await enrolled(iPhone()));
  await database().prepare("DELETE FROM google").run();
  await block(computer);
  const { status } = world.google;
  world.google.status = null;
  // The read of the block takes longer than the fetch that fails.
  const ended = [];
  world.before = async () => {
    await scheduler.wait(20);
    ended.push("the read");
  };
  await eachMinute().catch(() => ended.push("the run"));
  world.google.status = status;
  equal(ended, ["the read", "the run"]);
  equal(await connection.closed(), m.BLOCKED);
}

export async function a_new_relay_fetches_googles_lists_in_a_minute() {
  await database().prepare("DELETE FROM google").run();
  equal(await enroll(await androidPhone()), refused(m.GOOGLE_COPY_OLD));
  await eachMinute();
  equal(await enroll(await androidPhone()), isEnrolled);
}
