//! The editable release header: the cover beside the album identity, then the release's facts.

use bae_gpui_bae_kit::{BridgeArtistField, BridgePressingOffers, BridgeRawReleaseEdit};
use bae_gpui_bae_kit_services::{ImageCore, PersonSources};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{div, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window};

use crate::{
    GpuiReleaseFields, GpuiReleaseIdentity, PeoplePickerServices, ReleaseFieldsSetup,
    ReleaseIdentitySlots, ReleaseMetadataLayout,
};

pub struct GpuiReleaseMetadataHeader<S, H> {
    identity: Entity<GpuiReleaseIdentity<S, H>>,
    fields: Entity<GpuiReleaseFields>,
}

impl<S: PersonSources, H: ImageCore> GpuiReleaseMetadataHeader<S, H> {
    /// `values` and `offers` are the form's, and `album_people` the album's artists as core's
    /// read found them.
    pub fn new(
        setup: ReleaseFieldsSetup,
        people: PeoplePickerServices<S, H>,
        slots: ReleaseIdentitySlots,
        values: BridgeRawReleaseEdit,
        offers: BridgePressingOffers,
        album_people: Option<BridgeArtistField>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let identity_setup = setup.clone();
        let identity = cx.new(|cx| {
            GpuiReleaseIdentity::new(
                identity_setup,
                people,
                slots,
                &values,
                album_people,
                window,
                cx,
            )
        });
        let pressing = values.pressing;
        let fields = cx.new(|cx| GpuiReleaseFields::new(setup, pressing, offers, window, cx));
        Self { identity, fields }
    }

    /// Draws the identity again each time `source`, which its slots read, says it changed.
    pub(crate) fn follow_slots<T: 'static>(&self, source: &Entity<T>, cx: &mut Context<Self>) {
        self.identity.update(cx, |_, cx| cx.observe(source, |_, _, cx| cx.notify()).detach());
    }

    /// Turns the header's controls off while the form takes no change.
    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.identity.update(cx, |identity, cx| identity.set_enabled(enabled, window, cx));
        self.fields.update(cx, |fields, cx| fields.set_enabled(enabled, window, cx));
    }

    /// Takes what the form holds after a change.
    pub fn set_values(
        &mut self,
        values: BridgeRawReleaseEdit,
        offers: BridgePressingOffers,
        album_people: Option<BridgeArtistField>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.identity
            .update(cx, |identity, cx| identity.set_values(&values, album_people, window, cx));
        self.fields.update(cx, |fields, cx| fields.set_values(values.pressing, offers, window, cx));
    }
}

impl<S: PersonSources, H: ImageCore> Render for GpuiReleaseMetadataHeader<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ReleaseMetadataLayout::BLOCK_SPACING)
            .child(self.identity.clone())
            .child(self.fields.clone())
    }
}
