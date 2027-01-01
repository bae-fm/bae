//! The `dns_sd` calls (`DNSServiceBrowse`, `DNSServiceResolve`,
//! `DNSServiceGetAddrInfo`) that browse for services, over one shared
//! connection to the system's Bonjour service, and the thread that reads its
//! answers.
//!
//! Every answer arrives in a callback that `DNSServiceProcessResult` runs on
//! the browse thread. A callback updates the [`BonjourTable`] and queues the
//! lookups it needs; the thread starts and stops them once the callback has
//! returned, so no callback calls back into `dns_sd`.

use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use bae_diagnostics::{Diagnostics, ReportedThread};
use tracing::{debug, warn};

use super::table::{parse_txt, BonjourTable, Lost, Resolved, ServiceKey, Sighting};
use crate::advert::{ChangeSource, ServiceChange, ServiceType};
use crate::transport::{Transport, TransportError};

type DnsServiceRef = *mut c_void;
type DnsServiceFlags = u32;
type DnsServiceErrorType = i32;

const NO_ERROR: DnsServiceErrorType = 0;
/// `kDNSServiceErr_PolicyDenied`: the person doesn't let bae use the local
/// network.
const POLICY_DENIED: DnsServiceErrorType = -65570;
/// A browse answer that adds a service; without it, it removes one.
const FLAGS_ADD: DnsServiceFlags = 0x2;
/// Makes the new lookup share the connection it is started on.
const FLAGS_SHARE_CONNECTION: DnsServiceFlags = 0x4000;
const INTERFACE_INDEX_ANY: u32 = 0;
const PROTOCOL_IPV4: u32 = 0x01;
const PROTOCOL_IPV6: u32 = 0x02;

type BrowseReply = extern "C" fn(
    DnsServiceRef,
    DnsServiceFlags,
    u32,
    DnsServiceErrorType,
    *const c_char,
    *const c_char,
    *const c_char,
    *mut c_void,
);
type ResolveReply = extern "C" fn(
    DnsServiceRef,
    DnsServiceFlags,
    u32,
    DnsServiceErrorType,
    *const c_char,
    *const c_char,
    u16,
    u16,
    *const u8,
    *mut c_void,
);
type GetAddrInfoReply = extern "C" fn(
    DnsServiceRef,
    DnsServiceFlags,
    u32,
    DnsServiceErrorType,
    *const c_char,
    *const libc::sockaddr,
    u32,
    *mut c_void,
);

extern "C" {
    fn DNSServiceCreateConnection(sd_ref: *mut DnsServiceRef) -> DnsServiceErrorType;
    fn DNSServiceRefSockFD(sd_ref: DnsServiceRef) -> c_int;
    fn DNSServiceProcessResult(sd_ref: DnsServiceRef) -> DnsServiceErrorType;
    fn DNSServiceRefDeallocate(sd_ref: DnsServiceRef);
    fn DNSServiceBrowse(
        sd_ref: *mut DnsServiceRef,
        flags: DnsServiceFlags,
        interface_index: u32,
        regtype: *const c_char,
        domain: *const c_char,
        callback: BrowseReply,
        context: *mut c_void,
    ) -> DnsServiceErrorType;
    fn DNSServiceResolve(
        sd_ref: *mut DnsServiceRef,
        flags: DnsServiceFlags,
        interface_index: u32,
        name: *const c_char,
        regtype: *const c_char,
        domain: *const c_char,
        callback: ResolveReply,
        context: *mut c_void,
    ) -> DnsServiceErrorType;
    fn DNSServiceGetAddrInfo(
        sd_ref: *mut DnsServiceRef,
        flags: DnsServiceFlags,
        interface_index: u32,
        protocol: u32,
        hostname: *const c_char,
        callback: GetAddrInfoReply,
        context: *mut c_void,
    ) -> DnsServiceErrorType;
}

/// A lookup the browse thread starts or stops after a callback returns.
enum Work {
    Resolve { key: ServiceKey, interface: u32 },
    LookUpHost { key: ServiceKey, interface: u32, host: String },
    Stop { key: ServiceKey },
}

/// One running `dns_sd` lookup, a sub-ref of the shared connection, and the
/// context its callback was given.
struct Lookup {
    sd_ref: DnsServiceRef,
    _context: Box<dyn std::any::Any>,
}

impl Drop for Lookup {
    fn drop(&mut self) {
        // SAFETY: `sd_ref` is a sub-ref nobody has deallocated, and the
        // connection is still open: `Driver` drops its lookups before it closes
        // the connection.
        unsafe { DNSServiceRefDeallocate(self.sd_ref) };
    }
}

/// The lookups running for one service.
#[derive(Default)]
struct Lookups {
    resolve: Option<Lookup>,
    host: Option<Lookup>,
}

/// What a resolve's or an address lookup's callback is given back.
struct LookupContext {
    driver: *mut Driver,
    key: ServiceKey,
    interface: u32,
}

/// What a browse's callback is given back.
struct BrowseContext {
    driver: *mut Driver,
    service_type: ServiceType,
}

/// Everything the browse thread owns. The callbacks reach it through a raw
/// pointer, always on the browse thread inside `DNSServiceProcessResult`, so
/// nothing else touches it at the same time.
struct Driver {
    connection: DnsServiceRef,
    browses: Vec<Lookup>,
    table: BonjourTable,
    senders: HashMap<ServiceType, mpsc::Sender<ServiceChange>>,
    pending: Vec<Work>,
    lookups: HashMap<ServiceKey, Lookups>,
    /// Bonjour refused a browse it had taken, as it does when the person
    /// doesn't let bae look on the local network. The browse ends once the
    /// callback has returned.
    refused: bool,
    /// Set when that refusal says that the person doesn't.
    not_allowed: Arc<AtomicBool>,
    /// Set when the driver is dropped, which ends the browse thread's work.
    ended: Arc<AtomicBool>,
}

impl Driver {
    fn send(&self, service_type: ServiceType, change: Option<ServiceChange>) {
        let Some(change) = change else { return };
        if let Some(sender) = self.senders.get(&service_type) {
            if sender.send(change).is_err() {
                debug!("bonjour browse: the reader of {service_type} is gone");
            }
        }
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        // A thread that panicked leaves nothing to confirm the services it
        // reported, so each is told to go away.
        if std::thread::panicking() {
            end_browse(self);
        }
        // The lookups and browses are sub-refs of the connection, so they go
        // first. Closing the connection ends everything it ran.
        self.lookups.clear();
        self.browses.clear();
        // SAFETY: `connection` is open and nothing uses it after this.
        unsafe { DNSServiceRefDeallocate(self.connection) };
        self.ended.store(true, Ordering::Release);
    }
}

/// The browse thread's handle on its driver, which it frees when it ends.
struct DriverHandle(*mut Driver);

// SAFETY: the driver is used only by the one thread this moves to: `start`
// keeps no copy of the pointer.
unsafe impl Send for DriverHandle {}

impl Drop for DriverHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer came from `Box::into_raw` and is freed only here.
        drop(unsafe { Box::from_raw(self.0) });
    }
}

/// A live browse over the system's Bonjour service: the connection's thread,
/// and the pipe that wakes it to stop.
pub struct BonjourBrowse {
    ended: Arc<AtomicBool>,
    not_allowed: Arc<AtomicBool>,
    /// Both ends of the pipe stay open until the browse is stopped, so waking a
    /// thread that has already ended writes to an open pipe.
    stop_read: RawFd,
    stop_write: RawFd,
    thread: Option<ReportedThread>,
}

fn close_pipe(read: RawFd, write: RawFd) {
    // SAFETY: both descriptors are open and no one uses them after this.
    unsafe {
        libc::close(read);
        libc::close(write);
    }
}

/// Why Bonjour refused a browse with `status`.
fn refusal(status: DnsServiceErrorType) -> TransportError {
    match status {
        POLICY_DENIED => TransportError::NotAllowed(std::io::Error::other(format!(
            "the system's Bonjour service refused with error {status}"
        ))),
        status => TransportError::Bonjour(status),
    }
}

impl BonjourBrowse {
    /// Browse for `types`, and give the changes of each through a source of
    /// its own. A type that can't be browsed for is logged under `label` and
    /// has no source; when that is each of them, the start fails.
    pub fn start(
        label: &str,
        types: &[ServiceType],
        _transport: &Transport,
        diagnostics: &Diagnostics,
    ) -> Result<(Self, Vec<(ServiceType, ChangeSource)>), TransportError> {
        let mut connection: DnsServiceRef = std::ptr::null_mut();
        // SAFETY: `connection` is a valid place for the new ref.
        let status = unsafe { DNSServiceCreateConnection(&mut connection) };
        if status != NO_ERROR {
            return Err(TransportError::Bonjour(status));
        }
        let mut pipe_fds = [0 as c_int; 2];
        // SAFETY: `pipe_fds` has room for the two descriptors `pipe` writes.
        if unsafe { libc::pipe(pipe_fds.as_mut_ptr()) } != 0 {
            let error = std::io::Error::last_os_error();
            // SAFETY: `connection` is open and nothing else uses it.
            unsafe { DNSServiceRefDeallocate(connection) };
            return Err(TransportError::StopPipe(error));
        }
        let [stop_read, stop_write] = pipe_fds;

        // From here the driver closes the connection when it drops.
        let ended = Arc::new(AtomicBool::new(false));
        let not_allowed = Arc::new(AtomicBool::new(false));
        let driver = Box::into_raw(Box::new(Driver {
            connection,
            browses: Vec::new(),
            table: BonjourTable::default(),
            senders: HashMap::new(),
            pending: Vec::new(),
            lookups: HashMap::new(),
            refused: false,
            not_allowed: not_allowed.clone(),
            ended: ended.clone(),
        }));
        let handle = DriverHandle(driver);
        let mut sources: Vec<(ServiceType, ChangeSource)> = Vec::new();
        let mut refused = None;
        for &service_type in types {
            let regtype =
                CString::new(service_type.with_dot()).expect("a service type has no NUL byte");
            let mut context = Box::new(BrowseContext { driver, service_type });
            let mut browse = connection;
            // SAFETY: with the share flag `browse` names the connection going
            // in and the new sub-ref coming out; `regtype` outlives the call; the
            // context is kept in the `Lookup`, which outlives the browse.
            let status = unsafe {
                DNSServiceBrowse(
                    &mut browse,
                    FLAGS_SHARE_CONNECTION,
                    INTERFACE_INDEX_ANY,
                    regtype.as_ptr(),
                    std::ptr::null(),
                    on_browse,
                    (&mut *context as *mut BrowseContext).cast(),
                )
            };
            if status != NO_ERROR {
                warn!("{label}: failed to browse {service_type}: error {status}");
                refused = Some(status);
                continue;
            }
            let (sender, receiver) = mpsc::channel();
            // SAFETY: no callback runs until the thread starts, so this is the
            // only use of the driver.
            let driver = unsafe { &mut *handle.0 };
            driver.senders.insert(service_type, sender);
            driver.browses.push(Lookup { sd_ref: browse, _context: context });
            sources.push((service_type, Box::new(move || receiver.recv().ok())));
        }
        if let (Some(status), true) = (refused, sources.is_empty()) {
            close_pipe(stop_read, stop_write);
            return Err(refusal(status));
        }

        // A browse thread that panics drops the driver, which ends every source.
        let spawned = diagnostics.spawn_thread_reported(
            "bonjour browse",
            move || run(handle, stop_read),
            |_| {},
        );
        match spawned {
            Ok(thread) => {
                let thread = Some(thread);
                Ok((Self { ended, not_allowed, stop_read, stop_write, thread }, sources))
            }
            Err(error) => {
                // The closure, and the driver handle in it, dropped unrun.
                close_pipe(stop_read, stop_write);
                Err(TransportError::Thread(error))
            }
        }
    }

    /// Whether the browse has ended by itself, because Bonjour failed or
    /// refused it, or its thread panicked. Its sources end once they have
    /// reported each service they found as gone.
    pub fn has_ended(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }

    /// Whether the browse ended because the person doesn't let bae use the
    /// local network.
    pub(crate) fn not_allowed(&self) -> bool {
        self.not_allowed.load(Ordering::Acquire)
    }

    /// Stop browsing. Each source ends, and reports nothing as gone.
    pub fn stop(self) {
        drop(self);
    }
}

impl Drop for BonjourBrowse {
    /// Wake the thread to stop, and wait for it. Its connection closes, and
    /// every source ends.
    fn drop(&mut self) {
        let wake = 1u8;
        loop {
            // SAFETY: `stop_write` is the open write end of the pipe, and `wake`
            // is one readable byte.
            let written = unsafe { libc::write(self.stop_write, (&wake as *const u8).cast(), 1) };
            if written == 1 {
                break;
            }
            let error = std::io::Error::last_os_error();
            // A write to our own pipe fails only if it is broken, and then
            // nothing could stop the thread: the join below would wait forever.
            assert!(
                error.kind() == std::io::ErrorKind::Interrupted,
                "failed to wake the Bonjour browse thread: {error}"
            );
        }
        if let Some(thread) = self.thread.take() {
            thread.join();
        }
        close_pipe(self.stop_read, self.stop_write);
    }
}

/// Read answers until woken to stop through `stop_read`. The driver, and with
/// it the connection, closes when the handle drops.
fn run(handle: DriverHandle, stop_read: RawFd) {
    // SAFETY: the driver is open until `handle` drops.
    let (connection, connection_fd) = unsafe {
        let connection = (*handle.0).connection;
        (connection, DNSServiceRefSockFD(connection))
    };
    loop {
        let mut fds = [
            libc::pollfd { fd: connection_fd, events: libc::POLLIN, revents: 0 },
            libc::pollfd { fd: stop_read, events: libc::POLLIN, revents: 0 },
        ];
        // SAFETY: `fds` is two valid `pollfd`s.
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), 2, -1) };
        if ready < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            warn!("bonjour browse: waiting for answers failed: {error}");
            // SAFETY: no callback is running.
            end_browse(unsafe { &mut *handle.0 });
            break;
        }
        if fds[1].revents != 0 {
            break;
        }
        if fds[0].revents != 0 {
            // SAFETY: the connection is open; its callbacks reach the driver,
            // which only this thread uses, and no reference to it is live here.
            let status = unsafe { DNSServiceProcessResult(connection) };
            if status != NO_ERROR {
                warn!("bonjour browse: the Bonjour connection failed: error {status}");
                // SAFETY: the callbacks have returned.
                end_browse(unsafe { &mut *handle.0 });
                break;
            }
            // SAFETY: as above, and the callbacks have returned.
            let driver = unsafe { &mut *handle.0 };
            if driver.refused {
                end_browse(driver);
                break;
            }
            carry_out_pending(driver);
        }
    }
}

/// The browse ends because Bonjour failed, with nothing left to confirm the
/// services it reported, so each is told to go away.
fn end_browse(driver: &mut Driver) {
    for (service_type, change) in driver.table.remove_all() {
        driver.send(service_type, Some(change));
    }
}

/// Start and stop the lookups the last callbacks asked for.
fn carry_out_pending(driver: &mut Driver) {
    let driver_ptr: *mut Driver = driver;
    for work in std::mem::take(&mut driver.pending) {
        match work {
            Work::Resolve { key, interface } => {
                let lookup = start_resolve(driver.connection, driver_ptr, &key, interface);
                if let Some(lookup) = lookup {
                    driver.lookups.entry(key).or_default().resolve = Some(lookup);
                }
            }
            Work::LookUpHost { key, interface, host } => {
                let Some(lookups) = driver.lookups.get_mut(&key) else {
                    // The service went away, or its resolve never started, so
                    // there is no host to look up.
                    debug!("bonjour browse: no lookups of {} to look up a host for", key.name);
                    continue;
                };
                // The old host's lookup stops before the new one starts.
                lookups.host = None;
                lookups.host =
                    start_host_lookup(driver.connection, driver_ptr, &key, interface, &host);
            }
            Work::Stop { key } => {
                driver.lookups.remove(&key);
            }
        }
    }
}

fn start_resolve(
    connection: DnsServiceRef,
    driver: *mut Driver,
    key: &ServiceKey,
    interface: u32,
) -> Option<Lookup> {
    // The name and domain came from C strings, so they hold no NUL byte.
    let name = CString::new(key.name.as_str()).expect("a name read from a C string");
    let regtype =
        CString::new(key.service_type.with_dot()).expect("a service type has no NUL byte");
    let domain = CString::new(key.domain.as_str()).expect("a domain read from a C string");
    let mut context = Box::new(LookupContext { driver, key: key.clone(), interface });
    let mut sd_ref = connection;
    // SAFETY: as for the browse in `start`.
    let status = unsafe {
        DNSServiceResolve(
            &mut sd_ref,
            FLAGS_SHARE_CONNECTION,
            interface,
            name.as_ptr(),
            regtype.as_ptr(),
            domain.as_ptr(),
            on_resolve,
            (&mut *context as *mut LookupContext).cast(),
        )
    };
    if status != NO_ERROR {
        warn!("bonjour browse: failed to resolve {}: error {status}", key.name);
        return None;
    }
    Some(Lookup { sd_ref, _context: context })
}

fn start_host_lookup(
    connection: DnsServiceRef,
    driver: *mut Driver,
    key: &ServiceKey,
    interface: u32,
    host: &str,
) -> Option<Lookup> {
    // The host came from a C string, so it holds no NUL byte.
    let host = CString::new(host).expect("a host read from a C string");
    let mut context = Box::new(LookupContext { driver, key: key.clone(), interface });
    let mut sd_ref = connection;
    // SAFETY: as for the browse in `start`.
    let status = unsafe {
        DNSServiceGetAddrInfo(
            &mut sd_ref,
            FLAGS_SHARE_CONNECTION,
            interface,
            PROTOCOL_IPV4 | PROTOCOL_IPV6,
            host.as_ptr(),
            on_address,
            (&mut *context as *mut LookupContext).cast(),
        )
    };
    if status != NO_ERROR {
        warn!("bonjour browse: failed to look up the host of {}: error {status}", key.name);
        return None;
    }
    Some(Lookup { sd_ref, _context: context })
}

/// The text of a C string a callback was given, or `None` for a null pointer.
///
/// # Safety
/// `text` is null or a NUL-terminated string valid for the call.
unsafe fn text_of(text: *const c_char) -> Option<String> {
    if text.is_null() {
        return None;
    }
    Some(CStr::from_ptr(text).to_string_lossy().into_owned())
}

extern "C" fn on_browse(
    _sd_ref: DnsServiceRef,
    flags: DnsServiceFlags,
    interface: u32,
    error: DnsServiceErrorType,
    name: *const c_char,
    _regtype: *const c_char,
    domain: *const c_char,
    context: *mut c_void,
) {
    // SAFETY: `context` is the `BrowseContext` this browse was started with,
    // which lives as long as the browse; its driver is only used on this thread.
    let (context, driver) = unsafe {
        let context = &*context.cast::<BrowseContext>();
        (context, &mut *context.driver)
    };
    if error != NO_ERROR {
        warn!("bonjour browse: browsing {} failed: error {error}", context.service_type);
        if error == POLICY_DENIED {
            driver.not_allowed.store(true, Ordering::Release);
        }
        driver.refused = true;
        return;
    }
    // SAFETY: Bonjour gives NUL-terminated strings valid for the callback.
    let (Some(name), Some(domain)) = (unsafe { text_of(name) }, unsafe { text_of(domain) }) else {
        warn!(
            "bonjour browse: ignoring an answer for {} with no name or domain",
            context.service_type
        );
        return;
    };
    let key = ServiceKey { service_type: context.service_type, name, domain };
    if flags & FLAGS_ADD != 0 {
        if driver.table.found(&key, interface) == Sighting::New {
            driver.pending.push(Work::Resolve { key, interface });
        }
    } else {
        let Lost { gone, change } = driver.table.lost(&key, interface);
        if gone {
            driver.pending.push(Work::Stop { key });
        }
        driver.send(context.service_type, change);
    }
}

extern "C" fn on_resolve(
    _sd_ref: DnsServiceRef,
    _flags: DnsServiceFlags,
    _interface: u32,
    error: DnsServiceErrorType,
    _fullname: *const c_char,
    host: *const c_char,
    port: u16,
    txt_len: u16,
    txt: *const u8,
    context: *mut c_void,
) {
    // SAFETY: as in `on_browse`, for a `LookupContext`.
    let (context, driver) = unsafe {
        let context = &*context.cast::<LookupContext>();
        (context, &mut *context.driver)
    };
    if error != NO_ERROR {
        warn!("bonjour browse: resolving {} failed: error {error}", context.key.name);
        return;
    }
    // SAFETY: Bonjour gives a NUL-terminated host and `txt_len` bytes of
    // record, valid for the callback.
    let (Some(host), txt) = (unsafe { text_of(host) }, unsafe {
        if txt.is_null() {
            &[][..]
        } else {
            std::slice::from_raw_parts(txt, usize::from(txt_len))
        }
    }) else {
        warn!("bonjour browse: ignoring the resolve of {} with no host", context.key.name);
        return;
    };
    // The port arrives in network byte order.
    let Resolved { look_up_host, change } =
        driver.table.resolved(&context.key, &host, u16::from_be(port), parse_txt(txt));
    driver.send(context.key.service_type, change);
    if look_up_host {
        driver.pending.push(Work::LookUpHost {
            key: context.key.clone(),
            interface: context.interface,
            host,
        });
    }
}

extern "C" fn on_address(
    _sd_ref: DnsServiceRef,
    flags: DnsServiceFlags,
    _interface: u32,
    error: DnsServiceErrorType,
    _host: *const c_char,
    address: *const libc::sockaddr,
    _ttl: u32,
    context: *mut c_void,
) {
    // SAFETY: as in `on_browse`, for a `LookupContext`.
    let (context, driver) = unsafe {
        let context = &*context.cast::<LookupContext>();
        (context, &mut *context.driver)
    };
    if error != NO_ERROR {
        warn!("bonjour browse: looking up the host of {} failed: error {error}", context.key.name);
        return;
    }
    // SAFETY: Bonjour gives a socket address valid for the callback.
    let Some(address) = (unsafe { ip_of(address) }) else {
        debug!(
            "bonjour browse: skipping an address of {} that is link-local or of an unknown family",
            context.key.name
        );
        return;
    };
    let change = driver.table.address(&context.key, address, flags & FLAGS_ADD != 0);
    driver.send(context.key.service_type, change);
}

/// The address a socket address names. A link-local IPv6 address is left out,
/// since the service is reachable on it only with the interface it was found
/// on, which `IpAddr` does not carry.
///
/// # Safety
/// `address` is null or a valid `sockaddr_in` or `sockaddr_in6`, as its family
/// says.
unsafe fn ip_of(address: *const libc::sockaddr) -> Option<IpAddr> {
    if address.is_null() {
        return None;
    }
    match c_int::from((*address).sa_family) {
        libc::AF_INET => {
            let address = &*address.cast::<libc::sockaddr_in>();
            Some(IpAddr::V4(Ipv4Addr::from(u32::from_be(address.sin_addr.s_addr))))
        }
        libc::AF_INET6 => {
            let address = &*address.cast::<libc::sockaddr_in6>();
            let ip = Ipv6Addr::from(address.sin6_addr.s6_addr);
            (ip.segments()[0] & 0xffc0 != 0xfe80).then_some(IpAddr::V6(ip))
        }
        _ => None,
    }
}
