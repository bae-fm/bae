//! The page of an album the library lacks, in the card the Library shows a page in, its scroll
//! on the Library's page, which the heading follows.

use bae_gpui_album_page::{GpuiLackedAlbum, LackedAlbumScrolled};
use bae_gpui_bae_kit::{strings::Strings, text_direction::TextDirection, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::{AlbumDetailsReads, ImageCore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_library_browse::{GpuiLibraryPage, LibraryPagePlace};
use bae_gpui_page_heading::{LibraryPageScrolls, PageScroll};
use gpui::{px, Context, Entity, IntoElement, Render, Window};

pub(crate) struct LackedAlbumPage<R, I: ImageCore> {
    album: Entity<GpuiLackedAlbum<R, I>>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    scroll: PageScroll,
}

impl<R, I> LackedAlbumPage<R, I>
where
    R: AlbumDetailsReads + 'static,
    I: ImageCore,
{
    pub(crate) fn new(
        album: Entity<GpuiLackedAlbum<R, I>>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        scrolls: &Entity<LibraryPageScrolls>,
        cx: &mut Context<Self>,
    ) -> Self {
        let scroll = PageScroll::appeared(scrolls, px(0.), true, cx);
        cx.subscribe(&album, |page, _, scrolled: &LackedAlbumScrolled, cx| {
            page.scroll.moved(scrolled.0, cx);
        })
        .detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self { album, strings, theme, scroll }
    }

    /// Show the page of the lacked album `item` in place of the one shown before.
    pub(crate) fn show(&mut self, item: String, cx: &mut Context<Self>) {
        self.album.update(cx, |album, cx| album.show(item, cx));
    }
}

impl<R, I> Render for LackedAlbumPage<R, I>
where
    R: AlbumDetailsReads + 'static,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let direction = TextDirection::translated(self.strings.read(cx));
        GpuiLibraryPage { place: LibraryPagePlace::InPlace, theme, direction }
            .element(self.album.clone())
    }
}
