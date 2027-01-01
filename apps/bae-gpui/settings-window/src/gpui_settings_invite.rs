use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeErrorDetails, LocalizedFailure},
    text, BridgeError, BridgeInviteAccess,
};
use bae_gpui_bae_kit_services::{InviteStorage, MembershipReads, Sync as LibrarySync};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, EntitySheet, GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use bae_gpui_services::ui_store::show_reworded_error;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, Render,
    Window,
};

use crate::{
    gpui_invite::INVITE_WIDTH, gpui_invite_fields::Choose, gpui_invite_parts::sheet_failure,
    GpuiInviteFields, GpuiInviteParts, InviteAccessFields, InviteChoice,
};

/// Takes the id of the invite the form made, for the caller to show its code.
type Created = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// The sheet where an admin invites a person: the access they reach the
/// storage with, their role and how long the invite lasts. The invited person
/// types their own name when they join. A creation under way goes on after the
/// sheet closes, and then opens no code.
pub struct GpuiSettingsInvite<S, R: MembershipReads> {
    parts: GpuiInviteParts<S, R>,
    fields: GpuiInviteFields,
    creating: bool,
    failure: Option<BridgeError>,
    presented: Option<EntitySheet>,
    created: Created,
    cancel: FocusHandle,
    create: FocusHandle,
    key_owner: FocusHandle,
    details: FocusHandle,
}

impl<S: LibrarySync, R: MembershipReads + 'static> GpuiSettingsInvite<S, R> {
    /// Show the form over the window of `parts.stack`.
    pub fn open(
        parts: GpuiInviteParts<S, R>,
        storage: InviteStorage,
        created: impl Fn(String, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        // The fields take the focus as they are made; the sheet notes what had
        // it before, to give it back when it closes. A form with no fields
        // gives the focus to Create invite.
        let invoker = window.focused(cx);
        let theme = parts.theme.clone();
        let fields = GpuiInviteFields::new(storage, &parts.strings, theme, window, cx);
        let create = cx.focus_handle().tab_stop(true);
        let first =
            fields.first_editor().map_or_else(|| create.clone(), |editor| editor.focus_handle(cx));
        if let Some(invoker) = invoker {
            window.focus(&invoker, cx);
        }
        // A released stack has closed with its window.
        let Some(stack) = parts.stack.upgrade() else { return };
        let sheet = cx.new(|cx: &mut Context<Self>| Self {
            parts,
            fields,
            creating: false,
            failure: None,
            presented: None,
            created: Rc::new(created),
            cancel: cx.focus_handle().tab_stop(true),
            create,
            key_owner: cx.focus_handle().tab_stop(true),
            details: cx.focus_handle(),
        });
        let presented =
            EntitySheet::open(&stack, &sheet, first, Self::face, Self::cancel, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    }

    /// Cancel is off while the invite is created.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.creating {
            self.close(window, cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = &self.presented {
            presented.withdraw(window, cx);
        }
    }

    fn choose(&mut self, choice: InviteChoice, cx: &mut Context<Self>) {
        match choice {
            InviteChoice::Role(role) => self.fields.role = role,
            InviteChoice::Lifetime(lifetime) => self.fields.lifetime = lifetime,
        }
        cx.notify();
    }

    fn set_own_key(&mut self, own: bool, cx: &mut Context<Self>) {
        if let InviteAccessFields::S3 { uses_own_key, .. } = &mut self.fields.access {
            *uses_own_key = own;
            cx.notify();
        }
    }

    /// The access the form asks for, while no invite is being created.
    fn askable(&self, cx: &App) -> Option<BridgeInviteAccess> {
        self.fields.access(cx).filter(|_| !self.creating)
    }

    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(access) = self.askable(cx) else { return };
        self.creating = true;
        self.failure = None;
        cx.notify();
        let call =
            self.parts.sync.clone().invite_member(self.fields.role, access, self.fields.lifetime);
        let mut command = self.parts.command();
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        let handle = window.window_handle();
        cx.spawn(async move |sheet, cx| {
            let answer = command.run(call).await;
            if let Err(error) = &answer {
                error.log_failure("Create an invite");
            }
            cx.update(|cx| {
                let shown = sheet.upgrade().filter(|sheet| {
                    sheet.read(cx).presented.as_ref().is_some_and(|sheet| sheet.is_open(cx))
                });
                let answered = shown.is_some_and(|sheet: Entity<Self>| {
                    let answer = answer.clone();
                    handle
                        .update(cx, |_, window, cx| {
                            sheet.update(cx, |sheet, cx| sheet.answered(answer, window, cx))
                        })
                        .is_ok()
                });
                if answered {
                    return;
                }
                let Err(error) = answer else { return };
                let reword = |strings: &bae_gpui_bae_kit::strings::Strings, line: &str| {
                    text!(strings, Localizable, "Could not invite: %@", line).into_owned()
                };
                let window = handle.window_id();
                show_reworded_error(&ui, &strings, window, &error, None, reword, cx);
            });
            drop(command);
        })
        .detach();
    }

    fn answered(
        &mut self,
        answer: Result<String, BridgeError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.creating = false;
        match answer {
            Ok(invite) => {
                self.close(window, cx);
                (self.created)(invite, window, cx);
            }
            Err(error) => self.failure = Some(error),
        }
        cx.notify();
    }

    /// The sheet's frame and buttons over its fields, which the sheet draws as a view.
    fn face(
        &self,
        sheet: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let content = sheet.clone().into_any_element();
        let sheet = sheet.downgrade();
        let leading = match &self.fields.access {
            InviteAccessFields::S3 { uses_own_key, .. } => {
                let own = !*uses_own_key;
                let label = if own {
                    text!(strings, Localizable, "Use my key instead")
                } else {
                    text!(strings, Localizable, "Use their own key instead")
                };
                let sheet = sheet.clone();
                Some(
                    GpuiButton::new(
                        ButtonKind::Secondary,
                        ButtonSize::Regular,
                        ButtonTone::Inherited,
                    )
                    .element(
                        Control::new("invite-key-owner", label.into_owned(), &self.key_owner),
                        theme,
                        ButtonAction::Press,
                        move |_, cx| {
                            sheet
                                .update_unless_released(cx, |sheet, cx| sheet.set_own_key(own, cx));
                        },
                        cx,
                    ),
                )
            }
            InviteAccessFields::Dropbox(_)
            | InviteAccessFields::OneDrive(_)
            | InviteAccessFields::OwnComputer => None,
        };
        let cancel = cancel.clone();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "invite-cancel",
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel,
                    )
                    .enabled(!self.creating),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let create =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "invite-create",
                        text!(strings, Localizable, "Create invite").into_owned(),
                        &self.create,
                    )
                    .enabled(self.askable(cx).is_some()),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| {
                        sheet.update_unless_released(cx, |sheet, cx| sheet.create(window, cx));
                    },
                    cx,
                );
        GpuiSheet {
            width: INVITE_WIDTH,
            layout: SheetLayout::Content(Some(SheetHeading {
                title: text!(strings, Localizable, "Invite a person").into_owned().into(),
                message: None,
            })),
            content,
            footer: Some(
                GpuiSheetFooter {
                    leading: leading.into_iter().map(IntoElement::into_any_element).collect(),
                    trailing: vec![cancel.into_any_element(), create.into_any_element()],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}

impl<S: LibrarySync, R: MembershipReads + 'static> Render for GpuiSettingsInvite<S, R> {
    /// The fields, with why the last creation failed under them.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let sheet = cx.weak_entity();
        let error = self.failure.as_ref();
        let error = error.and_then(|error| error.display_error(self.parts.strings.read(cx)));
        let failure = error.map(|error| {
            let (stack, strings) = (&self.parts.stack, &self.parts.strings);
            sheet_failure("invite-failure", &error, &self.details, stack, theme, strings, cx)
        });
        self.parts.strings.clone().update(cx, |strings, cx| {
            let choose: Choose = Rc::new(move |choice, _, cx| {
                // A released sheet has closed.
                sheet.update_unless_released(cx, |sheet, cx| sheet.choose(choice, cx));
            });
            self.fields.element(failure, choose, strings, theme, window, cx)
        })
    }
}
