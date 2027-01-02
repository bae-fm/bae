//! The module's calls of the JavaScript, answered by records in memory in place
//! of worker.js.

use super::*;
use std::collections::BTreeMap;

thread_local! {
    static RECORDS: RefCell<BTreeMap<String, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
    static TIDIES: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    static FAILED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// What the next call fails with.
    static FAULT: RefCell<Option<&'static str>> = const { RefCell::new(None) };
}

/// When the tests run, in Unix milliseconds.
const NOW: u64 = 1_800_000_000_000;

fn bytes<'a>(at: *const u8, length: usize) -> &'a [u8] {
    // Safety: the module names bytes that it has until the call returns.
    unsafe { std::slice::from_raw_parts(at, length) }
}

fn write(bytes: &[u8]) {
    let at = crate::bae_input(bytes.len());
    // Safety: the module made this room for the input.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len()) };
}

/// Do what a call asks, or fail as the tests said.
fn did(work: impl FnOnce() -> bool) -> i32 {
    match FAULT.take() {
        Some(fault) => {
            write(fault.as_bytes());
            -1
        }
        None => i32::from(work()),
    }
}

#[no_mangle]
extern "C" fn bae_now() -> f64 {
    NOW as f64
}

#[no_mangle]
extern "C" fn bae_random(at: *mut u8, length: usize) {
    // Safety: the module has room for the bytes that it names.
    unsafe { std::ptr::write_bytes(at, 0xa5, length) };
}

#[no_mangle]
extern "C" fn bae_read(key: *const u8, length: usize) -> i32 {
    let key = std::str::from_utf8(bytes(key, length)).unwrap();
    did(|| match RECORDS.with_borrow(|records| records.get(key).cloned()) {
        Some(record) => {
            write(&record);
            true
        }
        None => false,
    })
}

#[no_mangle]
extern "C" fn bae_list(asked: *const u8, length: usize, limit: i32) -> i32 {
    did(|| {
        let mut asked = bytes(asked, length);
        let prefix = framing::take(&mut asked);
        let after = (!asked.is_empty()).then(|| framing::take(&mut asked));
        let mut listed = Vec::new();
        RECORDS.with_borrow(|records| {
            let found = records.iter().filter(|(key, _)| {
                key.as_bytes().starts_with(prefix)
                    && after.is_none_or(|after| key.as_bytes() > after)
            });
            let most = match limit {
                NO_LIMIT => usize::MAX,
                _ => usize::try_from(limit).expect("a limit is no less than 0"),
            };
            for (key, record) in found.take(most) {
                framing::put(&mut listed, key.as_bytes());
                framing::put(&mut listed, record);
            }
        });
        write(&listed);
        true
    })
}

#[no_mangle]
extern "C" fn bae_commit(changes: *const u8, length: usize) -> i32 {
    did(|| {
        let mut changes = bytes(changes, length);
        while !changes.is_empty() {
            let key = String::from_utf8(framing::take(&mut changes).to_vec()).unwrap();
            let (put, rest) = changes.split_first().unwrap();
            changes = rest;
            RECORDS.with_borrow_mut(|records| match put {
                1 => drop(records.insert(key, framing::take(&mut changes).to_vec())),
                _ => drop(records.remove(&key)),
            });
        }
        true
    })
}

#[no_mangle]
extern "C" fn bae_tidy_at(time: f64) -> i32 {
    did(|| {
        TIDIES.with_borrow_mut(|tidies| tidies.push(time));
        true
    })
}

#[no_mangle]
extern "C" fn bae_failed(text: *const u8, length: usize) {
    let text = String::from_utf8(bytes(text, length).to_vec()).unwrap();
    FAILED.with_borrow_mut(|failed| failed.push(text));
}

/// What the service failed at since the last call.
pub(crate) fn take_failed() -> Vec<String> {
    FAILED.take()
}

pub(crate) fn host() -> WorkerHost {
    WorkerHost { europe: None, united_states: None }
}

fn put(key: &str, bytes: &[u8]) -> RecordChange {
    RecordChange::Put(key.to_owned(), bytes.to_vec())
}

#[test]
fn records_come_back_as_they_were_put() {
    let host = host();
    host.commit(vec![put("object/a", b""), put("object/b", &[0, 1, 255]), put("roster", b"{}")])
        .unwrap();
    assert_eq!(host.read("object/a").unwrap(), Some(Vec::new()));
    assert_eq!(host.read("object/b").unwrap(), Some(vec![0, 1, 255]));
    assert_eq!(host.read("object/c").unwrap(), None);
    host.commit(vec![RecordChange::Remove("object/a".into()), put("object/c", b"c")]).unwrap();
    let listed = host.list("object/", None, 9).unwrap();
    assert_eq!(listed, [("object/b".into(), vec![0, 1, 255]), ("object/c".into(), b"c".to_vec())]);
    assert_eq!(host.list("object/", None, 1).unwrap(), listed[..1]);
    assert_eq!(host.list("object/", Some("object/b"), 9).unwrap(), listed[1..]);
    assert_eq!(host.list("nothing/", None, 9).unwrap(), []);
    assert_eq!(host.list("object/", None, usize::MAX).unwrap(), listed);
}

/// Each case is a call that fails with the text that the JavaScript gave, and
/// leaves no record.
macro_rules! failures {
    ($($name:ident: $call:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let host = host();
                FAULT.set(Some("the disk is full"));
                let call: fn(&WorkerHost) -> Result<(), JsError> = $call;
                assert_eq!(call(&host).unwrap_err().to_string(), "the disk is full");
                assert_eq!(host.read("roster").unwrap(), None);
            }
        )*
    };
}

failures! {
    a_failed_read_has_its_text: |host| host.read("roster").map(drop);
    a_failed_listing_has_its_text: |host| host.list("object/", None, 9).map(drop);
    a_failed_commit_has_its_text: |host| host.commit(vec![put("roster", b"{}")]);
    a_failed_wait_has_its_text: |host| host.tidy_at(UNIX_EPOCH);
}

#[test]
fn a_time_to_tidy_is_a_unix_millisecond() {
    host().tidy_at(UNIX_EPOCH + Duration::from_millis(NOW + 7)).unwrap();
    assert_eq!(TIDIES.take(), [(NOW + 7) as f64]);
}

#[test]
fn a_failure_is_kept_with_its_causes() {
    #[derive(Debug, thiserror::Error)]
    #[error("asking the supplier")]
    struct Asking(#[source] JsError);
    host().failed("beginning an upload", &Asking(JsError("no network".into())));
    assert_eq!(take_failed(), ["beginning an upload: asking the supplier: no network"]);
}

/// A JSON error quotes what it read, which a device or a stranger sent.
#[test]
fn a_kept_failure_quotes_no_request() {
    #[derive(Debug, Deserialize)]
    enum Asked {}
    #[derive(Debug, thiserror::Error)]
    #[error("reading a message")]
    struct Reading(#[source] serde_json::Error);

    let error = serde_json::from_str::<Asked>(r#""files/a-path""#).unwrap_err();
    assert!(error.to_string().contains("a-path"), "{error}");
    host().failed("reading a request", &Reading(error));

    let [kept] = take_failed().try_into().unwrap();
    assert!(
        kept.starts_with("reading a request: reading a message: a JSON error (Data) at line 1"),
        "{kept}"
    );
    assert!(!kept.contains("a-path"), "{kept}");
}
