use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{focus::kept_focus, shot_elements::shown_text, Pasteboard};
use gpui::{
    div, AnyElement, App, ElementId, Entity, IntoElement, ParentElement, SharedString, Styled,
    Window,
};

use crate::GpuiCopyText;

/// An address a running server is reached at.
pub struct ServedAddress {
    pub url: SharedString,
    /// The name of the network it is on; none for this computer itself.
    pub network: Option<SharedString>,
}

/// What connects to this computer, as the words before its addresses name it.
#[derive(Clone, Copy)]
pub enum AddressUser {
    /// Apps, which connect to a server.
    Apps,
    /// The person's other devices, which connect to a library that this computer keeps.
    Devices,
}

/// Where a server is reached, each address with a button that copies it: one after the words, or a
/// list of several, each with its network's name.
pub struct GpuiServedAddresses {
    pub user: AddressUser,
    pub addresses: Vec<ServedAddress>,
}

impl GpuiServedAddresses {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { user, mut addresses } = self;
        let details = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY));
        let direction = TextDirection::translated(strings.read(cx));
        let mut copy = |address: ServedAddress, after: Option<SharedString>| {
            let id = ElementId::from(address.url.clone());
            let focus = kept_focus(id.clone(), window, cx);
            let copy_text = GpuiCopyText { id, text: address.url, after, focus };
            copy_text.element(theme, strings.read(cx), Pasteboard::copy, cx)
        };
        if addresses.len() == 1 {
            let address = addresses.remove(0);
            let address = copy(address, None);
            let strings = strings.read(cx);
            let words = match user {
                AddressUser::Apps => text!(strings, Localizable, "Apps connect at"),
                AddressUser::Devices => text!(strings, Localizable, "Devices connect at"),
            }
            .into_owned();
            return details
                .flex()
                .items_baseline()
                .gap(ThemeSpace::INLINE)
                .child(shown_text(words, cx))
                .child(address)
                .into_any_element();
        }
        let lines: Vec<_> = addresses
            .into_iter()
            .map(|mut address| {
                let after = address.network.take().map(|network| format!("({network})").into());
                let address = copy(address, after);
                div()
                    .flex()
                    .items_baseline()
                    .gap(ThemeSpace::INLINE)
                    .child(
                        div()
                            .w(ThemeSpace::EDGE - ThemeSpace::INLINE)
                            .text_align(direction.text_end())
                            .child("•"),
                    )
                    .child(address)
            })
            .collect();
        let strings = strings.read(cx);
        let words = match user {
            AddressUser::Apps => text!(strings, Localizable, "Apps connect at:"),
            AddressUser::Devices => text!(strings, Localizable, "Devices connect at:"),
        }
        .into_owned();
        details
            .flex()
            .flex_col()
            .child(shown_text(words, cx))
            .child(div().mt(ThemeSpace::LINE).children(lines))
            .into_any_element()
    }
}
