use super::*;
use crate::airplay::ap2_channel::control_keys;
use std::io::{BufRead, Write};
use std::net::TcpListener;

/// The sender the control tests' connections speak as.
fn test_sender() -> SenderIdentity {
    SenderIdentity::new("bae/test", "Kitchen Mac")
}

#[test]
fn setup_stream_body_carries_the_audio_key() {
    let shk = [0x7Bu8; 32];
    let body = setup_stream_body(&shk, 6001, 6002);
    let decoded = bplist::decode(&bplist::encode(&body)).unwrap();
    let stream = match decoded.get("streams").unwrap() {
        Plist::Array(items) => &items[0],
        _ => panic!("streams is an array"),
    };
    assert_eq!(stream.get("shk").unwrap(), &Plist::Data(shk.to_vec()));
    assert_eq!(stream.get("spf").unwrap().as_integer(), Some(352));
    assert_eq!(stream.get("controlPort").unwrap().as_integer(), Some(6001));
}

/// The SETUP session body announces NTP timing at bae's timing port, no PTP
/// clock, which bae doesn't run, and this device's name.
#[test]
fn setup_session_body_announces_ntp_timing() {
    let body = setup_session_body("group", "session", "AA:BB:CC:DD:EE:FF", 6002, "Kitchen Mac");
    assert_eq!(body.get("name").unwrap().as_string(), Some("Kitchen Mac"));
    assert_eq!(body.get("timingProtocol").unwrap().as_string(), Some("NTP"));
    assert_eq!(body.get("timingPort").unwrap().as_integer(), Some(6002));
    assert!(body.get("timingPeerInfo").is_none());
}

#[test]
fn set_peers_body_is_an_ip_array() {
    let peers = vec!["10.0.0.2".parse().unwrap(), "10.0.0.9".parse().unwrap()];
    let body = set_peers_body(&peers);
    match body {
        Plist::Array(items) => {
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].as_string(), Some("10.0.0.2"));
        }
        _ => panic!("SETPEERS is an array"),
    }
}

#[test]
fn parse_stream_ports_reads_the_response() {
    let response = Plist::Dict(vec![(
        "streams".to_string(),
        Plist::Array(vec![Plist::Dict(vec![
            ("dataPort".to_string(), Plist::Integer(7000)),
            ("controlPort".to_string(), Plist::Integer(7001)),
        ])]),
    )]);
    let ports = parse_stream_ports(&response).unwrap();
    assert_eq!(ports.data_port, 7000);
    assert_eq!(ports.control_port, 7001);
}

/// The whole control sequence runs over a real encrypted socket against a
/// scripted fake receiver that decrypts each request with the pair-verify
/// key, asserts the order and the decoded plist bodies, and replies encrypted.
#[test]
fn setup_sequence_runs_over_the_encrypted_channel() {
    let shared = [0x33u8; 32];
    let shk = audio_key(&shared);
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();

    let server = bae_util::test_spawn::thread(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut writer = stream;
        // The receiver's write key is the sender's read key and vice versa.
        let (write, read) = control_keys(&shared);
        let mut channel = HapChannel::from_keys(&read, &write);

        let mut methods = Vec::new();
        let mut saw_shk = false;
        let mut saw_peers = false;

        for step in 0..4 {
            let ReadRequest { method, cseq, body, .. } =
                read_encrypted_request(&mut reader, &mut channel);
            match method.as_str() {
                "SETUP" if body.get("streams").is_some() => {
                    let stream = match body.get("streams").unwrap() {
                        Plist::Array(items) => items[0].clone(),
                        _ => unreachable!(),
                    };
                    saw_shk = stream.get("shk") == Some(&Plist::Data(shk.to_vec()));
                }
                "SETPEERS" => saw_peers = matches!(body, Plist::Array(_)),
                _ => {}
            }
            methods.push(method.clone());

            // Reply. SETUP(session) returns the event port; SETUP(stream)
            // returns the receiver's audio/control ports; the rest are empty.
            let body_bytes = match (method.as_str(), step) {
                ("SETUP", 0) => bplist::encode(&Plist::Dict(vec![(
                    "eventPort".to_string(),
                    Plist::Integer(7010),
                )])),
                ("SETUP", 1) => bplist::encode(&Plist::Dict(vec![(
                    "streams".to_string(),
                    Plist::Array(vec![Plist::Dict(vec![
                        ("dataPort".to_string(), Plist::Integer(7000)),
                        ("controlPort".to_string(), Plist::Integer(7001)),
                    ])]),
                )])),
                _ => Vec::new(),
            };
            let response = build_response(&cseq, &body_bytes);
            writer.write_all(&channel.seal(&response)).unwrap();
            writer.flush().unwrap();
        }
        (methods, saw_shk, saw_peers)
    });

    let socket = ReceiverSocket::unwatched(addr).unwrap();
    let local_ip = socket.local_addr().unwrap().ip();
    let mut control = Ap2Control::new(socket, &shared, "rtsp://x/1", test_sender(), None);
    let params = Ap2SetupParams {
        group_uuid: "group".to_string(),
        session_uuid: "session".to_string(),
        mac_address: "AA:BB:CC:DD:EE:FF".to_string(),
        local_control_port: 6001,
        local_timing_port: 6002,
        peers: vec![local_ip, addr.ip()],
    };
    let ports = control.run_setup_sequence(&shk, &params).unwrap();
    assert_eq!(ports.data_port, 7000);
    assert_eq!(ports.control_port, 7001);

    let (methods, saw_shk, saw_peers) = server.join().unwrap();
    assert_eq!(methods, vec!["SETUP", "SETUP", "SETPEERS", "RECORD"]);
    assert!(saw_shk, "the SETUP stream body carried the derived audio key");
    assert!(saw_peers, "SETPEERS carried an IP array");
}

/// One RTSP request as the fake receiver reads it.
struct ReadRequest {
    method: String,
    cseq: String,
    /// The decoded plist body (empty dict when there's no body).
    body: Plist,
    authorization: Option<String>,
    rtp_info: Option<String>,
    client_name: Option<String>,
}

/// Read one encrypted RTSP request from the fake receiver's socket: decrypt
/// blocks until a full request is parsed.
fn read_encrypted_request(reader: &mut impl Read, channel: &mut HapChannel) -> ReadRequest {
    let mut plaintext = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(parsed) = try_parse_request(&plaintext) {
            return parsed;
        }
        let read = reader.read(&mut chunk).unwrap();
        assert!(read > 0, "receiver socket closed early");
        channel.feed(&chunk[..read]);
        while let Some(block) = channel.next_block().unwrap() {
            plaintext.extend_from_slice(&block);
        }
    }
}

/// Parse an RTSP request from decrypted plaintext, or `None` if incomplete.
fn try_parse_request(bytes: &[u8]) -> Option<ReadRequest> {
    let mut cursor = std::io::Cursor::new(bytes);
    let mut line = String::new();
    if cursor.read_line(&mut line).ok()? == 0 || !line.ends_with('\n') {
        return None;
    }
    let method = line.split(' ').next()?.to_string();
    let mut cseq = String::new();
    let mut authorization = None;
    let mut rtp_info = None;
    let mut client_name = None;
    let mut content_length = 0usize;
    loop {
        let mut header = String::new();
        if cursor.read_line(&mut header).ok()? == 0 || !header.ends_with('\n') {
            return None;
        }
        let header = header.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            break;
        }
        if let Some((k, v)) = header.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "cseq" => cseq = v.trim().to_string(),
                "authorization" => authorization = Some(v.trim().to_string()),
                "rtp-info" => rtp_info = Some(v.trim().to_string()),
                "x-apple-client-name" => client_name = Some(v.trim().to_string()),
                "content-length" => {
                    content_length = v.trim().parse().expect("valid content-length")
                }
                _ => {}
            }
        }
    }
    let consumed = cursor.position() as usize;
    if bytes.len() < consumed + content_length {
        return None;
    }
    let body_bytes = &bytes[consumed..consumed + content_length];
    let body = if content_length == 0 {
        Plist::Dict(Vec::new())
    } else {
        bplist::decode(body_bytes).unwrap()
    };
    Some(ReadRequest { method, cseq, body, authorization, rtp_info, client_name })
}

fn build_response(cseq: &str, body: &[u8]) -> Vec<u8> {
    let mut out =
        format!("RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nContent-Length: {}\r\n\r\n", body.len())
            .into_bytes();
    out.extend_from_slice(body);
    out
}

// -- Full AirPlay 2 session against a scripted fake receiver --

use crate::airplay::fake_receiver::{
    serve_transient_pair_setup, CodeReceiver, PairedController, ReceiverCode, Served,
};
use crate::airplay::pairing::public_key;
use crate::airplay::pairing_keys::{ControllerIdentity, KeptPairing, PairingKeys};
use crate::airplay::receiver_socket::{ReceiverSocket, ReceiverStop, CONTROL_TIMEOUT};
use bae_playback::airplay_output::AirPlayStreamControl;
use bae_playback::airplay_output::PcmSource;
use bae_util::test_channels::HANG_GUARD;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use std::net::UdpSocket;
use std::time::Duration;

/// A source that yields `packets` packets of full-scale stereo frames (each
/// sample `0x0102`), then nothing.
struct FixedSource {
    packets_left: usize,
}
impl PcmSource for FixedSource {
    fn next_frames(&mut self, out: &mut [i16]) -> usize {
        if self.packets_left == 0 {
            return 0;
        }
        self.packets_left -= 1;
        out.fill(0x0102);
        out.len() / 2
    }
}

/// What the fake receiver captured over one full session.
struct Captured {
    methods: Vec<String>,
    saw_shk: bool,
    timing_protocol: String,
    /// The sender's name each encrypted request gave in
    /// `X-Apple-Client-Name`, in order.
    client_names: Vec<Option<String>>,
    /// The `name` SETUP (session) gave the sender.
    session_name: Option<String>,
    /// The second byte of the first datagram on its control port: a sync
    /// packet's marker and type.
    sync_type: u8,
    pcm: Vec<u8>,
}

/// The latency a session settled on: the frames it paces by, and the time it
/// tells playback through [`AirPlayStreamControl::latency`].
struct SessionLatency {
    paced_frames: u64,
    told: Duration,
}

/// How the fake receiver pairs at the start of a session.
enum ReceiverPairing {
    /// Transient pair-setup.
    Transient,
    /// Pair-verify, accepting the controllers this receiver paired with.
    Verify(CodeReceiver),
}

/// A receiver bae paired with by code, and what bae kept from it.
fn paired_by_code() -> (CodeReceiver, KeptPairing) {
    let controller = ControllerIdentity { id: "controller".to_string(), seed: [0x11; 32] };
    let mut receiver = CodeReceiver::new(ReceiverCode::pins(&[]));
    receiver.paired.push(PairedController {
        id: controller.id.clone().into_bytes(),
        public: public_key(&controller.seed),
    });
    let keys = PairingKeys {
        controller,
        receiver_id: receiver.identity.id.clone(),
        receiver_public: receiver.identity.public(),
    };
    (receiver, KeptPairing { keys, password: None })
}

/// Run a whole AirPlay 2 session against the scripted fake receiver, the
/// receiver reporting `audio_latency` frames on its SETUP stream response (or
/// none), returning what the receiver saw and the latency the session settled
/// on.
fn run_full_ap2_session(audio_latency: Option<u64>) -> (Captured, SessionLatency) {
    run_ap2_session(audio_latency, Ap2Auth::Transient, ReceiverPairing::Transient)
}

/// A timing request (`0x52`) whose transmit time is `transmit`, as a receiver
/// sends one to the sender's timing port.
fn timing_request(transmit: [u8; 8]) -> [u8; 32] {
    let mut request = [0u8; 32];
    request[0] = 0x80;
    request[1] = 0xD2;
    request[3] = 0x07;
    request[24..].copy_from_slice(&transmit);
    request
}

/// Sync its clock with the sender at the timing port SETUP (session) named,
/// as a Mac's AirPlay Receiver does before it answers SETUP (stream): send a
/// timing request and wait for the answer, which echoes the request's
/// transmit time.
fn sync_clock(timing_port: u16) {
    let socket = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
    socket.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let transmit = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
    socket.send_to(&timing_request(transmit), ("127.0.0.1", timing_port)).unwrap();
    let mut reply = [0u8; 64];
    let (len, _) =
        socket.recv_from(&mut reply).expect("the sender answers timing before SETUP (stream)");
    assert_eq!(len, 32);
    assert_eq!(reply[1], 0xD3, "a timing response");
    assert_eq!(reply[8..16], transmit, "the response echoes the request's transmit time");
}

/// [`run_full_ap2_session`], with the sender pairing as `auth` and the
/// receiver as `pairing`.
fn run_ap2_session(
    audio_latency: Option<u64>,
    auth: Ap2Auth,
    pairing: ReceiverPairing,
) -> (Captured, SessionLatency) {
    let tcp = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = tcp.local_addr().unwrap();
    // Bind the audio (data) socket up front so its real port rides in SETUP.
    let data_udp = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
    data_udp.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let data_port = data_udp.local_addr().unwrap().port();
    let control_udp = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
    control_udp.set_read_timeout(Some(HANG_GUARD)).unwrap();
    let control_port = control_udp.local_addr().unwrap().port();

    let server = bae_util::test_spawn::thread(move || {
        let (stream, _) = tcp.accept().unwrap();
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut writer = stream;

        // -- Pairing over the plain socket: transient pair-setup with real SRP,
        // or pair-verify. Every byte after it is HAP blocks keyed from the
        // secret it gave.
        let shared = match pairing {
            ReceiverPairing::Transient => serve_transient_pair_setup(&mut reader, &mut writer)
                .expect("the sender pairs the way a receiver reads it"),
            ReceiverPairing::Verify(mut receiver) => {
                match receiver.serve(&mut reader, &mut writer) {
                    Served::Verified(shared) => shared.to_vec(),
                    Served::Closed => panic!("the sender closed before pair-verify finished"),
                }
            }
        };

        // -- Encrypted control channel, keyed from the pairing's secret.
        let (write, read) = control_keys(&shared);
        let mut channel = HapChannel::from_keys(&read, &write);
        let shk = audio_key(&shared);

        let mut methods = Vec::new();
        let mut saw_shk = false;
        let mut timing_protocol = String::new();
        let mut timing_port = None;
        let mut client_names = Vec::new();
        let mut session_name = None;
        for step in 0..4 {
            let ReadRequest { method, cseq, body, client_name, .. } =
                read_encrypted_request(&mut reader, &mut channel);
            client_names.push(client_name);
            if method == "SETUP" && body.get("streams").is_some() {
                if let Plist::Array(items) = body.get("streams").unwrap() {
                    saw_shk = items[0].get("shk") == Some(&Plist::Data(shk.to_vec()));
                }
            }
            if method == "SETUP" && body.get("timingProtocol").is_some() {
                timing_protocol =
                    body.get("timingProtocol").and_then(Plist::as_string).unwrap_or("").to_string();
                timing_port = body.get("timingPort").and_then(Plist::as_integer);
                session_name = body.get("name").and_then(Plist::as_string).map(String::from);
            }
            if method == "SETUP" && body.get("streams").is_some() {
                sync_clock(timing_port.expect("SETUP (session) named the timing port") as u16);
            }
            methods.push(method.clone());
            let reply = match (method.as_str(), step) {
                ("SETUP", 0) => {
                    bplist::encode(&Plist::Dict(vec![("eventPort".to_string(), Plist::Integer(1))]))
                }
                ("SETUP", 1) => {
                    let mut stream = vec![
                        ("dataPort".to_string(), Plist::Integer(u64::from(data_port))),
                        ("controlPort".to_string(), Plist::Integer(u64::from(control_port))),
                    ];
                    if let Some(frames) = audio_latency {
                        stream.push(("audioLatency".to_string(), Plist::Integer(frames)));
                    }
                    bplist::encode(&Plist::Dict(vec![(
                        "streams".to_string(),
                        Plist::Array(vec![Plist::Dict(stream)]),
                    )]))
                }
                _ => Vec::new(),
            };
            writer.write_all(&channel.seal(&build_response(&cseq, &reply))).unwrap();
            writer.flush().unwrap();
        }

        // -- Receive one audio datagram and decrypt it with the shk-derived key.
        let mut buf = [0u8; 4096];
        let (len, _from) = data_udp.recv_from(&mut buf).unwrap();
        let datagram = &buf[..len];
        let header = &datagram[..12];
        let nonce_tail = &datagram[len - 8..];
        let ciphertext = &datagram[12..len - 8];
        let mut nonce = [0u8; 12];
        nonce[4..].copy_from_slice(nonce_tail);
        let audio_cipher = ChaCha20Poly1305::new(Key::from_slice(&shk));
        let pcm = audio_cipher
            .decrypt(Nonce::from_slice(&nonce), Payload { msg: ciphertext, aad: &header[4..12] })
            .expect("audio datagram decrypts with the shk-derived key");

        let mut sync = [0u8; 64];
        control_udp.recv_from(&mut sync).expect("the sender sends sync packets");

        Captured {
            methods,
            saw_shk,
            timing_protocol,
            client_names,
            session_name,
            sync_type: sync[1],
            pcm,
        }
    });

    // The sender: pair, set up, and stream five packets of known PCM.
    let session = Ap2Session::start(
        &bae_diagnostics::Diagnostics::noop(),
        addr.ip(),
        addr.port(),
        "Kitchen Mac",
        &auth,
        crate::airplay::stream::PcmFeed::new(
            Box::new(FixedSource { packets_left: 5 }),
            bae_playback::airplay_output::PcmWake::unattached(),
        ),
        bae_playback::airplay_output::AirPlayFailed::ignored(),
        Arc::new(crate::airplay::stream::SystemClock::new()),
        &coven::SequentialIds::new(),
        &ReceiverStop::new(),
    )
    .expect("AirPlay 2 session starts");

    let captured = server.join().unwrap();
    let paced_frames = session.control.stream.latency_frames();
    let session: Arc<dyn AirPlayStreamControl> = Arc::new(session);
    let told = session.latency();
    drop(session);
    (captured, SessionLatency { paced_frames, told })
}

/// A full session: the control order, the shk, NTP timing that bae answers
/// before the receiver answers SETUP (stream), sync packets that anchor the
/// stream, and the decrypted PCM, at the default latency for a receiver that
/// reports none.
#[test]
fn full_ap2_session_pairs_sets_up_and_streams_encrypted_audio() {
    let (c, latency) = run_full_ap2_session(None);
    assert_eq!(
        latency.told,
        Duration::from_secs(2),
        "a receiver that reports no latency gets the 2 s default"
    );
    assert_eq!(
        c.methods,
        vec!["SETUP", "SETUP", "SETPEERS", "RECORD"],
        "the AirPlay 2 control sequence runs in order over the encrypted channel"
    );
    assert!(c.saw_shk, "SETUP carried the shk audio key derived from the pair-setup key");
    assert_eq!(c.timing_protocol, "NTP");
    assert_eq!(c.sync_type, 0xD4, "the control port gets sync packets");
    // One packet = 352 stereo frames of 0x0102, little-endian.
    assert_eq!(c.pcm.len(), 352 * 2 * 2);
    assert_eq!(&c.pcm[..4], &[0x02, 0x01, 0x02, 0x01]);
}

/// A session names this device to the receiver in SETUP (session)'s `name`
/// and in `X-Apple-Client-Name` on every encrypted request, so the
/// receiver's prompt to accept the cast says who casts. Sabotage: drop the
/// header from the sender headers, or the `name` from the body, and the
/// receiver records none.
#[test]
fn an_ap2_session_names_this_device_to_the_receiver() {
    let (c, _) = run_full_ap2_session(None);
    assert_eq!(c.session_name.as_deref(), Some("Kitchen Mac"));
    assert_eq!(c.client_names, vec![Some("Kitchen Mac".to_string()); 4]);
}

/// A receiver that reports its `audioLatency` (11 025 frames, 0.25 s): the
/// session paces by it, and playback is told that latency, not the ~2 s
/// default.
#[test]
fn playback_is_told_the_latency_the_receiver_reports() {
    let (_, latency) = run_full_ap2_session(Some(11_025));
    assert_eq!(latency.paced_frames, 11_025, "the session paces by the reported latency");
    assert_eq!(
        latency.told,
        Duration::from_millis(250),
        "playback offsets by the latency the session paces by"
    );
}

/// A session with a kept pairing pair-verifies, and its control channel and
/// audio are keyed from the pair-verify secret.
#[test]
fn a_session_with_a_kept_pairing_is_keyed_from_pair_verify() {
    let (receiver, kept) = paired_by_code();
    let (c, _) = run_ap2_session(None, Ap2Auth::Verify(kept), ReceiverPairing::Verify(receiver));
    assert_eq!(c.methods, vec!["SETUP", "SETUP", "SETPEERS", "RECORD"]);
    assert!(c.saw_shk, "SETUP carried the audio key derived from the pair-verify secret");
    assert_eq!(c.pcm.len(), 352 * 2 * 2);
}

/// A session start whose receiver forgot this device fails as the pairing
/// lost, and the sink names the receiver, so playback can say which one.
#[test]
fn a_session_start_on_a_receiver_that_forgot_this_device_names_it() {
    use bae_playback::airplay_output::AirPlaySink;
    let (mut receiver, kept) = paired_by_code();
    receiver.paired.clear();
    let tcp = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = tcp.local_addr().unwrap();
    let server = bae_util::test_spawn::thread(move || {
        let (mut stream, _) = tcp.accept().unwrap();
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        receiver.serve(&mut reader, &mut stream)
    });
    let device = bae_playback::renderer::CastReceiver {
        id: "AA01".to_string(),
        name: "Kitchen".to_string(),
        kind: bae_playback::renderer::RendererKind::AirPlay,
        model: None,
        address: addr.ip().to_string(),
        takes_volume: true,
    };
    let sink = crate::airplay::sink::Ap2Sink::new(
        addr.ip(),
        addr.port(),
        "Kitchen Mac".to_string(),
        Ap2Auth::Verify(kept),
        device.clone(),
        Arc::new(coven::SequentialIds::new()),
        bae_diagnostics::Diagnostics::noop(),
        ReceiverStop::new(),
    );
    let Err(error) = sink.start(
        Box::new(FixedSource { packets_left: 0 }),
        bae_playback::airplay_output::PcmWake::unattached(),
        bae_playback::airplay_output::AirPlayFailed::ignored(),
    ) else {
        panic!("a receiver that forgot this device starts no session");
    };
    assert!(
        matches!(&error, bae_playback::AudioError::AirPlayPairingLost(receiver) if *receiver == device),
        "{error}"
    );
    assert_eq!(server.join().unwrap(), Served::Closed);
}

/// The Digest answer a receiver with the password `hunter2` takes for a
/// `method` request to `rtsp://x/1`, after its challenge (realm `airplay`,
/// nonce `9a4b3c`): fixed values, their MD5s computed apart from bae's code
/// (Python's hashlib).
fn accepted_digest(method: &str) -> Option<String> {
    let response = match method {
        "FLUSH" => "cbdbfe8782ed7c2cd9275817b7c74a0c",
        "TEARDOWN" => "63ffa8fa35320ce80aed5535504c816f",
        _ => return None,
    };
    Some(format!(
        r#"Digest username="", realm="airplay", nonce="9a4b3c", uri="rtsp://x/1", response="{response}""#
    ))
}

/// Serve `requests` encrypted requests the way a receiver with the password
/// `hunter2` does: a request without the right Digest answer gets a 401
/// challenge. Returns each request's method and whether the receiver took it.
fn serve_digest_receiver(
    listener: TcpListener,
    shared: [u8; 32],
    requests: usize,
) -> std::thread::JoinHandle<Vec<(String, bool)>> {
    bae_util::test_spawn::thread(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut writer = stream;
        let (write, read) = control_keys(&shared);
        let mut channel = HapChannel::from_keys(&read, &write);
        let mut seen = Vec::new();
        for _ in 0..requests {
            let ReadRequest { method, cseq, authorization, .. } =
                read_encrypted_request(&mut reader, &mut channel);
            let took = authorization.is_some() && authorization == accepted_digest(&method);
            let response = if took {
                build_response(&cseq, &[])
            } else {
                format!(
                    "RTSP/1.0 401 Unauthorized\r\nCSeq: {cseq}\r\n\
                     WWW-Authenticate: Digest realm=\"airplay\", nonce=\"9a4b3c\"\r\n\
                     Content-Length: 0\r\n\r\n"
                )
                .into_bytes()
            };
            writer.write_all(&channel.seal(&response)).unwrap();
            writer.flush().unwrap();
            seen.push((method, took));
        }
        seen
    })
}

/// A receiver with a password answers the first request after pair-verify
/// with a Digest challenge; the session answers it with the kept password,
/// and every later request carries the answer.
#[test]
fn a_digest_challenge_is_answered_with_the_password_on_every_later_request() {
    let shared = [0x33u8; 32];
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let server = serve_digest_receiver(listener, shared, 3);

    let socket = ReceiverSocket::unwatched(addr).unwrap();
    let mut control =
        Ap2Control::new(socket, &shared, "rtsp://x/1", test_sender(), Some("hunter2".to_string()));
    control.flush(RtpPosition::START).unwrap();
    control.teardown().unwrap();

    assert_eq!(
        server.join().unwrap(),
        [("FLUSH".to_string(), false), ("FLUSH".to_string(), true), ("TEARDOWN".to_string(), true),]
    );
}

/// A receiver that refuses the kept password no longer accepts what bae kept
/// for it.
#[test]
fn a_refused_password_is_the_pairing_lost() {
    let shared = [0x33u8; 32];
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let server = serve_digest_receiver(listener, shared, 2);

    let socket = ReceiverSocket::unwatched(addr).unwrap();
    let mut control =
        Ap2Control::new(socket, &shared, "rtsp://x/1", test_sender(), Some("old".to_string()));
    let refused = control.flush(RtpPosition::START).unwrap_err();
    assert!(matches!(refused, Ap2Error::Pairing(PairingError::PairingLost)), "{refused:?}");
    assert_eq!(server.join().unwrap().len(), 2);
}

/// Without a password, a 401 is the request's refusal.
#[test]
fn a_401_without_a_password_is_the_request_refused() {
    let shared = [0x33u8; 32];
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let server = serve_digest_receiver(listener, shared, 1);

    let socket = ReceiverSocket::unwatched(addr).unwrap();
    let mut control = Ap2Control::new(socket, &shared, "rtsp://x/1", test_sender(), None);
    let refused = control.flush(RtpPosition::START).unwrap_err();
    assert!(matches!(refused, Ap2Error::Rejected { status: 401, .. }), "{refused:?}");
    server.join().unwrap();
}

/// A FLUSH names the packet the sender sends next in its `RTP-Info`, which a
/// Mac's AirPlay Receiver requires: it answers 400 to a FLUSH without one.
/// Sabotage: drop the header, and the receiver refuses the pause.
#[test]
fn a_flush_names_the_packet_the_sender_sends_next() {
    let shared = [0x33u8; 32];
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let server = bae_util::test_spawn::thread(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut writer = stream;
        let (write, read) = control_keys(&shared);
        let mut channel = HapChannel::from_keys(&read, &write);
        let request = read_encrypted_request(&mut reader, &mut channel);
        let response = match request.rtp_info {
            Some(_) => build_response(&request.cseq, &[]),
            None => format!(
                "RTSP/1.0 400 Bad Request\r\nCSeq: {}\r\nContent-Length: 0\r\n\r\n",
                request.cseq
            )
            .into_bytes(),
        };
        writer.write_all(&channel.seal(&response)).unwrap();
        writer.flush().unwrap();
        (request.method, request.rtp_info)
    });

    let socket = ReceiverSocket::unwatched(addr).unwrap();
    let mut control = Ap2Control::new(socket, &shared, "rtsp://x/1", test_sender(), None);
    control.flush(RtpPosition { sequence: 250, timestamp: 88_000 }).unwrap();

    assert_eq!(
        server.join().unwrap(),
        ("FLUSH".to_string(), Some("seq=250;rtptime=88000".to_string()))
    );
}

/// An AirPlay 2 receiver that answers a session's pairing and setup and no
/// request after them. Returns its port, the method of each later request it
/// reads until the sender closes the connection, and its RTP sockets.
fn receiver_that_stops_answering() -> (u16, std::sync::mpsc::Receiver<String>, [UdpSocket; 2]) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let rtp = [(); 2].map(|()| UdpSocket::bind(("127.0.0.1", 0)).unwrap());
    let [data, control] = [0, 1].map(|at| u64::from(rtp[at].local_addr().unwrap().port()));
    let (ask, asked) = std::sync::mpsc::channel();
    bae_util::test_spawn::thread(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut writer = stream;
        let shared = serve_transient_pair_setup(&mut reader, &mut writer)
            .expect("the sender pairs the way a receiver reads it");
        let (write, read) = control_keys(&shared);
        let mut channel = HapChannel::from_keys(&read, &write);
        // SETUP (session), SETUP (stream), SETPEERS and RECORD.
        for step in 0..4 {
            let request = read_encrypted_request(&mut reader, &mut channel);
            let body = if step == 1 {
                let ports = Plist::Dict(vec![
                    ("dataPort".to_string(), Plist::Integer(data)),
                    ("controlPort".to_string(), Plist::Integer(control)),
                ]);
                bplist::encode(&Plist::Dict(vec![(
                    "streams".to_string(),
                    Plist::Array(vec![ports]),
                )]))
            } else {
                bplist::encode(&Plist::Dict(Vec::new()))
            };
            writer.write_all(&channel.seal(&build_response(&request.cseq, &body))).unwrap();
        }
        // The later requests are one block each, read until the sender closes.
        let mut chunk = [0u8; 4096];
        while let Ok(read @ 1..) = std::io::Read::read(&mut reader, &mut chunk) {
            channel.feed(&chunk[..read]);
            while let Some(block) = channel.next_block().expect("the block opens") {
                let text = String::from_utf8_lossy(&block);
                let method = text.split(' ').next().unwrap_or_default().to_string();
                // A test that has ended reads no more.
                ask.send(method).ok();
            }
        }
    });
    (port, asked, rtp)
}

/// A close of a session whose receiver stopped answering sends TEARDOWN, and
/// no FLUSH for the pause it brings, and waits for no reply.
#[test]
fn a_close_tears_down_an_ap2_session_whose_receiver_stopped_answering() {
    let (port, asked, _rtp) = receiver_that_stops_answering();
    let stop = ReceiverStop::new();
    let session = Ap2Session::start(
        &bae_diagnostics::Diagnostics::noop(),
        [127, 0, 0, 1].into(),
        port,
        "Kitchen Mac",
        &Ap2Auth::Transient,
        crate::airplay::stream::PcmFeed::new(
            Box::new(FixedSource { packets_left: 0 }),
            bae_playback::airplay_output::PcmWake::unattached(),
        ),
        bae_playback::airplay_output::AirPlayFailed::ignored(),
        Arc::new(crate::airplay::stream::SystemClock::new()),
        &coven::SequentialIds::new(),
        &stop,
    )
    .expect("the session starts");

    let closing = std::time::Instant::now();
    stop.end();
    session.flush().expect("a closing session's pause asks the receiver nothing");
    drop(session);

    let took = closing.elapsed();
    assert!(took < CONTROL_TIMEOUT, "the close took {took:?}");
    assert_eq!(asked.recv_timeout(HANG_GUARD).expect("a request arrives"), "TEARDOWN");
    assert_eq!(
        asked.recv_timeout(HANG_GUARD),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
    );
}
