//! What the controller decided the Subsonic server should be doing, and the
//! view of it that Settings shows (`bae_util::subsonic_status`).

use std::net::Ipv4Addr;

use bae_util::server::{ServerError, ServerStatus, ServerWatch};
use bae_util::subsonic_status::{
    NetworkChoice, NotRunning, ServedAddress, SubsonicStatus, SubsonicView,
};
use tokio::sync::watch;

use crate::network::NetworkAddress;

/// What the controller decided the server should be doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) stage: Stage,
    pub(crate) networks: Vec<NetworkChoice>,
    pub(crate) password_saved: bool,
}

impl Plan {
    /// Before any settings have been applied: the server is off.
    pub(crate) fn off() -> Self {
        Self { stage: Stage::Off, networks: Vec::new(), password_saved: false }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Stage {
    Off,
    /// Switched on, and something stands in the way before the server is
    /// tried.
    Blocked(Vec<NotRunning>),
    /// Switched on with nothing in the way: the server is started on this.
    Serving(Serving),
}

/// What a server being started is to serve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Serving {
    pub(crate) port: u16,
    pub(crate) reach: Reach,
}

/// Which addresses reach the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Reach {
    /// This machine only.
    ThisMachine,
    /// One network, at the address it has.
    Network(NetworkAddress),
    /// Every network the machine is on, at each of their addresses.
    Every(Vec<NetworkAddress>),
}

impl Serving {
    /// The address the server binds.
    pub(crate) fn bind_address(&self) -> Ipv4Addr {
        match &self.reach {
            Reach::ThisMachine => Ipv4Addr::LOCALHOST,
            Reach::Network(network) => network.address,
            Reach::Every(_) => Ipv4Addr::UNSPECIFIED,
        }
    }

    /// What the server reports as its URL once it runs.
    pub(crate) fn server_url(&self) -> String {
        format!("http://{}:{}/rest", self.bind_address(), self.port)
    }

    fn addresses(&self) -> Vec<ServedAddress> {
        let url = |host: &dyn std::fmt::Display| format!("http://{host}:{}", self.port);
        let this_machine = || ServedAddress { url: url(&"localhost"), interface: None };
        let on = |network: &NetworkAddress| ServedAddress {
            url: url(&network.address),
            interface: Some(network.interface.clone()),
        };
        match &self.reach {
            Reach::ThisMachine => vec![this_machine()],
            Reach::Network(network) => vec![on(network)],
            // A machine on no network is still reached at itself.
            Reach::Every(networks) if networks.is_empty() => vec![this_machine()],
            Reach::Every(networks) => networks.iter().map(on).collect(),
        }
    }
}

/// The view the plan and the server's own state make together, or none while
/// the server is between two states of a restart the plan has not caught up
/// with.
fn view(plan: &Plan, server: &ServerStatus) -> Option<SubsonicView> {
    let status = match &plan.stage {
        Stage::Off => SubsonicStatus::Off,
        Stage::Blocked(causes) => SubsonicStatus::not_running(causes.clone()),
        Stage::Serving(serving) => match server {
            ServerStatus::Running { url } if *url == serving.server_url() => {
                SubsonicStatus::Running { addresses: serving.addresses() }
            }
            ServerStatus::Running { .. } | ServerStatus::Disabled => return None,
            ServerStatus::Error { error } => SubsonicStatus::not_running(vec![cause(error)]),
        },
    };
    Some(SubsonicView {
        status,
        networks: plan.networks.clone(),
        password_saved: plan.password_saved,
    })
}

fn cause(error: &ServerError) -> NotRunning {
    match error {
        ServerError::PortInUse { .. } => NotRunning::PortTaken,
        ServerError::InvalidConfig { detail }
        | ServerError::CredentialUnavailable { detail }
        | ServerError::BindFailed { detail }
        | ServerError::ServerFailed { detail } => NotRunning::Failed { detail: detail.clone() },
    }
}

/// The Subsonic view now, then each time it changes: a setting the server
/// follows, a network that comes or goes, and the server stopping on its own.
pub struct SubsonicWatch {
    plan: watch::Receiver<Plan>,
    server: ServerWatch,
    told: Option<SubsonicView>,
}

impl SubsonicWatch {
    pub(crate) fn new(plan: watch::Receiver<Plan>, server: ServerWatch) -> Self {
        Self { plan, server, told: None }
    }

    /// The next view, or none once the controller is gone.
    pub async fn next(&mut self) -> Option<SubsonicView> {
        loop {
            let plan = self.plan.borrow_and_update().clone();
            let server = self.server.current();
            if let Some(view) = view(&plan, &server) {
                if self.told.as_ref() != Some(&view) {
                    self.told = Some(view.clone());
                    return Some(view);
                }
            }
            tokio::select! {
                changed = self.plan.changed() => changed.ok()?,
                changed = self.server.changed() => changed.ok()?,
            }
        }
    }
}

impl bae_store::live_query::LiveSource<SubsonicView> for SubsonicWatch {
    fn next(&mut self) -> bae_store::live_query::NextValue<'_, SubsonicView> {
        Box::pin(async move { SubsonicWatch::next(self).await.map(Ok) })
    }
}

impl bae_store::live_query::IntoLiveSource<SubsonicView> for SubsonicWatch {
    fn into_live_source(
        self,
        _bugs: bae_store::live_query::BugSinkRef,
        _unreturned: bae_store::live_query::UnreturnedResults,
    ) -> Box<dyn bae_store::live_query::LiveSource<SubsonicView>> {
        Box::new(self)
    }
}
