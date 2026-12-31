use bae_bridge_shared::{
    remote_records, BridgeDurationClock, BridgeFactTerm, BridgeImageRef, BridgePersonLink,
};
pub(crate) use bae_bridge_shared::{
    BridgeAlbumAppearance, BridgeListedTrack, BridgeReleaseName, BridgeTrackRow, BridgeWorkSummary,
};
use url::Url;

uniffi::use_remote_type!(bae_bridge_shared::BridgeAlbumAppearance);
uniffi::use_remote_type!(bae_bridge_shared::BridgeDurationClock);
uniffi::use_remote_type!(bae_bridge_shared::BridgeFactTerm);
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);
uniffi::use_remote_type!(bae_bridge_shared::BridgeListedTrack);
uniffi::use_remote_type!(bae_bridge_shared::BridgePersonLink);
uniffi::use_remote_type!(bae_bridge_shared::BridgeReleaseName);
uniffi::use_remote_type!(bae_bridge_shared::BridgeTrackRow);
uniffi::use_remote_type!(bae_bridge_shared::BridgeWorkSummary);
uniffi::use_remote_type!(bae_bridge_shared::Url);

bae_bridge_people_records!(remote_records);

mod composer_detail_row;
mod lacked_work;
mod person_edit;
mod person_edit_text_request;
mod person_gallery;
mod person_listing;
mod person_merge;
mod person_page;
mod person_section_kind;
mod person_sources;
mod person_texts;

pub use composer_detail_row::*;
pub use lacked_work::*;
pub use person_edit::*;
pub use person_edit_text_request::*;
pub use person_gallery::*;
pub use person_listing::*;
pub use person_merge::*;
pub use person_page::*;
pub use person_section_kind::*;
pub use person_sources::*;
pub use person_texts::*;
