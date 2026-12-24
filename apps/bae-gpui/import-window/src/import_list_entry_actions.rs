//! What the person can do from a row of the import list.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeFolderReleaseDecisionKey, BridgeImportedRelease, BridgeTriageGroup, BridgeTriageRow,
};
use bae_gpui_services::import_candidate_action_offer::ImportCandidateActionOffer;
use gpui::{App, Window};

use crate::candidate_action_menu_items::CandidateActionMenu;

/// Runs one action that a row's menu offers, for the row or the selection.
pub type PerformOffer = Rc<dyn Fn(ImportCandidateActionOffer, &mut Window, &mut App)>;

type SetGroupExpanded = Rc<dyn Fn(&BridgeTriageGroup, bool, &mut Window, &mut App)>;
type CombineFolder = Rc<dyn Fn(&BridgeFolderReleaseDecisionKey, &mut Window, &mut App)>;
/// Acts on a candidate's key or on a folder's path, both coven's bytes.
type BytesAction = Rc<dyn Fn(&[u8], &mut Window, &mut App)>;
type ShowInLibrary = Rc<dyn Fn(&BridgeImportedRelease, &mut Window, &mut App)>;
type MenuOffers = Rc<dyn Fn(&BridgeTriageRow, &mut App) -> CandidateActionMenu>;

/// The handlers the list's rows call. The window around the list gives them.
#[derive(Clone)]
pub struct ImportListEntryActions {
    /// Fold the group open (`true`) or shut.
    pub set_group_expanded: SetGroupExpanded,
    /// Read every release below the header's folder as one.
    pub combine_folder: CombineFolder,
    /// Read the release at the key as the folders it is made of.
    pub separate: BytesAction,
    /// Open the release this device imported from a Done row's files.
    pub show_in_library: ShowInLibrary,
    /// Show the folder at coven's bytes for its path in the file manager.
    pub show_folder: BytesAction,
    pub perform: PerformOffer,
    /// What a candidate row's menu offers, asked as the menu opens.
    pub menu_offers: MenuOffers,
}
