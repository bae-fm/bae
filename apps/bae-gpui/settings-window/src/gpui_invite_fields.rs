use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeInviteAccess, BridgeInviteLifetime, BridgeMemberRole,
};
use bae_gpui_bae_kit_services::InviteStorage;
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use bae_gpui_components::{
    BoxRow, FieldNote, FieldRowLabel, GpuiBox, GpuiFieldRow, GpuiNote, GpuiS3KeyFields,
    GpuiSegmentedControl, GpuiTextField, Segment,
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, AnyElement, App, Entity, Focusable, IntoElement, ParentElement, Pixels, SharedString,
    Styled, Window,
};

/// What the person types for the access an invite grants, by what the storage
/// needs.
pub enum InviteAccessFields {
    /// The email of the invited person's Dropbox account.
    Dropbox(Entity<TextEditor>),
    /// The email of the invited person's Microsoft account.
    OneDrive(Entity<TextEditor>),
    /// The invited person's S3 key, or this computer's own.
    S3 { keys: GpuiS3KeyFields, uses_own_key: bool },
    /// Nothing: the computer that keeps the library lets the person in.
    OwnComputer,
}

/// A choice the person makes on the invite form.
#[derive(Clone, Copy)]
pub enum InviteChoice {
    Role(BridgeMemberRole),
    Lifetime(BridgeInviteLifetime),
}

pub(crate) type Choose = Rc<dyn Fn(InviteChoice, &mut Window, &mut App)>;

/// The invite form's fields: the account email, or on S3 the two key fields,
/// or nothing for a library that a computer keeps, then the role and how long
/// the invite lasts.
pub struct GpuiInviteFields {
    pub access: InviteAccessFields,
    pub role: BridgeMemberRole,
    pub lifetime: BridgeInviteLifetime,
}

impl GpuiInviteFields {
    /// The form as it opens, on Member and seven days. The first field takes
    /// the focus.
    pub fn new(
        storage: InviteStorage,
        strings: &Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let mut email = |label: String, cx: &mut App| {
            let options = EditorOptions {
                id: "invite-email".into(),
                label: label.into(),
                placeholder: "".into(),
                input: InputKind::Text,
            };
            let editor = BoxedField::editor(
                options,
                String::new(),
                strings.clone(),
                theme.clone(),
                window,
                cx,
            );
            editor.focus_handle(cx).focus(window, cx);
            editor
        };
        let access = match storage {
            InviteStorage::Dropbox => {
                let label = text!(strings.read(cx), Localizable, "Dropbox email").into_owned();
                InviteAccessFields::Dropbox(email(label, cx))
            }
            InviteStorage::OneDrive => {
                let label =
                    text!(strings.read(cx), Localizable, "Microsoft account email").into_owned();
                InviteAccessFields::OneDrive(email(label, cx))
            }
            InviteStorage::S3 => InviteAccessFields::S3 {
                keys: GpuiS3KeyFields::new(
                    String::new(),
                    String::new(),
                    strings,
                    theme,
                    window,
                    cx,
                ),
                uses_own_key: false,
            },
            InviteStorage::OwnComputer => InviteAccessFields::OwnComputer,
        };
        Self { access, role: BridgeMemberRole::Member, lifetime: BridgeInviteLifetime::SevenDays }
    }

    /// The access the form asks for, once its fields hold what that needs.
    pub fn access(&self, cx: &App) -> Option<BridgeInviteAccess> {
        match &self.access {
            InviteAccessFields::Dropbox(email) => {
                InviteStorage::Dropbox.access(email.read(cx).text(), "", "", false)
            }
            InviteAccessFields::OneDrive(email) => {
                InviteStorage::OneDrive.access(email.read(cx).text(), "", "", false)
            }
            InviteAccessFields::S3 { keys, uses_own_key } => InviteStorage::S3.access(
                "",
                keys.access_key.read(cx).text(),
                keys.secret_key.read(cx).text(),
                *uses_own_key,
            ),
            InviteAccessFields::OwnComputer => InviteStorage::OwnComputer.access("", "", "", false),
        }
    }

    /// The first field the person types in, whether or not it shows; none when they type nothing.
    pub fn first_editor(&self) -> Option<&Entity<TextEditor>> {
        match &self.access {
            InviteAccessFields::Dropbox(email) | InviteAccessFields::OneDrive(email) => Some(email),
            InviteAccessFields::S3 { keys, .. } => Some(&keys.access_key),
            InviteAccessFields::OwnComputer => None,
        }
    }

    /// The fields, with `failure` under them.
    pub fn element(
        &self,
        failure: Option<AnyElement>,
        choose: Choose,
        strings: &Strings,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        // The labels' column: the S3 labels are the shorter.
        let label_width = match self.access {
            InviteAccessFields::S3 { .. } => px(120.),
            InviteAccessFields::Dropbox(_)
            | InviteAccessFields::OneDrive(_)
            | InviteAccessFields::OwnComputer => px(150.),
        };
        let access = self.access_element(label_width, direction, strings, theme, window, cx);
        let choices = self.choices(choose, label_width, direction, strings, theme, window, cx);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::FIELD_INSET)
            .children(access)
            .child(choices)
            .children(failure)
            .into_any_element()
    }

    fn access_element(
        &self,
        label_width: Pixels,
        direction: TextDirection,
        strings: &Strings,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let field = |label: Cow<'static, str>,
                     editor: &Entity<TextEditor>,
                     note: Option<Cow<'static, str>>,
                     cx: &App| {
            let control = GpuiTextField {
                label: None,
                editor: editor.clone(),
                note: note.map(|note| FieldNote::Note(note.into_owned().into())),
            }
            .element(None, direction, theme, cx);
            field_row(label.into_owned().into(), label_width, control, direction, theme, cx)
        };
        let rows = match &self.access {
            InviteAccessFields::Dropbox(email) => vec![field(
                text!(strings, Localizable, "Dropbox email"),
                email,
                Some(text!(
                    strings,
                    Localizable,
                    "The library is shared with this Dropbox account so they can join."
                )),
                cx,
            )],
            InviteAccessFields::OneDrive(email) => vec![field(
                text!(strings, Localizable, "Microsoft account email"),
                email,
                Some(text!(
                    strings,
                    Localizable,
                    "The library is shared with this Microsoft account so they can join."
                )),
                cx,
            )],
            InviteAccessFields::OwnComputer => return None,
            InviteAccessFields::S3 { uses_own_key: true, .. } => {
                let note = text!(strings, Core, "ui.gpui.invite.own_key_removal");
                return Some(
                    GpuiNote(note.into_owned().into()).element(theme, cx).into_any_element(),
                );
            }
            InviteAccessFields::S3 { keys, uses_own_key: false } => vec![
                field(text!(strings, Localizable, "Access key ID"), &keys.access_key, None, cx),
                field(
                    text!(strings, Localizable, "Secret access key"),
                    &keys.secret_key,
                    Some(text!(
                        strings,
                        Localizable,
                        "Their own key to the S3 storage, so they can join."
                    )),
                    cx,
                ),
            ],
        };
        Some(boxed(rows, strings, theme, window, cx))
    }

    fn choices(
        &self,
        choose: Choose,
        label_width: Pixels,
        direction: TextDirection,
        strings: &Strings,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let roles = [
            (BridgeMemberRole::Member, "member", text!(strings, Localizable, "Member")),
            (BridgeMemberRole::Admin, "admin", text!(strings, Localizable, "Admin")),
        ];
        let lifetimes = [
            (BridgeInviteLifetime::SevenDays, "seven-days", text!(strings, Localizable, "7 days")),
            (
                BridgeInviteLifetime::ThirtyDays,
                "thirty-days",
                text!(strings, Localizable, "30 days"),
            ),
        ];
        let role_label: SharedString = text!(strings, Localizable, "Role").into_owned().into();
        let lifetime_label: SharedString =
            text!(strings, Localizable, "Invite lasts").into_owned().into();
        let pick = choose.clone();
        let role = segments("invite-role", role_label.clone(), roles, self.role, direction, theme)
            .element(
                move |chosen, window, cx| {
                    let role = if chosen.as_ref() == "admin" {
                        BridgeMemberRole::Admin
                    } else {
                        BridgeMemberRole::Member
                    };
                    pick(InviteChoice::Role(role), window, cx)
                },
                window,
                cx,
            );
        let lifetime = segments(
            "invite-lifetime",
            lifetime_label.clone(),
            lifetimes,
            self.lifetime,
            direction,
            theme,
        )
        .element(
            move |chosen, window, cx| {
                let lifetime = if chosen.as_ref() == "thirty-days" {
                    BridgeInviteLifetime::ThirtyDays
                } else {
                    BridgeInviteLifetime::SevenDays
                };
                choose(InviteChoice::Lifetime(lifetime), window, cx)
            },
            window,
            cx,
        );
        let rows = vec![
            field_row(role_label, label_width, role, direction, theme, cx),
            field_row(lifetime_label, label_width, lifetime, direction, theme, cx),
        ];
        boxed(rows, strings, theme, window, cx)
    }
}

/// The control that picks one of `options`, each a value with its id and name.
fn segments<V: PartialEq>(
    id: &'static str,
    label: SharedString,
    options: [(V, &'static str, Cow<'static, str>); 2],
    selected: V,
    direction: TextDirection,
    theme: GpuiTheme,
) -> GpuiSegmentedControl {
    let selected = options
        .iter()
        .find(|(value, ..)| *value == selected)
        .map(|(_, id, _)| SharedString::from(*id));
    let segments = options
        .map(|(_, id, label)| Segment { choice: Choice::new(id, label.into_owned()), icon: None });
    GpuiSegmentedControl {
        group: ChoiceGroup { id: id.into(), label, selected, enabled: true, direction, theme },
        segments: segments.into(),
        fills_width: true,
    }
}

/// A labelled row of a box.
fn field_row(
    label: SharedString,
    width: Pixels,
    control: AnyElement,
    direction: TextDirection,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    let label = FieldRowLabel::Shown { text: label, width };
    GpuiFieldRow { label, field: control, after: None }
        .element(direction, theme, cx)
        .into_any_element()
}

fn boxed(
    rows: Vec<AnyElement>,
    strings: &Strings,
    theme: GpuiTheme,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let rows = rows.into_iter().map(BoxRow::Control).collect();
    GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element()
}
