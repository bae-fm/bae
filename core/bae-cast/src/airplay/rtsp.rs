//! A minimal RTSP client for the AirPlay control connection.
//!
//! RTSP is HTTP-shaped: a request line, `Key: Value` headers, a blank line, then
//! an optional body, with a monotonic `CSeq` header pairing each response to its
//! request. AirPlay drives both dialects over this one connection — OPTIONS,
//! ANNOUNCE, SETUP, RECORD, SET_PARAMETER, FLUSH, TEARDOWN (§7.1 of the
//! openairplay spec), plus the AirPlay 2 pairing POSTs.
//!
//! The request/response *codec* here is pure and independently tested; the
//! [`RtspConnection`] wraps it over a TCP stream and owns the `CSeq` counter and
//! the session's shared headers. The session (which issues the per-dialect
//! sequence) lives above this and drives it from its own thread, the way the Cast
//! and UPnP channels own their sockets.

use std::io::{self, BufRead, BufReader, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

use super::digest::{DigestAnswer, DigestPassword, Unauthorized};
use super::owner_wait::OwnerWait;

/// How long the control connection waits on the receiver — to connect, or for
/// a request to go out or its reply to come back — before the operation fails.
/// A receiver on the local network answers well within it.
pub(super) const CONTROL_TIMEOUT: Duration = Duration::from_secs(10);

/// The RTSP methods AirPlay uses. `Method::Other` carries a verb the scripted
/// test receiver reads that it has no variant for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Method {
    Options,
    Announce,
    Setup,
    Record,
    SetParameter,
    Flush,
    Teardown,
    Post,
    /// AirPlay 2 timing-peer list (`SETPEERS`).
    SetPeers,
    #[cfg(test)]
    Other(String),
}

impl Method {
    pub(crate) fn as_str(&self) -> &str {
        match self {
            Method::Options => "OPTIONS",
            Method::Announce => "ANNOUNCE",
            Method::Setup => "SETUP",
            Method::Record => "RECORD",
            Method::SetParameter => "SET_PARAMETER",
            Method::Flush => "FLUSH",
            Method::Teardown => "TEARDOWN",
            Method::Post => "POST",
            Method::SetPeers => "SETPEERS",
            #[cfg(test)]
            Method::Other(s) => s,
        }
    }
}

/// One RTSP request: a method, a request URI, ordered headers, and a body. The
/// `CSeq`, `User-Agent`, and `Session` headers are added by [`RtspConnection`],
/// not carried here, so a request value only names what's specific to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RtspRequest {
    pub method: Method,
    pub uri: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// The `Content-Type` for a request with a body, serialized as its own header.
    pub content_type: Option<String>,
}

impl RtspRequest {
    /// A request with no body (OPTIONS, RECORD, FLUSH, TEARDOWN).
    pub(crate) fn new(method: Method, uri: impl Into<String>) -> Self {
        RtspRequest {
            method,
            uri: uri.into(),
            headers: Vec::new(),
            body: Vec::new(),
            content_type: None,
        }
    }

    /// A request carrying a typed body (ANNOUNCE's SDP, SET_PARAMETER's text, a
    /// pairing plist/TLV8).
    pub(crate) fn with_body(
        method: Method,
        uri: impl Into<String>,
        content_type: impl Into<String>,
        body: Vec<u8>,
    ) -> Self {
        RtspRequest {
            method,
            uri: uri.into(),
            headers: Vec::new(),
            body,
            content_type: Some(content_type.into()),
        }
    }

    pub(crate) fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    /// Serialize the request onto the wire. `cseq` and any `extra` connection
    /// headers (User-Agent, Session) are written after the request's own headers;
    /// `Content-Length` is always emitted (0 for a bodyless request), matching
    /// what receivers expect.
    pub(crate) fn serialize(&self, cseq: u32, extra: &[(String, String)]) -> Vec<u8> {
        let mut head =
            format!("{} {} RTSP/1.0\r\nCSeq: {cseq}\r\n", self.method.as_str(), self.uri);
        for (key, value) in extra.iter().chain(&self.headers) {
            head.push_str(&format!("{key}: {value}\r\n"));
        }
        if let Some(content_type) = &self.content_type {
            head.push_str(&format!("Content-Type: {content_type}\r\n"));
        }
        head.push_str(&format!("Content-Length: {}\r\n\r\n", self.body.len()));
        let mut out = head.into_bytes();
        out.extend_from_slice(&self.body);
        out
    }
}

/// One parsed RTSP response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RtspResponse {
    pub status: u16,
    pub reason: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl RtspResponse {
    /// A header value looked up case-insensitively (RTSP header names are).
    pub(crate) fn header(&self, key: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
    }

    pub(crate) fn cseq(&self) -> Option<u32> {
        self.header("CSeq").and_then(|v| v.trim().parse().ok())
    }

    pub(crate) fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Read one response from `reader`: the status line, headers to the blank
    /// line, then exactly `Content-Length` body bytes (none when the header is
    /// absent).
    pub(crate) fn read_from(reader: &mut impl BufRead) -> io::Result<RtspResponse> {
        let mut status_line = String::new();
        if reader.read_line(&mut status_line)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "RTSP connection closed before a response",
            ));
        }
        let (status, reason) = parse_status_line(&status_line)?;

        let mut headers = Vec::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "RTSP headers truncated"));
            }
            let line = line.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                break;
            }
            if let Some((key, value)) = line.split_once(':') {
                headers.push((key.trim().to_string(), value.trim().to_string()));
            }
        }

        // A missing Content-Length means no body; a present-but-malformed one is a
        // protocol error, not silently an empty body (which would desync the
        // stream and mask a corrupt response).
        let content_length =
            match headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("Content-Length")) {
                Some((_, v)) => v.trim().parse::<usize>().map_err(|error| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("malformed RTSP Content-Length: {v:?}: {error}"),
                    )
                })?,
                None => 0,
            };
        let mut body = vec![0u8; content_length];
        reader.read_exact(&mut body)?;

        Ok(RtspResponse { status, reason, headers, body })
    }
}

fn parse_status_line(line: &str) -> io::Result<(u16, String)> {
    // `RTSP/1.0 200 OK`
    let mut parts = line.trim_end().splitn(3, ' ');
    let version = parts.next().unwrap_or("");
    if !version.starts_with("RTSP/") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("not an RTSP status line: {line:?}"),
        ));
    }
    let status = parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing RTSP status code"))?;
    let reason = parts.next().unwrap_or("").trim().to_string();
    Ok((status, reason))
}

/// Who sends a connection's requests, which every request on it says: the
/// sender software (`User-Agent`), which receivers key some behavior off, and
/// this device's name (`X-Apple-Client-Name`), which a receiver shows its
/// owner beside a PIN and in the prompt to accept the cast. tvOS 27 and
/// HomeView show no PIN, and log `clientName is nil`, without the name (pyatv
/// issues 2866 and 2950); OwnTone sends both on every request.
#[derive(Debug, Clone)]
pub(crate) struct SenderIdentity {
    user_agent: String,
    client_name: String,
}

impl SenderIdentity {
    pub(crate) fn new(user_agent: impl Into<String>, client_name: impl Into<String>) -> Self {
        Self { user_agent: user_agent.into(), client_name: client_name.into() }
    }

    /// This device's name, as the receiver shows it.
    pub(crate) fn client_name(&self) -> &str {
        &self.client_name
    }

    /// The headers that say who sends a request.
    pub(crate) fn headers(&self) -> Vec<(String, String)> {
        vec![
            ("User-Agent".to_string(), self.user_agent.clone()),
            ("X-Apple-Client-Name".to_string(), self.client_name.clone()),
        ]
    }
}

/// The live RTSP control connection to a receiver: a TCP stream, the monotonic
/// `CSeq`, and the headers every request on this connection carries. Owned and
/// driven on one thread (each call blocks on the socket), matching how the Cast
/// and UPnP channels own theirs.
pub(crate) struct RtspConnection {
    writer: TcpStream,
    reader: BufReader<TcpStream>,
    cseq: u32,
    /// Who sends every request.
    sender: SenderIdentity,
    /// Set from a SETUP response's `Session` header; echoed on later requests.
    session: Option<String>,
    /// The local address the receiver sees us on, for building request URIs and
    /// SDP connection lines.
    local_addr: IpAddr,
    /// The password to answer a Digest challenge with, when bae has one.
    answer: Option<DigestAnswer>,
    /// How the first request waits for its reply, until it is sent.
    owner_wait: Option<OwnerWait>,
}

/// The status a receiver answers a request with when it wants the password
/// as HTTP Digest.
pub(crate) const UNAUTHORIZED: u16 = 401;

impl RtspConnection {
    /// Open the RTSP control connection to `addr:port`, giving up after
    /// [`CONTROL_TIMEOUT`].
    pub(crate) fn connect(addr: IpAddr, port: u16, sender: SenderIdentity) -> io::Result<Self> {
        let stream = TcpStream::connect_timeout(&SocketAddr::new(addr, port), CONTROL_TIMEOUT)?;
        stream.set_nodelay(true).ok();
        Self::from_stream(stream, sender)
    }

    /// [`Self::connect`], where the first request waits for its reply as
    /// `owner_wait` says: a receiver holds it while its owner decides.
    pub(crate) fn connect_awaiting_owner(
        addr: IpAddr,
        port: u16,
        sender: SenderIdentity,
        owner_wait: OwnerWait,
    ) -> io::Result<Self> {
        let mut conn = Self::connect(addr, port, sender)?;
        conn.owner_wait = Some(owner_wait);
        Ok(conn)
    }

    /// The connection's socket, which [`SetupStop::watch`] watches.
    ///
    /// [`SetupStop::watch`]: super::setup_stop::SetupStop::watch
    pub(crate) fn stream(&self) -> &TcpStream {
        &self.writer
    }

    /// Build a connection over an already-open stream (loopback fakes in tests use
    /// this). A read or write that waits on the receiver longer than
    /// [`CONTROL_TIMEOUT`] fails, so a receiver that stops answering without
    /// closing the connection can't hold a request — or the TEARDOWN a
    /// session's drop sends on the playback service's thread — forever.
    pub(crate) fn from_stream(stream: TcpStream, sender: SenderIdentity) -> io::Result<Self> {
        stream.set_read_timeout(Some(CONTROL_TIMEOUT))?;
        stream.set_write_timeout(Some(CONTROL_TIMEOUT))?;
        let local_addr = stream.local_addr()?.ip();
        let reader = BufReader::new(stream.try_clone()?);
        Ok(RtspConnection {
            writer: stream,
            reader,
            cseq: 0,
            sender,
            session: None,
            local_addr,
            answer: None,
            owner_wait: None,
        })
    }

    /// Answer the receiver's Digest challenge with `password`, written as
    /// `style` says. The first 401 to any request is answered and the request
    /// sent again, and every later request carries the answer. A 401 after
    /// that is the receiver refusing the password, and reaches the caller as
    /// the response. A first 401 without a Digest challenge bae can read is
    /// an error.
    pub(crate) fn answer_challenges_with(&mut self, password: DigestPassword) {
        self.answer = Some(DigestAnswer::new(password));
    }

    /// Take the underlying TCP stream back, for handing a control connection off to
    /// the encrypted transport after AirPlay 2 pair-setup. The buffered reader is
    /// dropped — safe only when the last response was fully consumed (each RTSP
    /// request reads exactly its `Content-Length` body, so nothing is left over).
    pub(crate) fn into_stream(self) -> TcpStream {
        self.writer
    }

    pub(crate) fn local_addr(&self) -> IpAddr {
        self.local_addr
    }

    #[cfg(test)]
    pub(crate) fn session(&self) -> Option<&str> {
        self.session.as_deref()
    }

    /// Send `request` and read its response, advancing `CSeq` and attaching the
    /// connection's sender and `Session` headers. A response whose `CSeq`
    /// doesn't echo the request's is a protocol error.
    pub(crate) fn request(&mut self, request: &RtspRequest) -> io::Result<RtspResponse> {
        let response = self.send(request)?;
        if response.status != UNAUTHORIZED {
            return Ok(response);
        }
        let Some(answer) = &mut self.answer else {
            return Ok(response);
        };
        match answer.unauthorized(response.header("WWW-Authenticate")) {
            Unauthorized::Challenged => self.send(request),
            Unauthorized::Refused => Ok(response),
            Unauthorized::Unreadable => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "a 401 without a Digest challenge bae can read",
            )),
        }
    }

    /// Send `request` once, with the answer to the receiver's challenge when
    /// it has made one, and read its response.
    fn send(&mut self, request: &RtspRequest) -> io::Result<RtspResponse> {
        self.cseq += 1;
        let cseq = self.cseq;

        let mut extra = self.sender.headers();
        if let Some(session) = &self.session {
            extra.push(("Session".to_string(), session.clone()));
        }
        let answer = self.answer.as_ref();
        if let Some(authorization) =
            answer.and_then(|answer| answer.authorization(request.method.as_str(), &request.uri))
        {
            extra.push(("Authorization".to_string(), authorization));
        }

        let bytes = request.serialize(cseq, &extra);
        self.writer.write_all(&bytes)?;
        self.writer.flush()?;

        if let Some(owner_wait) = self.owner_wait.take() {
            owner_wait.for_reply(&self.writer)?;
        }
        let response = RtspResponse::read_from(&mut self.reader)?;
        if let Some(echoed) = response.cseq() {
            if echoed != cseq {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("RTSP CSeq mismatch: sent {cseq}, got {echoed}"),
                ));
            }
        }
        // A SETUP response establishes the session id used for the rest of the
        // connection.
        if request.method == Method::Setup {
            if let Some(session) = response.header("Session") {
                // The session id may be followed by `;timeout=...`; keep only the id.
                let id = session.split(';').next().unwrap_or(session).trim();
                self.session = Some(id.to_string());
            }
        }
        Ok(response)
    }
}

/// A request parsed by the scripted-fake test receiver.
#[cfg(test)]
pub(super) struct ParsedRequest {
    pub(super) method: Method,
    /// The request URI (`/pair-setup`, `rtsp://…`).
    pub(super) uri: String,
    headers: Vec<(String, String)>,
    pub(super) body: Vec<u8>,
}

#[cfg(test)]
impl ParsedRequest {
    pub(super) fn header(&self, key: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
    }

    /// The request's `CSeq`, which the receiver echoes on its reply.
    pub(super) fn cseq(&self) -> &str {
        self.header("CSeq").expect("a request carries a CSeq")
    }

    /// The body as text.
    pub(super) fn body_text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Read a full RTSP request from a stream — the receiver side, used only by the
/// scripted-fake test receiver. Mirrors [`RtspResponse::read_from`]: request
/// line, headers, then the `Content-Length` body bytes. `None` when the sender
/// closed the connection before a request.
#[cfg(test)]
pub(super) fn read_request(reader: &mut impl BufRead) -> io::Result<Option<ParsedRequest>> {
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(None);
    }
    let mut words = request_line.trim_end().split(' ');
    let method = match words.next().unwrap_or("") {
        "OPTIONS" => Method::Options,
        "ANNOUNCE" => Method::Announce,
        "SETUP" => Method::Setup,
        "RECORD" => Method::Record,
        "SET_PARAMETER" => Method::SetParameter,
        "FLUSH" => Method::Flush,
        "TEARDOWN" => Method::Teardown,
        "POST" => Method::Post,
        other => Method::Other(other.to_string()),
    };
    let uri = words.next().unwrap_or("").to_string();

    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            headers.push((key.trim().to_string(), value.trim().to_string()));
        }
    }
    let content_length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("Content-Length"))
        .map_or(0, |(_, v)| v.trim().parse::<usize>().expect("valid content-length"));
    let mut body = vec![0u8; content_length];
    reader.read_exact(&mut body)?;
    Ok(Some(ParsedRequest { method, uri, headers, body }))
}

#[cfg(test)]
#[path = "rtsp_tests.rs"]
mod tests;
