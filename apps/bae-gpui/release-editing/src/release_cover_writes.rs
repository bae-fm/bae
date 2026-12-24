//! The saves of releases' covers.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use bae_gpui_bae_kit::{BridgeCoverSelection, BridgeError};
use bae_gpui_bae_kit_services::ImportAnswer;
use futures_util::{future::Shared, FutureExt};
use gpui::{App, ForegroundExecutor, Task};

type WriteCover = Rc<dyn Fn(String, BridgeCoverSelection) -> ImportAnswer<()>>;

/// The save of one picked cover, which its caller and the release's next save wait for.
type Save = Shared<Task<Result<(), BridgeError>>>;

/// Writes picked covers to their releases. A save can download the picture from its catalog
/// while another is asked for, so one release's saves reach core one at a time, in the order the
/// person made them. The app's release editors share one.
#[derive(Clone)]
pub struct ReleaseCoverWrites {
    write: WriteCover,
    executor: ForegroundExecutor,
    /// Each release's last save asked for.
    last: Rc<RefCell<HashMap<String, Save>>>,
}

impl ReleaseCoverWrites {
    /// `write` saves a cover to the release it is given.
    pub fn new(
        write: impl Fn(String, BridgeCoverSelection) -> ImportAnswer<()> + 'static,
        cx: &App,
    ) -> Self {
        Self {
            write: Rc::new(write),
            executor: cx.foreground_executor().clone(),
            last: Rc::default(),
        }
    }

    /// Save `selection` as the cover of `release` once the saves asked for before it have ended.
    pub fn change_cover(
        &self,
        release: String,
        selection: BridgeCoverSelection,
    ) -> ImportAnswer<()> {
        let mut last = self.last.borrow_mut();
        let before = last.get(&release).cloned();
        let (write, named) = (self.write.clone(), release.clone());
        let save = self
            .executor
            .spawn(async move {
                if let Some(before) = before {
                    // Its own caller shows why it failed.
                    drop(before.await);
                }
                write(named, selection).await
            })
            .shared();
        last.insert(release, save.clone());
        Box::pin(save)
    }
}
