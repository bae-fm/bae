use mdns_sd::{ServiceEvent, ServiceInfo};

use super::*;

const TYPE: &str = "_http._tcp.local.";
const FULLNAME: &str = r"Den 2.0 \ West._http._tcp.local.";

/// A service whose name has a dot and a backslash, which mdns-sd escapes in its
/// full name.
fn service() -> ServiceInfo {
    ServiceInfo::new(TYPE, r"Den 2.0 \ West", "den.local.", "192.0.2.1", 80, None).unwrap()
}

#[test]
fn a_resolved_service_has_the_name_its_person_gave_it() {
    let resolved = ServiceEvent::ServiceResolved(Box::new(service().as_resolved_service()));

    let Some(ServiceChange::Resolved(advert)) = ServiceChange::from_mdns(resolved) else {
        panic!("a resolved service is a change");
    };
    assert_eq!(advert.fullname, FULLNAME);
}

#[test]
fn a_removed_service_has_the_name_it_resolved_with() {
    let removed =
        ServiceEvent::ServiceRemoved(TYPE.to_string(), service().get_fullname().to_string());

    let removed = ServiceChange::from_mdns(removed);
    assert_eq!(removed, Some(ServiceChange::Removed { fullname: FULLNAME.to_string() }));
}
