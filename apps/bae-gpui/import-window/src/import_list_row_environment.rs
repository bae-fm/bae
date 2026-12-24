//! What the list's rows are drawn with, which the window around the list gives the table.

use bae_gpui_bae_kit::{
    bridge_upload_activity_key,
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeRadius, ThemeSize},
    BridgeImportStep, BridgeMessage, BridgeReleaseUploadTransfer, BridgeUploadActivity, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_store::{LatestStream, OutboxStore};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::{Artwork, ArtworkMask, GpuiProgressContainer, ProgressLook};
use bae_gpui_release_editing::{follow_import, import_progress_line};
use gpui::{div, AnyElement, App, AppContext, ElementId, Entity, IntoElement, Window};

pub struct ImportListRowEnvironment<H> {
    pub(crate) theme: Entity<GpuiWindowTheme>,
    pub(crate) strings: Entity<Strings>,
    /// Where a row's menu opens.
    pub(crate) menus: Entity<Presentations>,
    images: ImageStore<H>,
    /// The share each running import has reached, which an importing row's bar follows.
    import_percents: LatestStream<u32>,
    /// The upload streams a Done row's line reads while its release uploads.
    outbox: Entity<OutboxStore>,
}

impl<H> Clone for ImportListRowEnvironment<H> {
    fn clone(&self) -> Self {
        Self {
            theme: self.theme.clone(),
            strings: self.strings.clone(),
            menus: self.menus.clone(),
            images: self.images.clone(),
            import_percents: self.import_percents.clone(),
            outbox: self.outbox.clone(),
        }
    }
}

impl<H> ImportListRowEnvironment<H> {
    pub fn new(
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        images: ImageStore<H>,
        import_percents: LatestStream<u32>,
        outbox: Entity<OutboxStore>,
        menus: Entity<Presentations>,
    ) -> Self {
        Self { theme, strings, menus, images, import_percents, outbox }
    }
}

impl<H: ImageCore> ImportListRowEnvironment<H> {
    /// A row's cover at the list's artwork size, or its placeholder. The picture loads while the
    /// row is drawn, and a row that is drawn no more ends its load.
    pub(crate) fn cover(
        &self,
        id: impl Into<ElementId>,
        source: Option<ImageContent>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(ThemeSize::ROW_ARTWORK, theme)
        };
        match source {
            // The tile of a folder with no picture says nothing: the row's words say what it is.
            None => artwork.face(None, None, cx),
            Some(source) => self.strings.update(cx, |strings, cx| {
                artwork.load(
                    id,
                    Some(source),
                    ImageTurn::Visible,
                    &self.images,
                    strings,
                    window,
                    cx,
                )
            }),
        }
    }

    /// The bar of the running import of the candidate at `key`.
    pub(crate) fn import_line(
        &self,
        key: &[u8],
        step: &BridgeImportStep,
        cx: &mut App,
    ) -> Entity<GpuiProgressContainer> {
        let percents = self.import_percents.source(key.to_vec());
        import_progress_line(self.strings.clone(), self.theme.clone(), &percents, step, cx)
    }

    /// Move `line`, an import's bar, to the step and the share of the import at `key`.
    pub(crate) fn follow_import_line(
        &self,
        line: &Entity<GpuiProgressContainer>,
        key: &[u8],
        step: &BridgeImportStep,
        cx: &mut App,
    ) {
        follow_import(line, &self.import_percents.source(key.to_vec()), step, cx);
    }

    /// The bar of the release's upload.
    pub(crate) fn upload_line(
        &self,
        release_id: &str,
        cx: &mut App,
    ) -> Entity<GpuiProgressContainer> {
        let progress = self.outbox.read(cx).upload_progress(release_id);
        let view = cx.new(|cx| {
            GpuiProgressContainer::new(
                self.strings.clone(),
                self.theme.clone(),
                ProgressLook::Inline,
                |_, _| div().into_any_element(),
                cx,
            )
        });
        let message = BridgeMessage {
            key: bridge_upload_activity_key(BridgeUploadActivity::Uploading),
            args: Vec::new(),
        };
        GpuiProgressContainer::follow_share(
            &view,
            &progress,
            message,
            |transfer: &BridgeReleaseUploadTransfer| transfer.bar.fraction as f32,
            cx,
        );
        view
    }
}
