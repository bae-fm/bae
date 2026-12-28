use std::{future::Future, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{bridge_words::DisplayError, BridgeError};
use bae_gpui_bae_kit_services::{ImageCore, PersonWrites};
use bae_gpui_services::file_panels::{FilePanelError, FilePanelResult};
use gpui::{App, Context, EventEmitter, Task, Window, WindowId};

use crate::PictureServices;

/// Takes the file the person chose in the picture dialog.
pub type PictureChosen = Box<dyn FnOnce(FilePanelResult<Vec<u8>>, &mut Window, &mut App)>;

/// Opens the desktop's picture dialog for the window, which answers once the person chooses a
/// file or cancels.
pub type PictureDialog =
    Rc<dyn Fn(PictureChosen, &mut Window, &mut App) -> Result<(), FilePanelError>>;

/// The id of a picture that joined the kept pictures from a file.
pub(crate) struct PictureAdded(pub String);

/// Runs the writes of one person's pictures for the view that shows them. Dropping the writer
/// stops them. A failed write shows its error.
pub struct PictureWriter<S, H> {
    services: PictureServices<S, H>,
    person_id: String,
    writes: Vec<Task<()>>,
}

impl<S: 'static, H: 'static> EventEmitter<PictureAdded> for PictureWriter<S, H> {}

impl<S: PersonWrites, H: ImageCore> PictureWriter<S, H> {
    pub fn new(services: PictureServices<S, H>, person_id: String) -> Self {
        Self { services, person_id, writes: Vec::new() }
    }

    /// Keep a copy of the picture a source shows at `url`.
    pub fn keep_source_picture(&mut self, url: String, window: &Window, cx: &mut Context<Self>) {
        let write =
            self.services.people.clone().keep_person_source_picture(self.person_id.clone(), url);
        self.write(write, |_, _| {}, window.window_handle().window_id(), cx);
    }

    pub fn set_main(&mut self, picture_id: String, window: &Window, cx: &mut Context<Self>) {
        let write = self
            .services
            .people
            .clone()
            .set_main_person_picture(self.person_id.clone(), picture_id);
        self.write(write, |(), _| {}, window.window_handle().window_id(), cx);
    }

    pub fn remove(&mut self, picture_id: String, window: &Window, cx: &mut Context<Self>) {
        let write =
            self.services.people.clone().remove_person_picture(self.person_id.clone(), picture_id);
        self.write(write, |(), _| {}, window.window_handle().window_id(), cx);
    }

    /// Ask for a picture file and keep it.
    pub fn add_picture(
        &mut self,
        dialog: &PictureDialog,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let writer = cx.weak_entity();
        let chosen: PictureChosen = Box::new(move |file, window, cx| {
            writer.update_unless_released(cx, |writer, cx| writer.keep_file(file, window, cx));
        });
        if let Err(error) = dialog(chosen, window, cx) {
            self.show_dialog_error(&error, window.window_handle().window_id(), cx);
        }
    }

    fn keep_file(
        &mut self,
        file: FilePanelResult<Vec<u8>>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let window = window.window_handle().window_id();
        match file {
            Ok(Some(bytes)) => {
                let write =
                    self.services.people.clone().keep_person_picture(self.person_id.clone(), bytes);
                self.write(write, |id, cx| cx.emit(PictureAdded(id)), window, cx);
            }
            Ok(None) => {}
            Err(error) => self.show_dialog_error(&error, window, cx),
        }
    }

    fn show_dialog_error(&self, error: &FilePanelError, window: WindowId, cx: &mut Context<Self>) {
        let line = error.message(self.services.strings.read(cx)).into_owned();
        self.services.ui.update(cx, |ui, cx| {
            ui.show_error(window, DisplayError::new(line), None, cx);
        });
    }

    fn write<V: 'static>(
        &mut self,
        write: impl Future<Output = Result<V, BridgeError>> + 'static,
        done: impl FnOnce(V, &mut Context<Self>) + 'static,
        window: WindowId,
        cx: &mut Context<Self>,
    ) {
        let mut sent = self.services.unanswered.command();
        self.writes.push(cx.spawn(async move |writer, cx| {
            let answer = sent.run(write).await;
            writer.update_unless_released(cx, |writer, cx| match answer {
                Ok(value) => done(value, cx),
                Err(error) => writer.services.show_error(window, &error, cx),
            });
            drop(sent);
        }));
    }
}
