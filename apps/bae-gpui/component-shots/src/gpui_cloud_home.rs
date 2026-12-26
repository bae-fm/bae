use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::StatusTone, diagnostics::BugReports, theme::ThemeSpace, BridgeDropboxLocation,
    BridgeFolderLabel, BridgeStorageLocation, BugReporter, ErrorFields, PanicDetails,
};
use bae_gpui_bae_kit_services::S3KeyLine;
use bae_gpui_bae_kit_views::{GpuiRow, RowText, RowValue};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_services::web_links::open_website;
use bae_gpui_settings_window::{CloudHomeKey, GpuiCloudHome};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy)]
enum State {
    S3,
    S3KeyReplaced,
    Dropbox,
    OneDrive,
    DropboxFolderUnknown,
    BareInABox,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.cloud-home.s3", |w, cx| draw(State::S3, w, cx)),
    component("gpui.component.cloud-home.s3-key-replaced", |w, cx| {
        draw(State::S3KeyReplaced, w, cx)
    }),
    component("gpui.component.cloud-home.dropbox", |w, cx| draw(State::Dropbox, w, cx)),
    component("gpui.component.cloud-home.onedrive", |w, cx| draw(State::OneDrive, w, cx)),
    component("gpui.component.cloud-home.dropbox-folder-unknown", |w, cx| {
        draw(State::DropboxFolderUnknown, w, cx)
    }),
    component("gpui.component.cloud-home.bare-in-a-box", |w, cx| draw(State::BareInABox, w, cx)),
];

/// A shot presses nothing, so its section reports no bug.
struct Unpressed;

impl BugReporter for Unpressed {
    fn report(&self, operation: &str, _: &str, _: &ErrorFields) {
        unreachable!("a shot reported a bug: {operation}");
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &ErrorFields::default());
    }
}

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let account = Some("mara.quill@example.com".to_owned());
    let folder = Some(BridgeFolderLabel {
        name: "Music".into(),
        web_url: "https://example.com/Music".into(),
    });
    let dropbox = |folder_label| BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::SharedFolder { namespace_id: "shot-space".into() },
        account_label: account.clone(),
        folder_label,
    };
    let location = match state {
        State::S3 | State::S3KeyReplaced => BridgeStorageLocation::S3 {
            bucket: "my-bucket".into(),
            region: "us-east-1".into(),
            endpoint: Some("https://s3.home.lan".into()),
            profile: None,
        },
        State::Dropbox | State::BareInABox => dropbox(folder),
        State::DropboxFolderUnknown => dropbox(None),
        State::OneDrive => BridgeStorageLocation::OneDrive {
            drive_id: "shot-drive".into(),
            folder_id: "shot-folder".into(),
            account_label: account.clone(),
            folder_label: folder,
        },
    };
    if let State::BareInABox = state {
        let mut status = GpuiRow::new("Status");
        status.value = Some(RowValue::Line(RowText {
            text: "Synced".into(),
            tone: Some(StatusTone::Success),
        }));
        let mut rows = vec![BoxRow::Row(Box::new(status))];
        rows.extend(GpuiCloudHome::provider_rows(&location, &strings));
        return preview(
            div()
                .w_full()
                .child(GpuiBox { rows, empty: None }.element(theme, &strings, window, cx)),
        );
    }
    let key = match state {
        State::S3 => Some(("AKIA4EXAMPLEOLD", None)),
        State::S3KeyReplaced => Some((
            "AKIA4EXAMPLENEW",
            Some(S3KeyLine::Saved { old_key: Some("AKIA4EXAMPLEOLD".into()) }),
        )),
        _ => None,
    };
    let section = GpuiCloudHome {
        id: "cloud-home".into(),
        location,
        key: key.map(|(id, line)| CloudHomeKey {
            id: id.into(),
            line,
            replace: Rc::new(|_, _| ()),
            dismiss_line: Rc::new(|_, _| ()),
            open_causes: Rc::new(|_, _, _, _| ()),
        }),
        bugs: BugReports::new(Arc::new(Unpressed)),
        open_page: Rc::new(open_website),
    };
    // The board's row includes the space a section keeps above itself.
    preview(
        div()
            .size_full()
            .pt(ThemeSpace::GROUP + ThemeSpace::LINE)
            .child(section.element(theme, &strings, window, cx)),
    )
}
