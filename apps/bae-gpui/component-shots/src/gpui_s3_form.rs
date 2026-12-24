use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeError, BridgeErrorCategory, BridgeStorageFailure,
};
use bae_gpui_bae_kit_services::S3SetupFields;
use bae_gpui_settings_window::GpuiS3Form;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy)]
enum State {
    None,
    Region,
    Bucket,
    Occupied,
    Key,
    Denied,
}

impl State {
    fn refusal(self) -> Option<BridgeStorageFailure> {
        match self {
            Self::None => None,
            Self::Region => Some(BridgeStorageFailure::RegionMismatch),
            Self::Bucket => Some(BridgeStorageFailure::ContainerNotFound),
            Self::Occupied => Some(BridgeStorageFailure::OwnLocationRequired),
            Self::Key => Some(BridgeStorageFailure::Authentication),
            Self::Denied => Some(BridgeStorageFailure::PermissionDenied),
        }
    }
}

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.s3-form.none", |w, cx| draw(State::None, w, cx)),
    component("gpui.component.s3-form.region", |w, cx| draw(State::Region, w, cx)),
    component("gpui.component.s3-form.bucket", |w, cx| draw(State::Bucket, w, cx)),
    component("gpui.component.s3-form.occupied", |w, cx| draw(State::Occupied, w, cx)),
    component("gpui.component.s3-form.key", |w, cx| draw(State::Key, w, cx)),
    component("gpui.component.s3-form.denied", |w, cx| draw(State::Denied, w, cx)),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = crate::gpui_presentations::stack(window, cx);
    let form = window.use_keyed_state("s3-form", cx, |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let mut fields = S3SetupFields::default();
        fields.endpoint = "https://s3.home.lan".into();
        fields.region = "us-east-1".into();
        fields.bucket = "my-bucket".into();
        fields.access_key = "a1b2c3d4e5f6".into();
        fields.secret_key = "abcdefghijkl".into();
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let mut form = GpuiS3Form::new(
            fields,
            Rc::new(|_, _, _| ()),
            Rc::new(|_, _| ()),
            stack.downgrade(),
            theme,
            strings,
            window,
            cx,
        );
        if let Some(failure) = state.refusal() {
            let category = BridgeErrorCategory::Storage { failure };
            form.refuse(&BridgeError::diagnostic(category, "The fixture refused"), cx);
        }
        form
    });
    preview(div().w_full().child(form))
}
