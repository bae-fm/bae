//! A library's cloud home, as the Sync settings show it.

use std::{fmt::Display, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, DisplayName, LocalizedFailure, StatusTone, StorageAccountWords},
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeStorageLocation,
};
use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    unless_released::UpdateUnlessReleased,
};
use bae_gpui_bae_kit_services::S3KeyLine;
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, GpuiNotice, GpuiRow, GpuiSection, NoticeDetails, NoticeDismiss, NoticeHeading,
    NoticeLook, NoticeOpening, NoticeRow, WindowAction,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_services::web_links::{OpenPage, WebLinkError};
use gpui::{App, Context, Div, ElementId, FocusHandle, IntoElement, SharedString, Task, Window};
use url::Url;

/// Opens the causes of a failure that a notice shows under the given title.
pub type OpenCauses = Rc<dyn Fn(SharedString, &DisplayError, &mut Window, &mut App)>;

/// What the section adds to the provider's rows on S3.
pub struct CloudHomeKey {
    /// The access key ID this computer uses.
    pub id: SharedString,
    /// The line after the last key call, until the person dismisses it.
    pub line: Option<S3KeyLine>,
    pub replace: WindowAction,
    pub dismiss_line: WindowAction,
    pub open_causes: OpenCauses,
}

/// The Cloud home section: the rows that say where the library syncs, the key
/// this computer uses on S3, Open in browser for a folder at the provider, and
/// under the box the line after the last key call.
pub struct GpuiCloudHome {
    pub id: ElementId,
    pub location: BridgeStorageLocation,
    pub key: Option<CloudHomeKey>,
    pub bugs: BugReports,
    pub open_page: OpenPage,
}

/// The open of the folder's page that a press started.
#[derive(Default)]
pub(crate) struct FolderPage {
    opening: Option<Task<()>>,
    /// Why the page didn't open, until the next press.
    failure: Option<PageFailure>,
}

#[derive(Clone, Copy)]
enum PageFailure {
    /// The system could not start the browser.
    Browser,
    /// The folder's address is not a web address.
    Address,
}

impl FolderPage {
    /// Why the last press opened nothing.
    pub(crate) fn failure_line(&self, strings: &Strings) -> Option<String> {
        Some(match self.failure? {
            PageFailure::Browser => WebLinkError::Failed.message(strings).into_owned(),
            PageFailure::Address => {
                text!(strings, Core, "core.error.category.internal").into_owned()
            }
        })
    }

    /// Open the folder's page at its provider, one open at a time.
    pub(crate) fn open(
        &mut self,
        address: &str,
        bugs: &BugReports,
        open_page: &OpenPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.opening.is_some() {
            return;
        }
        match Url::parse(address) {
            Ok(url) => {
                let opened = open_page(url, window, cx);
                let (address, bugs) = (address.to_owned(), bugs.clone());
                self.failure = None;
                self.opening = Some(cx.spawn(async move |page, cx| {
                    let failure = match opened.await {
                        Ok(()) => None,
                        Err(WebLinkError::Failed) => Some(PageFailure::Browser),
                        Err(error @ WebLinkError::Refused) => {
                            report_address(&bugs, &address, format_args!("{error:?}"));
                            Some(PageFailure::Address)
                        }
                    };
                    page.update_unless_released(cx, |page, cx| {
                        page.opening = None;
                        page.failure = failure;
                        cx.notify();
                    });
                }));
            }
            Err(error) => {
                report_address(bugs, address, error);
                self.failure = Some(PageFailure::Address);
            }
        }
        cx.notify();
    }
}

/// coven records only an https address, so a folder's address that doesn't parse
/// or that no browser may open is a bug. The address stays out of what leaves
/// the device.
fn report_address(bugs: &BugReports, address: &str, why: impl Display) {
    let bug = AppBug::with_local_detail(
        "the folder's address isn't a web address",
        format_args!("{address}: {why}"),
    );
    bugs.report("open the folder in the browser", bug);
}

impl GpuiCloudHome {
    /// The provider's rows, or the computer that keeps the library, alone, for a box that holds other rows too.
    pub fn provider_rows(location: &BridgeStorageLocation, strings: &Strings) -> Vec<BoxRow> {
        let row = |label: std::borrow::Cow<'static, str>, value: SharedString| {
            let mut row = GpuiRow::new(label.into_owned());
            row.value = Some(value.into());
            BoxRow::Row(Box::new(row))
        };
        let name = location.display_name(strings).into_owned().into();
        let label = match location {
            BridgeStorageLocation::OwnComputer { computer: Some(_) } => {
                text!(strings, Localizable, "Kept on")
            }
            _ => text!(strings, Localizable, "Provider"),
        };
        let mut rows = vec![row(label, name)];
        match location {
            BridgeStorageLocation::S3 { bucket, region, endpoint, .. } => {
                if let Some(endpoint) = endpoint {
                    let label = text!(strings, Localizable, "Endpoint");
                    rows.push(row(label, endpoint.clone().into()));
                }
                rows.push(row(text!(strings, Localizable, "Region"), region.clone().into()));
                rows.push(row(text!(strings, Localizable, "Bucket"), bucket.clone().into()));
            }
            BridgeStorageLocation::Dropbox { .. } | BridgeStorageLocation::OneDrive { .. } => {
                if let Some(account) = location.account_label() {
                    let label = text!(strings, Localizable, "Account");
                    rows.push(row(label, account.to_owned().into()));
                }
                if let Some(folder) = location.folder_label() {
                    let label = text!(strings, Localizable, "Folder");
                    rows.push(row(label, folder.name.clone().into()));
                }
            }
            BridgeStorageLocation::CloudKit { .. }
            | BridgeStorageLocation::OwnComputer { .. }
            | BridgeStorageLocation::StorageService => {}
        }
        rows
    }

    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        self.section(theme, strings, window, cx).element(theme, cx)
    }

    /// [`Self::element`] as a section of a pane.
    pub(crate) fn section(
        mut self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> GpuiSection {
        let mut rows = Self::provider_rows(&self.location, strings);
        let key = self.key.take();
        if let Some(key) = &key {
            rows.push(self.key_row(key, theme, strings, window, cx));
        }
        if let Some(folder) = self.location.folder_label() {
            let address = folder.web_url.clone();
            rows.extend(self.open_in_browser(address, theme, strings, window, cx));
        }
        let footer = key.and_then(|key| self.key_line(key, theme, strings, window, cx));
        GpuiSection {
            eyebrow: None,
            title: Some(text!(strings, Localizable, "Cloud home").into_owned().into()),
            content: GpuiBox { rows, empty: None }
                .element(theme, strings, window, cx)
                .into_any_element(),
            footer,
        }
    }

    fn key_row(
        &self,
        key: &CloudHomeKey,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> BoxRow {
        let replace = key.replace.clone();
        let button = self.button(
            "replace-key",
            text!(strings, Localizable, "Replace key…").into_owned(),
            theme,
            move |window, cx| replace(window, cx),
            window,
            cx,
        );
        let mut row = GpuiRow::new(text!(strings, Localizable, "Access key ID").into_owned());
        row.value = Some(key.id.clone().into());
        row.controls.push(button);
        BoxRow::Row(Box::new(row))
    }

    /// The row with Open in browser, and under it why the last press opened
    /// nothing.
    fn open_in_browser(
        &self,
        address: String,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<BoxRow> {
        let page =
            window.use_keyed_state((self.id.clone(), format!("open {address}")), cx, |_, _| {
                FolderPage::default()
            });
        let failure = page.read(cx).failure_line(strings);
        let (bugs, open_page) = (self.bugs.clone(), self.open_page.clone());
        let button = self.button(
            "open-browser",
            text!(strings, Localizable, "Open in browser").into_owned(),
            theme,
            move |window, cx| {
                page.update(cx, |page, cx| page.open(&address, &bugs, &open_page, window, cx))
            },
            window,
            cx,
        );
        let mut row = GpuiRow::new("");
        row.controls.push(button);
        let mut rows = vec![BoxRow::Row(Box::new(row))];
        rows.extend(failure.map(|line| {
            let notice = GpuiNotice::new(
                (self.id.clone(), "open-failure"),
                NoticeHeading::Line(line.into()),
                StatusTone::Danger,
                NoticeLook::Filled(NoticeRow::default()),
            );
            BoxRow::Notice(notice.element(theme, strings, cx))
        }));
        rows
    }

    /// The notice for the line after the last key call, when there is one.
    fn key_line(
        &self,
        key: CloudHomeKey,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::AnyElement> {
        let line = key.line?;
        let id = ElementId::from((self.id.clone(), "line"));
        let dismiss = NoticeDismiss {
            focus: self.focus("dismiss-line", window, cx),
            press: key.dismiss_line,
        };
        let look = NoticeLook::Filled(NoticeRow { dismiss: Some(dismiss), ..NoticeRow::default() });
        let notice = match line {
            S3KeyLine::Saved { old_key } => {
                let heading = NoticeHeading::Titled {
                    title: text!(strings, Localizable, "Saved the new S3 key.").into_owned().into(),
                    advice: old_key.map(|old_key| {
                        text!(
                            strings,
                            Localizable,
                            "Delete the old key, %@, in your S3 provider’s console.",
                            old_key
                        )
                        .into_owned()
                        .into()
                    }),
                    listed: Vec::new(),
                };
                GpuiNotice::new(id, heading, StatusTone::Info, look)
            }
            S3KeyLine::Failed(error) => {
                let Some(error) = error.display_error(strings) else {
                    unreachable!("core reports a cancelled key call as cancelled");
                };
                let title: SharedString =
                    text!(strings, Localizable, "Could not use this key").into_owned().into();
                let heading = NoticeHeading::Titled {
                    title: title.clone(),
                    advice: Some(error.line.clone().into()),
                    listed: Vec::new(),
                };
                let open_causes = key.open_causes;
                let mut notice = GpuiNotice::new(id, heading, StatusTone::Danger, look);
                notice.details = Some(NoticeDetails {
                    opening: NoticeOpening::Button,
                    focus: self.focus("line-details", window, cx),
                    tab_stop: true,
                    open: Rc::new(move |window, cx| open_causes(title.clone(), &error, window, cx)),
                });
                notice
            }
        };
        Some(notice.element(theme, strings, cx))
    }

    fn button(
        &self,
        name: &'static str,
        label: String,
        theme: GpuiTheme,
        press: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let focus = self.focus(name, window, cx);
        GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited).element(
            Control::new((self.id.clone(), name), label, &focus),
            theme,
            ButtonAction::Press,
            press,
            cx,
        )
    }

    /// The focus of one of the section's controls, kept while the window draws
    /// it.
    fn focus(&self, name: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
        kept_focus((self.id.clone(), format!("{name}-focus")), window, cx)
    }
}
