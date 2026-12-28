//! The file picker of a fake computer.

use std::{cell::RefCell, path::PathBuf, rc::Rc};

use bae_gpui_services::file_panels::{PickPath, PickRequest};
use gpui::{AsyncWindowContext, Task};

/// Answers the next ask with the path a scene chose.
#[derive(Clone, Default)]
pub struct FakeFilePicker {
    chosen: Rc<RefCell<Option<PathBuf>>>,
}

impl FakeFilePicker {
    /// Answer the next ask with `path`.
    pub fn choose(&self, path: PathBuf) {
        *self.chosen.borrow_mut() = Some(path);
    }

    pub fn pick_path(&self) -> PickPath {
        let chosen = self.chosen.clone();
        Rc::new(move |_: PickRequest, _: &mut AsyncWindowContext| {
            let path = chosen.borrow_mut().take();
            Task::ready(Ok(Some(path.expect("the picker opened and the scene chose no file"))))
        })
    }
}
