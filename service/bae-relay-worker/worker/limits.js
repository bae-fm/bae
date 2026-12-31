// The relay's limits, with what a household needs of each (spec/bae.md §12.7).

export const SECOND = 1000;
export const MINUTE = 60 * SECOND;
export const HOUR = 60 * MINUTE;
export const DAY = 24 * HOUR;

// The bytes of one Data message, and what a side may grant ahead for one
// stream. A stream whose bytes take 150 ms from side to side moves up to
// 3.5 MB/s with this credit. All streams of a computer together leave at most
// 16 MiB waiting in the object, which has 128 MB.
export const MOST_DATA = 64 * 1024;
export const MOST_CREDIT = 512 * 1024;

// The bytes a second of all a computer's streams, both ways, and how many of
// them may come at once. Three people who each play a 24-bit, 192 kHz stereo
// file need 3 × 1.15 MB/s at most.
export const RATE = 4_000_000;
export const BURST = 8_000_000;

// The bytes a UTC day of all a computer's streams, both ways. Four people who
// each play CD-quality files for five hours take 20 × 0.45 GB = 9 GB, and a new
// phone's first sync 2 GB.
export const DAY_BYTES = 12_000_000_000;

// The device connections open at once for a computer: six people with a phone
// and a computer each, and four connections that a changed network left behind.
export const DEVICES = 16;

// A side sends "ping" every 30 seconds. The relay takes a side that sent
// nothing for this long as gone.
export const SILENCE = 90 * SECOND;

// How long a computer may take to prove its key, how long a phone's connection
// lasts, and how long a computer may take to answer about a phone.
export const PROOF_TIME = 30 * SECOND;
export const PHONE_TIME = 2 * MINUTE;
export const AGREEMENT_TIME = 30 * SECOND;

// The bytes of a phone's message. An attestation has about 6,000.
export const PHONE_BYTES = 32 * 1024;

// The messages about phones (Agree, Disagree and End agreement) in one minute
// over one connection of a computer. Each may take a write of the database.
export const ANSWERS_A_MINUTE = 60;

// A phone vouches for 90 days, for 5 computers at one time and for 10 different
// ones in 30 days.
export const VOUCH_SECONDS = (90 * DAY) / SECOND;
export const COMPUTERS_AT_ONCE = 5;
export const COMPUTERS_IN_A_MONTH = 10;
export const MONTH_SECONDS = (30 * DAY) / SECOND;

// A phone's requests in one hour: it renews and reads for five computers, four
// times.
export const REQUESTS_AN_HOUR = 60;

// How old the copy of Google's lists may be for a new Android phone.
export const GOOGLE_SECONDS = (7 * DAY) / SECOND;

// How long the database keeps a computer's counts, and a phone after its last
// request.
export const KEPT_SECONDS = (90 * DAY) / SECOND;
