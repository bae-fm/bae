//! What the view that shows a pressing table does for its rows.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, BridgePressingLink};
use bae_gpui_bae_kit_views::{Presentations, WindowAction};
use gpui::{App, Entity, Window};
use url::Url;

pub(crate) type Pick = Rc<dyn Fn(BridgePressingLink, &mut Window, &mut App)>;
/// Opens a web page from a window.
pub type OpenLink = Rc<dyn Fn(Url, &mut Window, &mut App)>;

/// The handlers of the folder whose pressings the table lists.
#[derive(Clone)]
pub struct PressingActions {
    /// Pick the pressing the link names for the folder.
    pub pick: Pick,
    /// Identify the folder again, reading once more the documents a run could not; `None`
    /// where no run read any, as for a typed search.
    pub retry_unread: Option<WindowAction>,
    /// Open an album's page on its catalog.
    pub open_link: OpenLink,
    /// Where a failure's Details open.
    pub stack: Entity<Presentations>,
    /// The words of those Details.
    pub strings: Entity<Strings>,
}
