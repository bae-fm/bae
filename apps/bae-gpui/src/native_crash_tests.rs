use std::{
    env, fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::Path,
    process::{Child, Command},
    time::Duration,
};

use bae_gpui::diagnostics::{BugEvent, CrashCapture};
use bae_gpui_bae_kit::ErrorFields;
use object::Object;
use serde_json::Value;

mod native_capture;
mod release_diagnostics;

const CHILD_TEST: &str = "BAE_TEST_NATIVE_CRASH";
const ARGUMENT: &str = "synthetic-private-crash-argument";
const ENVIRONMENT: &str = "synthetic-private-crash-environment";
/// The limit on a child session's close and on the parent's read of an upload. These tests
/// check what a report contains, not how soon it arrives, so the limit ends only a send that
/// is stuck.
const SEND_TIMEOUT: Duration = Duration::from_secs(60);

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test reads its executable and uses a Crashpad database"
)]
fn native_crash_matches_the_module() {
    if let Some(_session) = child_session() {
        crash();
    }

    let database = tempfile::tempdir().unwrap();
    let receiver = TcpListener::bind("127.0.0.1:0").unwrap();
    let executable = env::current_exe().unwrap();
    let mut child = test_child("native_crash_matches_the_module", database.path(), &receiver);
    assert_crash(child.wait().unwrap());
    let (body, boundary) = receive_post(&receiver, "POST /api/1/minidump/");
    let dump = uploaded_dump(&body, &boundary.expect("a multipart minidump"));
    for marker in [ARGUMENT, ENVIRONMENT] {
        assert!(!has_bytes(dump, marker.as_bytes()), "{marker} in the dump");
        let wide: Vec<_> = marker.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(!has_bytes(dump, &wide), "{marker} in the dump");
    }
    let binary = fs::read(executable).unwrap();
    let binary = object::File::parse(&*binary).unwrap();
    assert!(codeview_records(dump).any(|record| matches_binary(record, &binary)));
}

#[test]
#[expect(clippy::disallowed_methods, reason = "Crashpad needs its own temporary database")]
fn a_panics_event_has_its_stack() {
    const DETAIL: &str = "The synthetic index entry was invalid";
    if let Some(mut session) = child_session() {
        let close = session.close as *const () as usize;
        // Innermost first, as a panic's stack is: the program, then a library that called it.
        let stack = [crash as *const () as usize, close];
        session.capture("Read an index", DETAIL, &[("system_error", "28")], &stack).unwrap();
        session.close().unwrap();
        return;
    }

    let database = tempfile::tempdir().unwrap();
    let receiver = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut child = test_child("a_panics_event_has_its_stack", database.path(), &receiver);
    let (envelope, event) = receive_event(&receiver);
    assert!(child.wait().unwrap().success());
    assert_eq!(envelope.matches(DETAIL).count(), 1, "{envelope}");
    assert!(envelope.contains("Read an index"), "{envelope}");

    // The version and the commit the session started with name the release.
    assert_eq!(event["release"], "bae@0.0.0+test", "{event}");
    assert_eq!(event["contexts"]["error"]["system_error"], "28", "{event}");
    let frames = event["threads"]["values"][0]["stacktrace"]["frames"].as_array().unwrap();
    assert_eq!(frames.len(), 2, "{event}");
    let images = event["debug_meta"]["images"].as_array().unwrap();
    let executable = env::current_exe().unwrap();
    let program = executable.file_name().unwrap().to_str().unwrap();
    // The event lists the frames outermost first.
    for (frame, module) in frames.iter().zip([native_capture::LIBRARY, program]) {
        let image = images
            .iter()
            .find(|image| image["code_file"].as_str().is_some_and(|file| file.ends_with(module)))
            .unwrap_or_else(|| panic!("{module} is not among the modules: {event}"));
        let start = address(&image["image_addr"]);
        let end = start + image["image_size"].as_u64().unwrap();
        assert!((start..end).contains(&address(&frame["instruction_addr"])), "{event}");
    }
}

#[test]
#[expect(clippy::disallowed_methods, reason = "Crashpad needs its own temporary database")]
fn a_bug_with_no_field_has_no_error_context() {
    if let Some(mut session) = child_session() {
        let stack = [crash as *const () as usize];
        session.capture("Read an index", "The index entry was invalid", &[], &stack).unwrap();
        session.close().unwrap();
        return;
    }

    let database = tempfile::tempdir().unwrap();
    let receiver = TcpListener::bind("127.0.0.1:0").unwrap();
    let test = "a_bug_with_no_field_has_no_error_context";
    let mut child = test_child(test, database.path(), &receiver);
    let (_, event) = receive_event(&receiver);
    assert!(child.wait().unwrap().success());
    assert!(event["contexts"]["bug"].is_object(), "{event}");
    assert!(event["contexts"].get("error").is_none(), "{event}");
}

#[test]
fn a_release_with_no_stamps_starts_no_capture() {
    let error = release_diagnostics::start_capture().err().unwrap();
    assert_eq!(
        error.to_string(),
        "The release did not set BAE_SENTRY_DSN, BAE_VERSION, BAE_GIT_COMMIT"
    );
}

#[test]
#[expect(clippy::disallowed_methods, reason = "Crashpad needs its own temporary database")]
fn the_release_sends_a_bug_with_its_errors_fields() {
    if let Some(session) = child_session() {
        let mut fields = ErrorFields::default();
        fields.set("system_error", &28);
        let mut capture: Box<dyn CrashCapture> = Box::new(session);
        capture.capture(BugEvent {
            operation: "Read an index",
            detail: "The index entry was invalid",
            fields: &fields,
            addresses: &[crash as *const () as usize],
        });
        capture.close().unwrap();
        return;
    }

    let database = tempfile::tempdir().unwrap();
    let receiver = TcpListener::bind("127.0.0.1:0").unwrap();
    let test = "the_release_sends_a_bug_with_its_errors_fields";
    let mut child = test_child(test, database.path(), &receiver);
    let (envelope, event) = receive_event(&receiver);
    assert!(child.wait().unwrap().success());
    assert!(envelope.contains("Read an index"), "{envelope}");
    assert!(envelope.contains("The index entry was invalid"), "{envelope}");
    assert_eq!(event["contexts"]["error"]["system_error"], "28", "{event}");
    let frames = event["threads"]["values"][0]["stacktrace"]["frames"].as_array().unwrap();
    assert_eq!(frames.len(), 1, "{event}");
}

#[test]
#[cfg(unix)]
#[expect(clippy::disallowed_methods, reason = "the test reads a temporary directory")]
fn the_crash_database_is_a_private_folder_in_the_home_directory() {
    use std::os::unix::fs::MetadataExt;
    let home = tempfile::tempdir().unwrap();
    let database = release_diagnostics::crash_database(Some(home.path().into())).unwrap();
    assert_eq!(database, home.path().join(".bae-crashes"));
    assert_eq!(fs::metadata(database).unwrap().mode() & 0o777, 0o700);
}

#[test]
#[cfg(windows)]
fn the_crash_database_is_a_folder_in_local_app_data() {
    let local_app_data = tempfile::tempdir().unwrap();
    let parent = local_app_data.path().into();
    let database = release_diagnostics::crash_database(Some(parent)).unwrap();
    assert_eq!(database, local_app_data.path().join("bae-crashes"));
    assert!(database.is_dir());
}

#[cfg(unix)]
const NO_DATABASE_PARENT: &str = "The environment variable HOME names no absolute path";
#[cfg(windows)]
const NO_DATABASE_PARENT: &str = "The environment variable LOCALAPPDATA names no absolute path";

#[test]
fn a_relative_parent_folder_has_no_crash_database() {
    let error = release_diagnostics::crash_database(Some("relative".into())).unwrap_err();
    assert_eq!(error.to_string(), NO_DATABASE_PARENT);
}

#[test]
fn an_unset_parent_folder_has_no_crash_database() {
    let error = release_diagnostics::crash_database(None).unwrap_err();
    assert_eq!(error.to_string(), NO_DATABASE_PARENT);
}

/// The envelope that the session posts, and the bug's event in it.
fn receive_event(receiver: &TcpListener) -> (String, Value) {
    let (body, _) = receive_post(receiver, "POST /api/1/envelope/");
    let envelope = String::from_utf8(body).unwrap();
    // An envelope has one JSON value on each line.
    let event = envelope
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|value| value.get("threads").is_some())
        .unwrap_or_else(|| panic!("no event with a stack: {envelope}"));
    (envelope, event)
}

fn address(value: &Value) -> u64 {
    u64::from_str_radix(value.as_str().unwrap().strip_prefix("0x").unwrap(), 16).unwrap()
}

fn child_session() -> Option<native_capture::Session> {
    let dsn = env::var(CHILD_TEST).ok()?;
    let database = env::var_os("BAE_TEST_CRASH_DATABASE").unwrap();
    Some(
        native_capture::Session::start(Path::new(&database), &dsn, "0.0.0", "test", SEND_TIMEOUT)
            .expect("start Sentry Native and Crashpad"),
    )
}

fn test_child(test: &str, database: &Path, receiver: &TcpListener) -> Child {
    let dsn = format!("http://synthetic@{}/1", receiver.local_addr().unwrap());
    Command::new(env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(CHILD_TEST, dsn)
        .env("BAE_TEST_CRASH_DATABASE", database)
        .env("BAE_TEST_CRASH_CONTENT", ENVIRONMENT)
        .env_remove("http_proxy")
        .env_remove("HTTP_PROXY")
        .env_remove("ALL_PROXY")
        .env("NO_PROXY", "127.0.0.1")
        .env("RUST_TEST_THREADS", "1")
        // libtest ignores the argv marker while Crashpad can still see it.
        .arg("--skip")
        .arg(ARGUMENT)
        .spawn()
        .unwrap()
}

#[cfg(unix)]
fn crash() -> ! {
    std::process::abort()
}

#[cfg(unix)]
fn assert_crash(status: std::process::ExitStatus) {
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(status.signal(), Some(6), "{status}");
}

#[cfg(windows)]
const EXCEPTION: u32 = 0xe000_bae1;

#[cfg(windows)]
fn crash() -> ! {
    #[link(name = "kernel32")]
    extern "system" {
        fn RaiseException(code: u32, flags: u32, arguments: u32, values: *const usize);
    }
    // SAFETY: The synthetic exception does not reference any arguments.
    unsafe { RaiseException(EXCEPTION, 1, 0, std::ptr::null()) };
    unreachable!("the noncontinuable exception terminated the child")
}

#[cfg(windows)]
fn assert_crash(status: std::process::ExitStatus) {
    assert_eq!(status.code().unwrap() as u32, EXCEPTION, "{status}");
}

fn receive_post(receiver: &TcpListener, request_line: &str) -> (Vec<u8>, Option<String>) {
    let (mut stream, _) = receiver.accept().unwrap();
    stream.set_read_timeout(Some(SEND_TIMEOUT)).unwrap();
    let mut request = BufReader::new(&mut stream);
    let mut line = String::new();
    request.read_line(&mut line).unwrap();
    assert!(line.starts_with(request_line), "{line}");
    let mut length = None;
    let mut chunked = false;
    let mut gzip = false;
    let mut boundary = None;
    loop {
        line.clear();
        assert_ne!(request.read_line(&mut line).unwrap(), 0, "incomplete headers");
        if line == "\r\n" {
            break;
        }
        let (key, value) = line.trim().split_once(':').unwrap();
        if key.eq_ignore_ascii_case("content-length") {
            length = Some(value.trim().parse().unwrap());
        } else if key.eq_ignore_ascii_case("transfer-encoding") {
            chunked = value.trim().eq_ignore_ascii_case("chunked");
        } else if key.eq_ignore_ascii_case("content-encoding") {
            gzip = value.trim().eq_ignore_ascii_case("gzip");
        } else if key.eq_ignore_ascii_case("content-type") {
            boundary = value.split_once("boundary=").map(|(_, value)| value.trim().to_owned());
        } else if key.eq_ignore_ascii_case("expect")
            && value.trim().eq_ignore_ascii_case("100-continue")
        {
            request.get_mut().write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
        }
    }
    let mut body = Vec::new();
    if chunked {
        loop {
            line.clear();
            request.read_line(&mut line).unwrap();
            let size = u64::from_str_radix(line.trim(), 16).unwrap();
            if size == 0 {
                break;
            }
            assert_eq!(io::copy(&mut request.by_ref().take(size), &mut body).unwrap(), size);
            let mut ending = [0; 2];
            request.read_exact(&mut ending).unwrap();
            assert_eq!(&ending, b"\r\n");
        }
    } else {
        let length = length.expect("the upload has a body");
        assert_eq!(io::copy(&mut request.take(length), &mut body).unwrap(), length);
    }
    stream
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
        .unwrap();
    if gzip {
        let mut uncompressed = Vec::new();
        flate2::read::GzDecoder::new(body.as_slice()).read_to_end(&mut uncompressed).unwrap();
        body = uncompressed;
    }
    (body, boundary)
}

fn uploaded_dump<'a>(body: &'a [u8], boundary: &str) -> &'a [u8] {
    let boundary = format!("\r\n--{boundary}");
    let field = b"name=\"upload_file_minidump\"";
    let markers: Vec<_> = body
        .windows(field.len())
        .enumerate()
        .filter_map(|(offset, bytes)| (bytes == field).then_some(offset))
        .collect();
    assert_eq!(markers.len(), 1, "the upload contains one native dump");
    let part = &body[markers[0]..];
    let start = part.windows(4).position(|bytes| bytes == b"\r\n\r\n").unwrap() + 4;
    let payload = &part[start..];
    let end =
        payload.windows(boundary.len()).position(|bytes| bytes == boundary.as_bytes()).unwrap();
    &payload[..end]
}

fn u32_at(bytes: &[u8], offset: usize) -> usize {
    u32::from_le_bytes(bytes[offset..][..4].try_into().unwrap()) as usize
}

fn codeview_records(dump: &[u8]) -> impl Iterator<Item = &[u8]> {
    assert_eq!(&dump[..4], b"MDMP");
    let stream_count = u32_at(dump, 8);
    let directory = u32_at(dump, 12);
    let module_stream = (0..stream_count)
        .map(|i| directory + i * 12)
        .find(|&offset| u32_at(dump, offset) == 4)
        .expect("minidump module list");
    let list = u32_at(dump, module_stream + 8);
    let count = u32_at(dump, list);
    (0..count).map(move |i| {
        let codeview = list + 4 + i * 108 + 76;
        let size = u32_at(dump, codeview);
        let rva = u32_at(dump, codeview + 4);
        &dump[rva..][..size]
    })
}

#[cfg(unix)]
fn matches_binary(record: &[u8], binary: &object::File<'_>) -> bool {
    record.strip_prefix(b"LEpB") == binary.build_id().unwrap() && record.starts_with(b"LEpB")
}

#[cfg(windows)]
fn matches_binary(record: &[u8], binary: &object::File<'_>) -> bool {
    let codeview = binary.pdb_info().unwrap().expect("the PE binary has a PDB identifier");
    record.starts_with(b"RSDS")
        && record[4..20] == codeview.guid()
        && record[20..24] == codeview.age().to_le_bytes()
}

fn has_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|bytes| bytes == needle)
}
