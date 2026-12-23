use gpui::Task;

/// A task slot for work that a newer request supersedes.
#[derive(Default)]
pub struct CancellableTaskSlot(Option<Task<()>>);

impl CancellableTaskSlot {
    pub fn replace(&mut self, start: impl FnOnce() -> Task<()>) {
        self.cancel();
        self.0 = Some(start());
    }

    pub fn cancel(&mut self) {
        drop(self.0.take());
    }
}
