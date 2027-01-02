use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeBootstrapResult, BridgeBootstrapState, BridgeCancellation, BridgeCodeInfo,
    BridgeCodeMetadata, BridgeError, BridgeHost, BridgeInviteInfo, BridgeJoinControl,
    BridgeLibrarySetup, BridgePreparedLibrary, BridgeS3Credentials, BridgeUnfinishedJoin,
    BridgeUnfinishedRestore, BridgeUnfinishedSetup,
};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::{LibrarySetup, LibrarySetupObject};

pub enum JoinLibrary<J> {
    Invite { code: String, name: String, device_name: String },
    Pairing { code: String, credentials: Option<BridgeS3Credentials>, device_name: String },
    Resume(J),
}

pub enum RestoreLibrary<R, O> {
    Code {
        code: String,
        credentials: Option<BridgeS3Credentials>,
        device_name: String,
    },
    Replace {
        library_id: String,
        code: String,
        credentials: Option<BridgeS3Credentials>,
        device_name: String,
        opening: Arc<O>,
    },
    Resume(R),
}

#[derive(Clone)]
pub enum ResetLibrary {
    Confirm {
        library_id: String,
        device_name: String,
    },
    /// A confirmed reset whose kept sign-in the provider refused, run after signing in again.
    ConfirmSignedIn {
        library_id: String,
        device_name: String,
    },
}

impl ResetLibrary {
    /// The library whose copy the reset makes again.
    pub fn library_id(&self) -> &str {
        match self {
            Self::Confirm { library_id, .. } | Self::ConfirmSignedIn { library_id, .. } => {
                library_id
            }
        }
    }
}

pub enum BootstrapOutcome<P, J, R> {
    Prepared {
        library: Arc<P>,
        warning: Option<BridgeError>,
    },
    Declined,
    /// The run goes on as this join or restore, which this computer has under way.
    UnderWay(UnfinishedSetup<J, R>),
    /// The answer of a restore from a saved code that is gone, which no request here makes.
    SavedCodeRemoved,
}

/// The library that a join, a restore or a reset made, ready to open, and what failed once it was
/// made.
pub struct PreparedSetup<P> {
    pub library: Arc<P>,
    pub warning: Option<BridgeError>,
}

/// The join or restore that core answers is unfinished, to go on with.
#[derive(Clone)]
pub enum UnfinishedSetup<J, R> {
    Join(J),
    Restore(R),
}

impl From<BridgeUnfinishedSetup>
    for UnfinishedSetup<Arc<BridgeUnfinishedJoin>, Arc<BridgeUnfinishedRestore>>
{
    fn from(setup: BridgeUnfinishedSetup) -> Self {
        match setup {
            BridgeUnfinishedSetup::Join { join } => Self::Join(join),
            BridgeUnfinishedSetup::Restore { restore } => Self::Restore(restore),
        }
    }
}

/// The unfinished setup of a host.
pub type HostSetup<H> =
    UnfinishedSetup<<H as LibraryBootstrapHost>::Join, <H as LibraryBootstrapHost>::Restore>;

/// What a host answers a join or a restore.
pub type SetupAnswer<H> = Result<
    BootstrapOutcome<
        <H as LibrarySetup>::Prepared,
        <H as LibraryBootstrapHost>::Join,
        <H as LibraryBootstrapHost>::Restore,
    >,
    BridgeError,
>;

/// What a host answers a reset.
pub type ResetAnswer<H> = Result<PreparedSetup<<H as LibrarySetup>::Prepared>, BridgeError>;

type Restore<H> =
    RestoreLibrary<<H as LibraryBootstrapHost>::Restore, <H as crate::LibraryHost>::Opening>;

pub trait JoinControl: Send + Sync + 'static {
    fn cancel(&self);
    fn set_screen_shown(&self, shown: bool);
}

impl JoinControl for BridgeJoinControl {
    fn cancel(&self) {
        BridgeJoinControl::cancel(self);
    }

    fn set_screen_shown(&self, shown: bool) {
        BridgeJoinControl::set_screen_shown(self, shown);
    }
}

pub trait BootstrapFollowing: LibrarySetupObject {
    fn subscribe_states(&self) -> Arc<PulledValues<BridgeBootstrapState>>;
}

impl BootstrapFollowing for BridgeLibrarySetup {
    fn subscribe_states(&self) -> Arc<PulledValues<BridgeBootstrapState>> {
        pulled!(BridgeLibrarySetup::subscribe_states(self))
    }
}

pub trait LibraryBootstrapHost: LibrarySetup<Setup: BootstrapFollowing> {
    type Join: Send + 'static;
    type Restore: Send + 'static;
    type JoinControl: JoinControl;

    fn decode(&self, code: String) -> Result<BridgeCodeInfo, BridgeError>;
    fn join_info(join: &Self::Join) -> BridgeInviteInfo;
    fn restore_info(restore: &Self::Restore) -> BridgeCodeMetadata;
    fn join_control(&self) -> Arc<Self::JoinControl>;

    /// The setup to go on with, of the library `library_id` when one is named.
    fn unfinished_setup(
        self: Arc<Self>,
        library_id: Option<String>,
    ) -> impl Future<Output = Result<Option<HostSetup<Self>>, BridgeError>> + Send;
    fn unfinished_join_for(
        self: Arc<Self>,
        library_id: String,
    ) -> impl Future<Output = Result<Option<Self::Join>, BridgeError>> + Send;
    fn discard_unfinished_installation(
        self: Arc<Self>,
        library_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn join(
        self: Arc<Self>,
        request: JoinLibrary<Self::Join>,
        setup: Arc<Self::Setup>,
        control: Arc<Self::JoinControl>,
    ) -> impl Future<Output = SetupAnswer<Self>> + Send;
    fn restore(
        self: Arc<Self>,
        request: Restore<Self>,
        setup: Arc<Self::Setup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> impl Future<Output = SetupAnswer<Self>> + Send;
    /// `cancellation` stops the sign-in of a request that signs in again: a reset under way
    /// goes on.
    fn reset(
        self: Arc<Self>,
        request: ResetLibrary,
        setup: Arc<Self::Setup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> impl Future<Output = ResetAnswer<Self>> + Send;

    /// Removes bae's state from this computer and makes one library from the profile file at
    /// `profile`, before any library opens. Answers with the new library's id.
    #[cfg(all(feature = "dev-reset", unix))]
    fn dev_reset(
        self: Arc<Self>,
        profile: String,
        device_name: String,
        setup: Arc<Self::Setup>,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send;
}

pub enum BootstrapRun<H: LibraryBootstrapHost> {
    Join(JoinLibrary<H::Join>),
    Restore(Restore<H>),
}

impl LibraryBootstrapHost for BridgeHost {
    type Join = Arc<BridgeUnfinishedJoin>;
    type Restore = Arc<BridgeUnfinishedRestore>;
    type JoinControl = BridgeJoinControl;

    fn decode(&self, code: String) -> Result<BridgeCodeInfo, BridgeError> {
        crate::decode_app_code(code)
    }

    fn join_info(join: &Self::Join) -> BridgeInviteInfo {
        join.info()
    }

    fn restore_info(restore: &Self::Restore) -> BridgeCodeMetadata {
        restore.info()
    }

    fn join_control(&self) -> Arc<Self::JoinControl> {
        BridgeJoinControl::new()
    }

    async fn unfinished_setup(
        self: Arc<Self>,
        library_id: Option<String>,
    ) -> Result<Option<HostSetup<Self>>, BridgeError> {
        Ok(BridgeHost::unfinished_setup(self, library_id).await?.map(HostSetup::<Self>::from))
    }

    async fn unfinished_join_for(
        self: Arc<Self>,
        library_id: String,
    ) -> Result<Option<Self::Join>, BridgeError> {
        BridgeHost::unfinished_join_for(self, library_id).await
    }

    async fn discard_unfinished_installation(
        self: Arc<Self>,
        library_id: String,
    ) -> Result<(), BridgeError> {
        BridgeHost::discard_unfinished_installation(self, library_id).await
    }

    async fn join(
        self: Arc<Self>,
        request: JoinLibrary<Self::Join>,
        setup: Arc<Self::Setup>,
        control: Arc<Self::JoinControl>,
    ) -> SetupAnswer<Self> {
        live_outcome(match request {
            JoinLibrary::Invite { code, name, device_name } => {
                self.join_with_invite(code, name, device_name, setup, control).await?
            }
            JoinLibrary::Pairing { code, credentials, device_name } => {
                self.join_with_pairing(code, credentials, device_name, setup, control).await?
            }
            JoinLibrary::Resume(join) => self.resume_join(join, setup, control).await?,
        })
    }

    async fn restore(
        self: Arc<Self>,
        request: Restore<Self>,
        setup: Arc<Self::Setup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> SetupAnswer<Self> {
        live_outcome(match request {
            RestoreLibrary::Code { code, credentials, device_name } => {
                self.restore_from_code(code, credentials, device_name, setup, cancellation).await?
            }
            RestoreLibrary::Replace { library_id, code, credentials, device_name, opening } => {
                self.restore_replacing_device(
                    library_id,
                    code,
                    credentials,
                    device_name,
                    setup,
                    opening,
                    cancellation,
                )
                .await?
            }
            RestoreLibrary::Resume(restore) => {
                self.resume_restore(restore, setup, cancellation).await?
            }
        })
    }

    async fn reset(
        self: Arc<Self>,
        request: ResetLibrary,
        setup: Arc<Self::Setup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> ResetAnswer<Self> {
        let BridgePreparedLibrary { library, warning } = match request {
            ResetLibrary::Confirm { library_id, device_name } => {
                self.reset_device(library_id, device_name, setup).await?
            }
            ResetLibrary::ConfirmSignedIn { library_id, device_name } => {
                self.reset_device_signed_in(library_id, device_name, setup, cancellation).await?
            }
        };
        Ok(PreparedSetup { library, warning })
    }

    #[cfg(all(feature = "dev-reset", unix))]
    async fn dev_reset(
        self: Arc<Self>,
        profile: String,
        device_name: String,
        setup: Arc<Self::Setup>,
    ) -> Result<String, BridgeError> {
        let profile = bae_bridge::read_dev_reset_profile(profile)?;
        BridgeHost::dev_reset(self, profile, device_name, setup).await
    }
}

fn live_outcome(result: BridgeBootstrapResult) -> SetupAnswer<BridgeHost> {
    Ok(match result {
        BridgeBootstrapResult::Prepared {
            prepared: BridgePreparedLibrary { library, warning },
        } => BootstrapOutcome::Prepared { library, warning },
        BridgeBootstrapResult::Declined => BootstrapOutcome::Declined,
        BridgeBootstrapResult::UnderWay { setup } => BootstrapOutcome::UnderWay(setup.into()),
        BridgeBootstrapResult::SavedCodeRemoved => BootstrapOutcome::SavedCodeRemoved,
    })
}
