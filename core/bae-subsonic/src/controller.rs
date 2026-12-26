//! Wires the Subsonic server onto [`bae_util::server::ServerController`], which
//! runs the shared lifecycle: start, stop, restart as the configuration
//! changes, and try a taken port again. What is Subsonic's own is here:
//! working out from what the person set, the saved password and the networks
//! the machine is on whether the server can run, where it listens, and why not
//! when it can't.
//!
//! The person's settings are kept whatever the server can do with them. This
//! controller follows them: it starts the server as soon as nothing stands in
//! its way, moves it when its network's address changes, and stops it when
//! the network is gone. The username and the keyring password are the
//! credential the running server checks each sign-in against, so changing
//! either needs no restart.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use bae_diagnostics::Diagnostics;
use bae_preferences::{SubsonicConfig, SubsonicCredential, SubsonicNetwork};
use bae_util::server::{Listening, ServerController, ServerError, Wanted};
use tokio::sync::{watch, Mutex};
use tokio_util::sync::CancellationToken;

use crate::network::{NetworkAddress, NetworkLister};
#[cfg(test)]
use crate::status::SubsonicView;
use crate::status::{NetworkChoice, NotRunning, Plan, Reach, Serving, Stage, SubsonicWatch};
use crate::SubsonicLibrary;

/// Reads the Subsonic password from the keyring. `Ok(None)` means no password is
/// stored (an unconfigured server); `Err` is a real keyring failure.
/// Async, because a keychain read can wait on the system.
type SubsonicPasswordProvider = dyn Fn() -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<Option<String>, String>> + Send>,
    > + Send
    + Sync;

/// The address and port a running server is bound to. A different one must
/// restart the server.
#[derive(Clone, PartialEq)]
struct Binding {
    address: Ipv4Addr,
    port: u16,
}

/// What the controller follows: the settings last applied, and the password
/// as last read.
struct Inputs {
    config: SubsonicConfig,
    password: Result<Option<String>, String>,
}

#[derive(Clone)]
pub struct SubsonicServerController {
    password_provider: Arc<SubsonicPasswordProvider>,
    networks: Arc<NetworkLister>,
    server: ServerController<Binding>,
    /// The settings and password the server follows now.
    inputs: Arc<Mutex<Inputs>>,
    plan: Arc<watch::Sender<Plan>>,
    /// The credential the running server checks each sign-in against.
    credential: Arc<watch::Sender<SubsonicCredential>>,
}

impl SubsonicServerController {
    /// A controller with the server off, until [`Self::apply_config`] gives it
    /// the person's settings.
    pub fn new(
        library: SubsonicLibrary,
        password_provider: Arc<SubsonicPasswordProvider>,
        networks: Arc<NetworkLister>,
        diagnostics: Diagnostics,
    ) -> Self {
        let credential = Arc::new(watch::Sender::new(SubsonicCredential::empty()));
        let checked = credential.clone();
        let bugs = diagnostics.bug_sink();
        let server = ServerController::new("Subsonic", bugs, move |binding, cancellation| {
            listen(library.clone(), checked.subscribe(), diagnostics.clone(), binding, cancellation)
        });
        Self {
            password_provider,
            networks,
            server,
            inputs: Arc::new(Mutex::new(Inputs {
                config: SubsonicConfig::disabled_default(),
                password: Ok(None),
            })),
            plan: Arc::new(watch::Sender::new(Plan::off())),
            credential,
        }
    }

    /// Follow `config`, the settings as the person set them now: the server
    /// starts, moves or stops to match, and the password is read again.
    pub async fn apply_config(&self, config: SubsonicConfig) {
        {
            let mut inputs = self.inputs.lock().await;
            inputs.config = config;
            inputs.password = (self.password_provider)().await;
        }
        self.follow().await;
    }

    /// The person's settings couldn't be read, so what to serve is unknown:
    /// the server stops, and Settings says why instead of showing it off.
    pub async fn settings_unreadable(&self, detail: String) {
        let plan = self.plan.clone();
        self.server
            .bring_in_line(move || {
                let detail = detail.clone();
                plan.send_modify(|plan| {
                    plan.stage = Stage::Blocked(vec![NotRunning::Failed { detail }]);
                });
                std::future::ready(Wanted::Off)
            })
            .await;
    }

    /// Read the password in the keyring again, and try a server that isn't
    /// running: after the password changed, and when the person asks for
    /// another try. A running server checks the next sign-in against it.
    pub async fn read_password_again(&self) {
        {
            let mut inputs = self.inputs.lock().await;
            inputs.password = (self.password_provider)().await;
        }
        self.follow().await;
    }

    /// An address on this machine came, changed or went: read the networks
    /// again and move, stop or start the server as its network requires.
    pub async fn networks_changed(&self) {
        self.follow().await;
    }

    /// The server as Settings shows it, now and as it changes.
    pub fn watch(&self) -> SubsonicWatch {
        SubsonicWatch::new(self.plan.subscribe(), self.server.follow())
    }

    /// The server as Settings shows it, once it has settled.
    #[cfg(test)]
    pub async fn view(&self) -> SubsonicView {
        self.watch().next().await.expect("the controller outlives its own view")
    }

    /// Stop the server for good: the app is closing.
    pub async fn shutdown(&self) {
        self.inputs.lock().await.config = SubsonicConfig::disabled_default();
        let plan = self.plan.clone();
        self.server
            .bring_in_line(move || {
                plan.send_replace(Plan::off());
                std::future::ready(Wanted::Off)
            })
            .await;
    }

    /// Bring the server and what is told of it in line with the settings,
    /// password and networks as they are now, and keep trying the port again
    /// while another program holds it.
    async fn follow(&self) {
        let controller = self.clone();
        self.server
            .bring_in_line(move || {
                let controller = controller.clone();
                async move { controller.wanted(&*controller.inputs.lock().await) }
            })
            .await;
    }

    /// What `inputs` and the networks as they are now ask of the server, which
    /// the plan tells of.
    fn wanted(&self, inputs: &Inputs) -> Wanted<Binding> {
        let config = &inputs.config;
        let (listed, listing_failure) = match (self.networks)() {
            Ok(listed) => (listed, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        };
        let password = inputs.password.as_ref().ok().and_then(|p| p.as_deref()).unwrap_or("");
        self.credential.send_if_modified(|current| {
            let credential = SubsonicCredential {
                username: config.username.clone(),
                password: password.to_string(),
            };
            let changed = *current != credential;
            if changed {
                *current = credential;
            }
            changed
        });

        let (stage, wanted) = if !config.enabled {
            (Stage::Off, Wanted::Off)
        } else {
            match self.serving(inputs, &listed, listing_failure) {
                Ok(serving) => {
                    let binding = Binding { address: serving.bind_address(), port: serving.port };
                    (Stage::Serving(serving), Wanted::Serving(binding))
                }
                Err(causes) => (Stage::Blocked(causes), Wanted::Off),
            }
        };
        self.plan.send_replace(Plan {
            stage,
            networks: networks_to_choose(&config.network, &listed),
            password_saved: !password.is_empty(),
        });
        wanted
    }

    /// What to serve, or everything that stands in the way of serving.
    fn serving(
        &self,
        inputs: &Inputs,
        listed: &[NetworkAddress],
        listing_failure: Option<String>,
    ) -> Result<Serving, Vec<NotRunning>> {
        let config = &inputs.config;
        let mut causes = Vec::new();
        if config.username.is_empty() {
            causes.push(NotRunning::MissingUsername);
        }
        match &inputs.password {
            Ok(Some(password)) if !password.is_empty() => {}
            Ok(_) => causes.push(NotRunning::MissingPassword),
            Err(detail) => causes.push(NotRunning::Failed { detail: detail.clone() }),
        }
        let port = u16::try_from(config.port).ok().filter(|port| *port != 0);
        if port.is_none() {
            causes.push(NotRunning::PortOutOfRange);
        }
        let reach = match (&config.network, listing_failure) {
            (SubsonicNetwork::ThisMachine, _) => Some(Reach::ThisMachine),
            (SubsonicNetwork::Every | SubsonicNetwork::Interface(_), Some(detail)) => {
                causes.push(NotRunning::Failed { detail });
                None
            }
            (SubsonicNetwork::Every, None) => Some(Reach::Every(listed.to_vec())),
            (SubsonicNetwork::Interface(interface), None) => {
                let found = listed.iter().find(|network| network.interface == *interface);
                if found.is_none() {
                    causes.push(NotRunning::NetworkGone { interface: interface.clone() });
                }
                found.cloned().map(Reach::Network)
            }
        };
        match (port, reach) {
            (Some(port), Some(reach)) if causes.is_empty() => Ok(Serving { port, reach }),
            _ => Err(causes),
        }
    }
}

/// Bind the server on `binding`, to serve `library` until `cancellation` and
/// check each sign-in against `credential`.
async fn listen(
    library: SubsonicLibrary,
    credential: watch::Receiver<SubsonicCredential>,
    diagnostics: Diagnostics,
    binding: Binding,
    cancellation: CancellationToken,
) -> Result<Listening, ServerError> {
    let addr = SocketAddr::new(binding.address.into(), binding.port);
    let listener =
        tokio::net::TcpListener::bind(addr).await.map_err(|e| ServerError::from_bind(addr, &e))?;

    let url = format!("http://{}:{}/rest", binding.address, binding.port);
    let router = crate::router_following(library, credential, diagnostics);
    Ok(Listening::new(
        url,
        axum::serve(listener, router)
            .with_graceful_shutdown(async move { cancellation.cancelled_owned().await }),
    ))
}

/// The networks to choose from: one per interface that has an address, and
/// the interface chosen even when it has none.
fn networks_to_choose(chosen: &SubsonicNetwork, listed: &[NetworkAddress]) -> Vec<NetworkChoice> {
    let mut choices: Vec<NetworkChoice> = Vec::new();
    for network in listed {
        if !choices.iter().any(|choice| choice.interface == network.interface) {
            choices.push(NetworkChoice {
                interface: network.interface.clone(),
                address: Some(network.address),
            });
        }
    }
    if let SubsonicNetwork::Interface(interface) = chosen {
        if !choices.iter().any(|choice| choice.interface == *interface) {
            choices.push(NetworkChoice { interface: interface.clone(), address: None });
            choices.sort_by(|a, b| a.interface.cmp(&b.interface));
        }
    }
    choices
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
