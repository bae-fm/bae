//! Windows Firewall, read through the system's COM interfaces. Reading needs no
//! administrator's rights.

use std::collections::BTreeMap;

use tracing::debug;
use windows::core::{Error, Interface, BSTR, GUID, HSTRING};
use windows::Win32::Foundation::E_UNEXPECTED;
use windows::Win32::NetworkManagement::IpHelper::{
    GetIfEntry2, IF_TYPE_ETHERNET_CSMACD, IF_TYPE_IEEE80211, IF_TYPE_PPP, MIB_IF_ROW2,
};
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2, INetFwRule, INetFwRule3, NetFwPolicy2, NET_FW_ACTION, NET_FW_ACTION_ALLOW,
    NET_FW_IP_PROTOCOL_ANY, NET_FW_IP_PROTOCOL_TCP, NET_FW_PROFILE2_DOMAIN,
    NET_FW_PROFILE2_PRIVATE, NET_FW_PROFILE2_PUBLIC, NET_FW_PROFILE_TYPE2, NET_FW_RULE_DIR_IN,
};
use windows::Win32::Networking::NetworkListManager::{
    INetworkConnection, INetworkListManager, NetworkListManager,
    NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED, NLM_NETWORK_CATEGORY_PRIVATE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::System::Ole::{
    IEnumVARIANT, SafeArrayGetElement, SafeArrayGetLBound, SafeArrayGetUBound,
};
use windows::Win32::System::Variant::{VARIANT, VT_ARRAY, VT_DISPATCH, VT_VARIANT};

use super::{
    Firewall, FirewallError, FirewallProfile, IncomingRule, InterfaceKind, LocalAddresses,
    LocalPorts, ProfilePolicy, RuleAction,
};

const PROFILES: [(FirewallProfile, NET_FW_PROFILE_TYPE2); 3] = [
    (FirewallProfile::Domain, NET_FW_PROFILE2_DOMAIN),
    (FirewallProfile::Private, NET_FW_PROFILE2_PRIVATE),
    (FirewallProfile::Public, NET_FW_PROFILE2_PUBLIC),
];

/// The firewall now. Blocks while the system answers.
pub(super) fn read() -> Result<Firewall, FirewallError> {
    let program =
        std::env::current_exe().map_err(|error| FirewallError(error.into()))?.display().to_string();
    let interfaces = if_addrs::get_if_addrs().map_err(|error| FirewallError(error.into()))?;
    let kinds = interfaces
        .iter()
        .filter_map(|interface| Some((interface.name.clone(), kind(interface.index?)?)))
        .collect();
    let adapters = interfaces
        .into_iter()
        .map(|interface| (adapter(&interface.adapter_name), interface.name))
        .collect();
    read_system(program, &adapters, kinds).map_err(|error| FirewallError(error.into()))
}

/// The kind of the interface numbered `index`, when it is one that a rule can
/// name.
fn kind(index: u32) -> Option<InterfaceKind> {
    let mut row = MIB_IF_ROW2 { InterfaceIndex: index, ..Default::default() };
    // SAFETY: the system fills in the row, which outlives the call.
    let read = unsafe { GetIfEntry2(&mut row) };
    if let Err(error) = read.ok() {
        // An interface that went since the addresses were read.
        debug!("the kind of the network interface {index} is unknown: {error}");
        return None;
    }
    match row.Type {
        IF_TYPE_ETHERNET_CSMACD => Some(InterfaceKind::Lan),
        IF_TYPE_IEEE80211 => Some(InterfaceKind::Wireless),
        IF_TYPE_PPP => Some(InterfaceKind::RemoteAccess),
        _ => None,
    }
}

/// An adapter's id as both the address list and the network list have it: the
/// one writes it in braces.
fn adapter(id: &str) -> String {
    id.trim_matches(['{', '}']).to_uppercase()
}

fn read_system(
    program: String,
    adapters: &BTreeMap<String, String>,
    kinds: BTreeMap<String, InterfaceKind>,
) -> windows::core::Result<Firewall> {
    let _com = Com::enter()?;
    // SAFETY: COM is initialized on this thread until `_com` drops, after each
    // interface here.
    unsafe {
        let firewall: INetFwPolicy2 = CoCreateInstance(&NetFwPolicy2, None, CLSCTX_ALL)?;
        Ok(Firewall {
            program,
            domain: policy(&firewall, NET_FW_PROFILE2_DOMAIN)?,
            private: policy(&firewall, NET_FW_PROFILE2_PRIVATE)?,
            public: policy(&firewall, NET_FW_PROFILE2_PUBLIC)?,
            networks: networks(adapters)?,
            kinds,
            rules: rules(&firewall)?,
        })
    }
}

unsafe fn policy(
    firewall: &INetFwPolicy2,
    profile: NET_FW_PROFILE_TYPE2,
) -> windows::core::Result<ProfilePolicy> {
    if !firewall.get_FirewallEnabled(profile)?.as_bool() {
        return Ok(ProfilePolicy::Off);
    }
    if firewall.get_BlockAllInboundTraffic(profile)?.as_bool() {
        return Ok(ProfilePolicy::BlocksAll);
    }
    Ok(ProfilePolicy::Rules { default: action(firewall.get_DefaultInboundAction(profile)?) })
}

fn action(action: NET_FW_ACTION) -> RuleAction {
    if action == NET_FW_ACTION_ALLOW {
        RuleAction::Allow
    } else {
        RuleAction::Block
    }
}

/// The profile of each connected network, by the name of its interface in
/// `adapters`.
unsafe fn networks(
    adapters: &BTreeMap<String, String>,
) -> windows::core::Result<BTreeMap<String, FirewallProfile>> {
    let list: INetworkListManager = CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL)?;
    let connections = list.GetNetworkConnections()?;
    let mut networks = BTreeMap::new();
    loop {
        let mut next: [Option<INetworkConnection>; 1] = [None];
        let mut fetched = 0;
        connections.Next(&mut next, Some(&mut fetched))?;
        let [Some(connection)] = next else { return Ok(networks) };
        let id: GUID = connection.GetAdapterId()?;
        let Some(interface) = adapters.get(&adapter(&format!("{id:?}"))) else {
            debug!("a connected network's adapter has no address: {id:?}");
            continue;
        };
        let profile = match connection.GetNetwork()?.GetCategory()? {
            NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED => FirewallProfile::Domain,
            NLM_NETWORK_CATEGORY_PRIVATE => FirewallProfile::Private,
            _ => FirewallProfile::Public,
        };
        networks.insert(interface.clone(), profile);
    }
}

unsafe fn rules(firewall: &INetFwPolicy2) -> windows::core::Result<Vec<IncomingRule>> {
    let listed: IEnumVARIANT = firewall.Rules()?._NewEnum()?.cast()?;
    let mut rules = Vec::new();
    loop {
        let mut next = [VARIANT::default()];
        let mut fetched = 0;
        listed.Next(&mut next, &mut fetched).ok()?;
        if fetched == 0 {
            return Ok(rules);
        }
        let [next] = next;
        let value = &next.Anonymous.Anonymous;
        // The decision needs each rule, so one that bae can't read fails the
        // read.
        if value.vt != VT_DISPATCH {
            let what = format!("the firewall listed a rule of the type {}", value.vt.0);
            return Err(Error::new(E_UNEXPECTED, what));
        }
        let Some(listed) = &*value.Anonymous.pdispVal else {
            return Err(Error::new(E_UNEXPECTED, "the firewall listed a rule with no object"));
        };
        rules.extend(incoming(&listed.cast()?)?);
    }
}

/// `rule` when it can decide about a TCP connection that comes in to a program
/// such as bae.
unsafe fn incoming(rule: &INetFwRule) -> windows::core::Result<Option<IncomingRule>> {
    if !rule.Enabled()?.as_bool() || rule.Direction()? != NET_FW_RULE_DIR_IN {
        return Ok(None);
    }
    let protocol = rule.Protocol()?;
    if protocol != NET_FW_IP_PROTOCOL_TCP.0 && protocol != NET_FW_IP_PROTOCOL_ANY.0 {
        return Ok(None);
    }
    // A rule for a service, or for an app from the Microsoft Store, is for
    // neither bae nor each program, and many of these name no program.
    let more: INetFwRule3 = rule.cast()?;
    if !rule.ServiceName()?.is_empty() || !more.LocalAppPackageId()?.is_empty() {
        return Ok(None);
    }
    let action = action(rule.Action()?);
    // It lets in the computers alone that prove themselves with IPsec, which
    // bae's devices don't.
    if action == RuleAction::Allow && more.SecureFlags()? != 0 {
        return Ok(None);
    }
    let program = rule.ApplicationName()?;
    let profiles = rule.Profiles()?;
    let remote = rule.RemoteAddresses()?;
    Ok(Some(IncomingRule {
        action,
        profiles: PROFILES
            .into_iter()
            .filter(|(_, mask)| profiles & mask.0 != 0)
            .map(|(profile, _)| profile)
            .collect(),
        program: match program.is_empty() {
            true => None,
            false => Some(expanded(&program.to_string())?),
        },
        // A rule for each protocol has no ports.
        ports: if protocol == NET_FW_IP_PROTOCOL_TCP.0 {
            LocalPorts::parse(&rule.LocalPorts()?.to_string())
        } else {
            LocalPorts::Every
        },
        addresses: LocalAddresses::parse(&rule.LocalAddresses()?.to_string()),
        interfaces: names(&rule.Interfaces()?)?,
        kinds: kinds(&rule.InterfaceTypes()?.to_string()),
        narrowed: !(remote.is_empty() || remote.to_string() == "*"),
    }))
}

/// The kinds of interface in a rule's text, such as `Lan,Wireless`; none for
/// each kind.
fn kinds(text: &str) -> Option<Vec<InterfaceKind>> {
    if text.is_empty() || text.eq_ignore_ascii_case("All") {
        return None;
    }
    let kind = |name: &str| match name.trim() {
        name if name.eq_ignore_ascii_case("Lan") => Some(InterfaceKind::Lan),
        name if name.eq_ignore_ascii_case("Wireless") => Some(InterfaceKind::Wireless),
        name if name.eq_ignore_ascii_case("RemoteAccess") => Some(InterfaceKind::RemoteAccess),
        _ => None,
    };
    Some(text.split(',').filter_map(kind).collect())
}

/// The names in `listed`, a rule's array of interfaces; none for each
/// interface, where the rule has no array.
unsafe fn names(listed: &VARIANT) -> windows::core::Result<Option<Vec<String>>> {
    if listed.is_empty() {
        return Ok(None);
    }
    let value = &listed.Anonymous.Anonymous;
    if value.vt.0 != VT_ARRAY.0 | VT_VARIANT.0 {
        let what = format!("a rule's interfaces are of the type {}", value.vt.0);
        return Err(Error::new(E_UNEXPECTED, what));
    }
    let array = value.Anonymous.parray;
    let mut names = Vec::new();
    for index in SafeArrayGetLBound(array, 1)?..=SafeArrayGetUBound(array, 1)? {
        let mut name = VARIANT::default();
        SafeArrayGetElement(array, &index, (&raw mut name).cast())?;
        names.push(BSTR::try_from(&name)?.to_string());
    }
    Ok(Some(names))
}

/// `path` with the variables in it, such as `%ProgramFiles%`, replaced.
fn expanded(path: &str) -> windows::core::Result<String> {
    let path_text = HSTRING::from(path);
    // SAFETY: the text outlives both calls, and the buffer's length goes with it.
    unsafe {
        let needed = ExpandEnvironmentStringsW(&path_text, None) as usize;
        if needed == 0 {
            return Err(Error::from_thread());
        }
        let mut buffer = vec![0; needed];
        let written = ExpandEnvironmentStringsW(&path_text, Some(&mut buffer)) as usize;
        // The count includes the zero at the end, and is 0 after a failure.
        let Some(length) = written.checked_sub(1) else { return Err(Error::from_thread()) };
        // A variable that grew between the calls needs more than the buffer has.
        let expanded = buffer
            .get(..length)
            .ok_or_else(|| Error::new(E_UNEXPECTED, "a rule's path changed while bae read it"))?;
        Ok(String::from_utf16_lossy(expanded))
    }
}

/// COM on this thread, until dropped.
struct Com;

impl Com {
    fn enter() -> windows::core::Result<Self> {
        // SAFETY: Drop balances each initialization that succeeded.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: this value never leaves the thread that initialized COM.
        unsafe { CoUninitialize() };
    }
}
