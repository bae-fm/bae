//! A person's kept pictures in the person editor.

use std::collections::HashMap;

use bae_gpui_bae_kit::{
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgePersonPicture, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonWrites};
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{Role as ShotRole, Semantics},
    view_work_counter::ViewWorkCounter,
    AnchorBounds, ButtonAction, ContextMenu, GpuiButton, GpuiMenuItem, MenuEntry, Presentations,
    WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkMask, PictureTile, PictureTileChip};
use bae_gpui_picture_gallery::{
    kept_face, KeptPictures, PictureDialog, PictureServices, PictureWriter,
};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, ElementId, Entity, FocusHandle, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

/// The side of a kept picture's round tile.
const TILE: Pixels = px(72.);

/// A round tile for each of the person's kept pictures, the main one ringed with its chip, then
/// *Browse sources…* and *Add picture*. A picture offers *Use as main* and *Remove*, which write
/// at once, as adding one does.
pub struct GpuiKeptPictures<S, H> {
    services: PictureServices<S, H>,
    kept: Entity<KeptPictures>,
    writer: Entity<PictureWriter<S, H>>,
    /// The window's menus.
    stack: Entity<Presentations>,
    dialog: PictureDialog,
    browse: WindowAction,
    /// Where each picture's menu opens and returns the keys, by the picture's id.
    tiles: HashMap<String, (FocusHandle, AnchorBounds)>,
    browse_focus: FocusHandle,
    add_focus: FocusHandle,
}

impl<S: PersonWrites, H: ImageCore> GpuiKeptPictures<S, H> {
    /// The pictures `kept` reads of the person `person_id`. `browse` opens the sheet of the
    /// sources' pictures, and `dialog` the picture dialog.
    pub fn new(
        services: PictureServices<S, H>,
        person_id: String,
        kept: Entity<KeptPictures>,
        stack: Entity<Presentations>,
        dialog: PictureDialog,
        browse: WindowAction,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&kept, |_, _, cx| cx.notify()).detach();
        cx.observe(services.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(services.theme(), |_, _, cx| cx.notify()).detach();
        let writer = cx.new(|_| PictureWriter::new(services.clone(), person_id));
        Self {
            services,
            kept,
            writer,
            stack,
            dialog,
            browse,
            tiles: HashMap::new(),
            browse_focus: cx.focus_handle(),
            add_focus: cx.focus_handle(),
        }
    }

    fn tile(
        &mut self,
        picture: &BridgePersonPicture,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = picture.picture_id.clone();
        let (focus, anchor) = self
            .tiles
            .entry(id.clone())
            .or_insert_with(|| (cx.focus_handle(), AnchorBounds::default()))
            .clone();
        let face = kept_face(
            &self.services,
            ElementId::Name(format!("editor-picture-face:{id}").into()),
            picture,
            tile_style(picture.is_main, theme),
            ImageTurn::Visible,
            window,
            cx,
        );
        let strings = self.services.strings().read(cx);
        let tile = PictureTile {
            artwork: tile_style(picture.is_main, theme),
            chip: picture.is_main.then_some(PictureTileChip::Main),
        }
        .element(move |_| face, strings, cx);
        let label: SharedString =
            text!(strings, Localizable, "Kept in your library").into_owned().into();
        let mut semantics = Semantics::new(ShotRole::Image, "image");
        semantics.label = Some(label.to_string());
        semantics.selected = Some(picture.is_main);
        let control =
            Control::new(ElementId::Name(format!("editor-picture:{id}").into()), label, &focus);
        let view =
            control.element(div().child(tile), Role::Image, theme).aria_selected(picture.is_main);
        let view = ContextMenu {
            stack: self.stack.clone(),
            focus,
            anchor: anchor.clone(),
            entries: self.menu(picture, cx),
        }
        .attach(view);
        let tile = control.state(view).observed(semantics, cx);
        div().relative().flex_none().child(tile).child(anchor.record()).into_any_element()
    }

    /// *Use as main*, for a picture that is not, and *Remove*.
    fn menu(
        &self,
        picture: &BridgePersonPicture,
        cx: &Context<Self>,
    ) -> bae_gpui_bae_kit_views::MenuLines {
        let strings = self.services.strings().read(cx);
        let use_as_main: SharedString =
            text!(strings, Localizable, "Use as main").into_owned().into();
        let remove: SharedString = text!(strings, Localizable, "Remove").into_owned().into();
        let (writer, id, is_main) =
            (self.writer.clone(), picture.picture_id.clone(), picture.is_main);
        std::rc::Rc::new(move |_: &mut App| {
            let mut entries = Vec::new();
            if !is_main {
                let (writer, id) = (writer.clone(), id.clone());
                entries.push(MenuEntry::Item(GpuiMenuItem::new(
                    use_as_main.clone(),
                    move |window, cx| {
                        writer.update(cx, |writer, cx| writer.set_main(id.clone(), window, cx));
                    },
                )));
            }
            let (writer, id) = (writer.clone(), id.clone());
            entries.push(MenuEntry::Item(GpuiMenuItem::new(remove.clone(), move |window, cx| {
                writer.update(cx, |writer, cx| writer.remove(id.clone(), window, cx));
            })));
            entries
        })
    }

    fn buttons(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let strings = self.services.strings().read(cx);
        let browse = self.browse.clone();
        let browses = GpuiButton::default().element(
            Control::new(
                "person-browse-sources",
                text!(strings, Localizable, "Browse sources…").into_owned(),
                &self.browse_focus,
            ),
            theme,
            ButtonAction::Press,
            move |window, cx| browse(window, cx),
            cx,
        );
        let (writer, dialog) = (self.writer.clone(), self.dialog.clone());
        let words = text!(strings, Localizable, "+ Add").into_owned();
        let adds = GpuiButton { words: Some(words.into()), ..Default::default() }.element(
            Control::new(
                "person-add-picture",
                text!(strings, Core, "ui.gpui.person.add_picture").into_owned(),
                &self.add_focus,
            ),
            theme,
            ButtonAction::Press,
            move |window, cx| {
                writer.update(cx, |writer, cx| writer.add_picture(&dialog, window, cx));
            },
            cx,
        );
        [browses, adds]
    }
}

fn tile_style(is_main: bool, theme: GpuiTheme) -> Artwork {
    Artwork { mask: ArtworkMask::Round, selected: is_main, ..Artwork::square(TILE, theme) }
}

impl<S: PersonWrites, H: ImageCore> Render for GpuiKeptPictures<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme().read(cx).theme();
        let pictures = self.kept.read(cx).pictures().map(|kept| kept.pictures.clone());
        let mut row = div().flex().items_center().gap(ThemeSpace::FIELD_INSET);
        if let Some(pictures) = pictures {
            self.tiles.retain(|id, _| pictures.iter().any(|picture| picture.picture_id == *id));
            for picture in &pictures {
                row = row.child(self.tile(picture, theme, window, cx));
            }
            row = row.children(self.buttons(theme, cx));
        }
        row
    }
}
