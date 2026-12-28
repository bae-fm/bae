//! The form that asks where S3 storage is and for its key.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeSaveSyncConfig,
};
use bae_gpui_bae_kit_services::{S3SetupField, S3SetupFields};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, FailureNotice, GpuiButton, GpuiNotice, GpuiSection, NoticeHeading, NoticeLook,
    NoticeRow, Presentations, WindowAction,
};
use bae_gpui_components::{
    BoxRow, FieldNote, FieldRowLabel, GpuiBox, GpuiFieldRow, GpuiS3KeyFields, GpuiSheetFooter,
    GpuiTextField,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, AnyElement, App, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled, Subscription,
    WeakEntity, Window,
};

/// Sets up S3 storage with what the person typed.
pub type SetUpS3 = Rc<dyn Fn(BridgeSaveSyncConfig, &mut Window, &mut App)>;

/// Where one typed value goes.
type Value = fn(&mut S3SetupFields) -> &mut String;

/// Asks for the endpoint, region and bucket, then the access key, over *Cancel*
/// and *Set up*. The form starts no setup: it hands the typed values to
/// `set_up`, and its caller gives it back the refusal. The form keeps what the
/// person typed for as long as it lives.
pub struct GpuiS3Form {
    fields: S3SetupFields,
    endpoint: Entity<TextEditor>,
    region: Entity<TextEditor>,
    bucket: Entity<TextEditor>,
    key: GpuiS3KeyFields,
    /// A refusal that names no field, shown over the form.
    refusal: Option<BridgeError>,
    set_up: SetUpS3,
    cancel: WindowAction,
    presentations: WeakEntity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    cancel_focus: FocusHandle,
    set_up_focus: FocusHandle,
    /// The focus of a refusal's *Details*.
    details_focus: FocusHandle,
    _typing: [Subscription; 5],
}

impl GpuiS3Form {
    pub fn new(
        fields: S3SetupFields,
        set_up: SetUpS3,
        cancel: WindowAction,
        presentations: WeakEntity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let words = strings.read(cx);
        let [endpoint_label, region_label, bucket_label] = [
            text!(words, Localizable, "Endpoint"),
            text!(words, Localizable, "Region"),
            text!(words, Localizable, "Bucket"),
        ]
        .map(|label| SharedString::from(label.into_owned()));
        let mut editor = |id: &'static str, label: SharedString, value: &str| {
            let options = EditorOptions {
                id: id.into(),
                label,
                placeholder: SharedString::default(),
                input: InputKind::Text,
            };
            BoxedField::editor(
                options,
                value.to_owned(),
                strings.clone(),
                theme.clone(),
                window,
                cx,
            )
        };
        let endpoint = editor("s3-endpoint", endpoint_label, &fields.endpoint);
        let region = editor("s3-region", region_label, &fields.region);
        let bucket = editor("s3-bucket", bucket_label, &fields.bucket);
        let (access_key, secret_key) = (fields.access_key.clone(), fields.secret_key.clone());
        let key =
            GpuiS3KeyFields::unfocused(access_key, secret_key, &strings, theme.clone(), window, cx);
        let values: [(&Entity<TextEditor>, Value); 5] = [
            (&endpoint, |fields| &mut fields.endpoint),
            (&region, |fields| &mut fields.region),
            (&bucket, |fields| &mut fields.bucket),
            (&key.access_key, |fields| &mut fields.access_key),
            (&key.secret_key, |fields| &mut fields.secret_key),
        ];
        let typing = values.map(|(editor, value)| {
            cx.subscribe(editor, move |form, editor, event, cx| match event {
                EditorEvent::Edited { .. } => {
                    let ready = form.fields.ready();
                    *value(&mut form.fields) = editor.read(cx).text().to_owned();
                    if form.fields.ready() != ready {
                        cx.notify();
                    }
                }
                EditorEvent::Submitted | EditorEvent::Escaped | EditorEvent::Blurred => {}
            })
        });
        Self {
            fields,
            endpoint,
            region,
            bucket,
            key,
            refusal: None,
            set_up,
            cancel,
            presentations,
            theme,
            strings,
            cancel_focus: cx.focus_handle().tab_stop(true),
            set_up_focus: cx.focus_handle().tab_stop(true),
            details_focus: cx.focus_handle(),
            _typing: typing,
        }
    }

    /// Show why the setup that was handed the values was refused: under the
    /// field it names, else over the form.
    pub fn refuse(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        self.fields.clear_failure();
        self.refusal = (!self.fields.place(error)).then(|| error.clone());
        self.mark_fields(cx);
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.fields.ready() {
            return;
        }
        self.fields.clear_failure();
        self.refusal = None;
        self.mark_fields(cx);
        cx.notify();
        let (set_up, config) = (self.set_up.clone(), self.fields.config());
        // The caller may answer by updating this form.
        window.defer(cx, move |window, cx| set_up(config, window, cx));
    }

    fn mark_fields(&self, cx: &mut Context<Self>) {
        let failed = self.fields.field_failure().map(|(field, _)| *field);
        for (editor, field) in
            [(&self.region, S3SetupField::Region), (&self.bucket, S3SetupField::Bucket)]
        {
            editor.update(cx, |editor, cx| editor.set_invalid(failed == Some(field), cx));
        }
    }

    /// What the form says over its fields about a refusal that names none.
    fn notice(&self, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        let error = self.refusal.as_ref()?;
        let strings = self.strings.read(cx);
        let look = NoticeLook::Quiet(NoticeRow::default());
        if let Some(rejection) = S3SetupFields::key_rejection(error) {
            let (title, detail) = rejection.words(strings);
            let heading = NoticeHeading::Titled {
                title: title.into(),
                advice: Some(detail.into()),
                listed: Vec::new(),
            };
            let notice = GpuiNotice::new("s3-refusal", heading, StatusTone::Danger, look);
            return Some(notice.element(theme, strings, cx));
        }
        let notice = FailureNotice {
            id: "s3-refusal",
            title: None,
            error: &error.display_error(strings)?,
            look,
            retry: None,
            details_focus: self.details_focus.clone(),
        };
        Some(notice.element(self.presentations.clone(), &self.strings, theme, cx))
    }

    fn row(
        &self,
        id: &'static str,
        label: SharedString,
        editor: &Entity<TextEditor>,
        field: Option<S3SetupField>,
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &App,
    ) -> BoxRow {
        let note = self
            .fields
            .field_failure()
            .filter(|(failed, _)| Some(*failed) == field)
            .and_then(|(_, error)| error.display_error(self.strings.read(cx)))
            .map(|error| FieldNote::Error(error.line.into()));
        let field = GpuiTextField { label: None, editor: editor.clone(), note }
            .element(None, direction, theme, cx);
        let label = FieldRowLabel::Shown { text: label, width: GpuiS3KeyFields::LABEL_WIDTH };
        let row = GpuiFieldRow { label, field, after: None }.element(direction, theme, cx);
        BoxRow::Control(row.id(id).role(Role::Group).into_any_element())
    }

    fn buttons(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> GpuiSheetFooter {
        let strings = self.strings.read(cx);
        let cancel = self.cancel.clone();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "s3-cancel",
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let form = cx.entity().downgrade();
        let set_up =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "s3-set-up",
                        text!(strings, Localizable, "Set up").into_owned(),
                        &self.set_up_focus,
                    )
                    .enabled(self.fields.ready()),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| {
                        // A released form has closed.
                        form.update_unless_released(cx, |form, cx| form.submit(window, cx));
                    },
                    cx,
                );
        GpuiSheetFooter {
            leading: Vec::new(),
            trailing: vec![cancel.into_any_element(), set_up.into_any_element()],
        }
    }
}

/// The endpoint's field, which takes the focus as the sheet opens.
impl Focusable for GpuiS3Form {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.endpoint.focus_handle(cx)
    }
}

impl Render for GpuiS3Form {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let notice = self.notice(theme, cx);
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let row = |id, label: std::borrow::Cow<'static, str>, editor, field| {
            let label = SharedString::from(label.into_owned());
            self.row(id, label, editor, field, direction, theme, cx)
        };
        let location = vec![
            row("s3-endpoint-row", text!(strings, Localizable, "Endpoint"), &self.endpoint, None),
            row(
                "s3-region-row",
                text!(strings, Localizable, "Region"),
                &self.region,
                Some(S3SetupField::Region),
            ),
            row(
                "s3-bucket-row",
                text!(strings, Localizable, "Bucket"),
                &self.bucket,
                Some(S3SetupField::Bucket),
            ),
        ];
        let key = vec![
            row(
                "s3-access-key-row",
                text!(strings, Localizable, "Access key ID"),
                &self.key.access_key,
                None,
            ),
            row(
                "s3-secret-key-row",
                text!(strings, Localizable, "Secret access key"),
                &self.key.secret_key,
                None,
            ),
        ];
        let [location, key] = [
            (text!(strings, Localizable, "Location"), location),
            (text!(strings, Localizable, "Key"), key),
        ]
        .map(|(title, rows)| {
            let content = GpuiBox { rows, empty: None }.element(theme, strings, window, cx);
            GpuiSection {
                eyebrow: None,
                title: Some(title.into_owned().into()),
                content: content.into_any_element(),
                footer: None,
            }
            .element(theme, cx)
            .mt(ThemeSpace::GROUP + ThemeSpace::LINE)
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .children(notice)
            .child(location)
            .child(key)
            .child(self.buttons(theme, cx))
    }
}
