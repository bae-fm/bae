// The keys that phones enroll.
import * as m from "../messages.js";
import { DAY, PHONE_BYTES } from "../limits.js";
import { equal } from "./equal.js";
import { world } from "./outside.js";
import {
  advance,
  attested,
  Connection,
  database,
  eachMinute,
  eachSixHours,
  enroll,
  enrolled,
  NAME,
  settings,
  signedBytes,
} from "./sides.js";
import { androidPhone, iPhone, revoke, sha256 } from "./vendors.js";

const refused = (code, until = 0) => ({ is: "refused", code, until });
const isEnrolled = { is: "enrolled" };

export async function phones_of_each_vendor_and_root_enroll() {
  for (const phone of [iPhone(), androidPhone({ under: "rsa" }), androidPhone({ under: "p384" })]) {
    equal(await enroll(await phone), isEnrolled);
  }
}

export async function a_repeated_enrollment_changes_nothing() {
  const phone = await enrolled(androidPhone());
  equal(await enroll(phone), isEnrolled);
}

export async function an_attestation_under_another_root_is_refused() {
  equal(await enroll(await androidPhone({ under: "other" })), refused(m.WRONG_ATTESTATION));
}

export async function a_changed_attestation_is_refused() {
  for (const made of [iPhone(), androidPhone()]) {
    const phone = await made;
    const { attest } = phone;
    phone.attest = async (statement) => {
      const attestation = await attest(statement);
      // A byte of the certificate that the hardware signed.
      attestation[attestation.length >> 2] ^= 1;
      return attestation;
    };
    equal((await enroll(phone)).code, m.WRONG_ATTESTATION);
  }
}

export async function an_attestation_for_another_relay_or_challenge_is_refused() {
  for (const make of [iPhone, androidPhone]) {
    equal(await enroll(await make(), "other.test"), refused(m.WRONG_ATTESTATION));
    const phone = await make();
    const seen = await Connection.open(`/enroll/${phone.id}`);
    const { challenge } = await seen.next("challenge");
    const statement = await sha256(signedBytes("bae relay enrollment", NAME, challenge));
    const attestation = await phone.attest(statement);
    const replayed = await Connection.open(`/enroll/${phone.id}`);
    await replayed.next("challenge");
    equal(await attested(replayed, phone, attestation), refused(m.WRONG_ATTESTATION));
  }
}

export async function a_message_past_the_most_bytes_ends_the_connection() {
  const { id } = await iPhone();
  const connection = await Connection.open(`/enroll/${id}`);
  await connection.next("challenge");
  connection.send(m.ENROLL, new Uint8Array(PHONE_BYTES));
  equal(await connection.closed(), m.BROKEN_MESSAGE);
}

export async function other_apps_are_refused() {
  for (const phone of [
    iPhone({ app: "OTHERTEAM1.fm.bae.bae" }),
    iPhone({ app: "TEAM123456.fm.bae.other" }),
    androidPhone({ app: "fm.bae.other" }),
    androidPhone({ signer: "cd".repeat(32) }),
  ]) {
    equal(await enroll(await phone), refused(m.OTHER_APP));
  }
}

export async function a_development_build_is_refused() {
  const phone = await iPhone({ environment: "appattestdevelop" });
  equal(await enroll(phone), refused(m.DEVELOPMENT_APP));
}

export async function an_unlocked_phone_is_refused() {
  equal(await enroll(await androidPhone({ locked: false })), refused(m.PHONE_NOT_VERIFIED));
  equal(await enroll(await androidPhone({ verified: 1 })), refused(m.PHONE_NOT_VERIFIED));
}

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

export async function a_failed_fetch_keeps_the_copy_until_it_is_7_days_old() {
  const { status } = world.google;
  for (const answer of [null, "a page", '{"entries":[]}']) {
    world.google.status = answer;
    let failed = false;
    await eachSixHours().catch(() => {
      failed = true;
    });
    equal(failed, true);
  }
  await advance(6 * DAY);
  equal(await enroll(await androidPhone()), isEnrolled);
  await advance(DAY);
  equal(await enroll(await androidPhone()), refused(m.GOOGLE_COPY_OLD));
  equal(await enroll(await iPhone()), isEnrolled);
  world.google.status = status;
  await eachSixHours();
  equal(await enroll(await androidPhone()), isEnrolled);
}

export async function a_new_relay_fetches_googles_lists_in_a_minute() {
  await database().prepare("DELETE FROM google").run();
  equal(await enroll(await androidPhone()), refused(m.GOOGLE_COPY_OLD));
  await eachMinute();
  equal(await enroll(await androidPhone()), isEnrolled);
}
