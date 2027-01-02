use super::*;
use crate::host::tests::take_failed;

/// A panic's message may quote a request, and the failure's text is kept.
#[test]
fn a_panic_is_kept_as_its_place_alone() {
    keep_panics();

    let panicked = std::panic::catch_unwind(|| panic!("a device's path"));

    assert!(panicked.is_err());
    let kept = PANICKED.with_borrow(String::clone);
    assert!(kept.starts_with("the module panicked at "), "{kept}");
    assert!(kept.contains("lib_tests.rs:"), "{kept}");
    assert!(!kept.contains("a device's path"), "{kept}");
}

fn give(input: &[u8]) {
    INPUT.set(input.to_vec());
}

/// The JSON and the body of the last output.
fn output_now() -> (serde_json::Value, Vec<u8>) {
    OUTPUT.with_borrow(|output| {
        let (json, body) = framing::read(output);
        (json, body.to_vec())
    })
}

fn open() {
    give(
        br#"{"store":"5d0c8e2a-7b1f-4c3e-9a64-0f2d8b71c3e5","address":"https://storage.example",
            "permit_key":"d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
            "europe":null,"united_states":{"endpoint":"https://s3.example","region":"us-east-005",
            "bucket":"music","access_key_id":"id","secret_access_key":"secret"}}"#,
    );
    bae_open();
}

/// The rules answer a request that isn't one of the protocol, and the log has
/// what was wrong with it.
#[test]
fn bytes_that_are_no_request_are_refused() {
    open();
    give(b"hello");
    bae_answer(1);
    let (output, answer) = output_now();
    assert_eq!(output, serde_json::json!({"done": {"succeeded": true}}));
    assert_eq!(answer, [&[0, 0, 0, 23], &br#"{"Refused":"Malformed"}"#[..]].concat());
    assert_eq!(
        take_failed(),
        ["reading a request: a message of the storage service has another length"]
    );
}

#[test]
fn a_library_with_nothing_to_remove_is_tidied() {
    open();
    bae_tidy();
    assert_eq!(output_now().0, serde_json::json!({"done": {"succeeded": true}}));
}

/// A run that asks the supplier waits, and goes on with the response or with
/// the text of what failed.
#[test]
fn a_run_goes_on_with_the_suppliers_response() {
    let ask = || {
        let request = coven_service::BucketRequest {
            method: "POST",
            url: "https://s3.example/music/name?uploads=".into(),
            body: b"body".to_vec(),
        };
        let host = host::tests::host();
        begin(Box::pin(async move {
            use coven_service::Host;
            let answered = match host.send(request).await {
                Ok(response) => format!("{} {:?}", response.status, response.headers).into_bytes(),
                Err(error) => error.to_string().into_bytes(),
            };
            (Done { succeeded: true }, answered)
        }));
        let (asked, body) = output_now();
        assert_eq!((&asked["send"]["method"], body), (&"POST".into(), b"body".to_vec()));
        u32::try_from(asked["send"]["run"].as_u64().unwrap()).unwrap()
    };
    // Two runs wait, and the second goes on first.
    let (first, second) = (ask(), ask());
    give(b"no network");
    bae_go_on(second, 0);
    assert_eq!(output_now().1, b"no network");
    let head = serde_json::json!({"status": 200, "headers": [["etag", "1"]]});
    give(&framed(&head, b"<xml/>"));
    bae_go_on(first, 1);
    assert_eq!(output_now().1, br#"200 [("etag", "1")]"#);
}
