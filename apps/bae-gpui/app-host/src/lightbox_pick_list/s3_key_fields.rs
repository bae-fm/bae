use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    bridge_words::StatusTone,
    strings::Strings,
    text_direction::TextDirection,
    theme::{AccentChoice, GpuiTheme, SurfaceTone},
};
use bae_gpui_bae_kit_views::{
    focus, view_work_counter::ViewWorkCounter, GpuiNotice, NoticeHeading, NoticeLook, NoticeRow,
};
use bae_gpui_components::GpuiS3KeyFields;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, Context, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowAppearance, WindowHandle,
};

use crate::{test_strings::english, FakeApp};

const ACCESS_KEY: &str = "AKIA4EXAMPLENEW";
const SECRET_KEY: &str = "abcdefghijkl";

struct KeyWindow {
    root: FocusHandle,
    fields: GpuiS3KeyFields,
    strings: Strings,
    theme: GpuiTheme,
    refused: bool,
}

impl Render for KeyWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let refusal = self.refused.then(|| {
            GpuiNotice::new(
                "s3-key-refusal",
                NoticeHeading::Titled {
                    title: "Could not use this key".into(),
                    advice: Some("Check the access key ID and secret access key.".into()),
                    listed: Vec::new(),
                },
                StatusTone::Danger,
                NoticeLook::Quiet(NoticeRow::default()),
            )
            .element(self.theme, &self.strings, cx)
        });
        let fields = self.fields.element(
            refusal,
            &self.strings,
            TextDirection::LeftToRight,
            self.theme,
            window,
            cx,
        );
        ViewWorkCounter::root(
            focus::window_root(div().p_4().w(px(400.)), &self.root).child(fields),
            cx,
        )
    }
}

struct Fixture {
    app: FakeApp,
    input: HarnessWindow,
    window: WindowHandle<KeyWindow>,
    counter: ViewWorkCounter,
}

impl Fixture {
    async fn open(access_key: &str, secret_key: &str) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let theme = GpuiTheme::resolve(
            GpuiAppearance {
                mode: GpuiAppearanceMode::Dark,
                accent: AccentChoice::Mint,
                tone: SurfaceTone::Midnight,
            },
            WindowAppearance::Dark,
        );
        let (access_key, secret_key) = (access_key.to_owned(), secret_key.to_owned());
        let (counter, opening) = app.cx.update(|cx| {
            let counter = ViewWorkCounter::install(cx);
            let opening = cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let root = cx.focus_handle();
                    let strings = english();
                    let fields =
                        GpuiS3KeyFields::new(access_key, secret_key, &strings, theme, window, cx);
                    for editor in [&fields.access_key, &fields.secret_key] {
                        editor.update(cx, |editor, _| editor.freeze_caret());
                    }
                    KeyWindow { root, fields, strings, theme, refused: false }
                })
            });
            (counter, opening)
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.visual.update(|window, _| window.activate_window());
        input.set_viewport();
        app.settle().unwrap();
        Self { app, input, window, counter }
    }

    fn input(&mut self, label: &'static str, action: impl FnOnce(&mut HarnessWindow)) {
        self.counter.take();
        action(&mut self.input);
        self.app.settle().unwrap();
        WorkBudget::discrete(label).check(&self.counter.take()).unwrap();
    }

    fn typed(&self) -> (String, String) {
        self.app.cx.read(|cx| {
            let fields = &self.window.read(cx).unwrap().fields;
            (
                fields.access_key.read(cx).text().to_owned(),
                fields.secret_key.read(cx).text().to_owned(),
            )
        })
    }

    fn refuse(&mut self) {
        self.counter.take();
        self.app
            .cx
            .update(|cx| {
                self.window.update(cx, |view, _, cx| {
                    view.refused = true;
                    cx.notify();
                })
            })
            .unwrap();
        self.app.settle().unwrap();
        WorkBudget::discrete("Show the refusal").check(&self.counter.take()).unwrap();
    }

    fn top(&mut self, id: &'static str) -> gpui::Pixels {
        self.input.visual.debug_bounds(id).expect("the element is drawn").origin.y
    }

    fn finish(mut self) {
        self.input.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}

#[gpui::test]
async fn empty_id_takes_the_keys_first(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("", "").await;
    fixture.input("Type into the access key ID", |window| window.type_text("A"));
    assert_eq!(fixture.typed(), ("A".into(), String::new()));
    fixture.finish();
}

#[gpui::test]
async fn secret_takes_the_keys_once_the_id_is_filled(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(ACCESS_KEY, "").await;
    fixture.input("Type into the secret access key", |window| window.type_text("s"));
    assert_eq!(fixture.typed(), (ACCESS_KEY.into(), "s".into()));
    fixture.finish();
}

#[gpui::test]
async fn tab_moves_between_the_two_fields(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("", "").await;
    fixture.input("Type the access key ID", |window| window.type_text("A"));
    fixture.input("Tab to the secret", |window| window.shortcut("tab"));
    fixture.input("Type the secret access key", |window| window.type_text("s"));
    fixture.input("Tab back to the ID", |window| window.shortcut("shift-tab"));
    fixture.input("Add to the access key ID", |window| window.type_text("B"));
    assert_eq!(fixture.typed(), ("AB".into(), "s".into()));
    fixture.finish();
}

#[gpui::test]
async fn refusal_stands_over_the_typed_key_and_keeps_the_focus_chosen(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(ACCESS_KEY, SECRET_KEY).await;
    fixture.input("Focus the access key ID", |window| window.click("s3-access-key-id"));
    let above_nothing = fixture.top("s3-access-key-id");
    fixture.refuse();
    assert_eq!(fixture.typed(), (ACCESS_KEY.into(), SECRET_KEY.into()));
    assert!(fixture.top("s3-access-key-id") > above_nothing, "the refusal stands over both fields");
    assert!(fixture.top("s3-access-key-id") < fixture.top("s3-secret-access-key"));
    fixture.input("Type after the refusal", |window| window.type_text("B"));
    let (access_key, secret_key) = fixture.typed();
    assert_ne!(access_key, ACCESS_KEY, "the field the person chose keeps the keys");
    assert_eq!(secret_key, SECRET_KEY);
    fixture.finish();
}

#[gpui::test]
async fn secret_is_never_read_out(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(ACCESS_KEY, SECRET_KEY).await;
    fixture.counter.take();
    fixture.input.activate_accessibility();
    fixture.app.settle().unwrap();
    WorkBudget::discrete("Activate accessibility")
        .allow_draws(1, "GPUI publishes the accessibility tree")
        .check(&fixture.counter.take())
        .unwrap();
    let tree = fixture.input.tree().to_string();
    assert!(tree.contains(ACCESS_KEY));
    assert!(!tree.contains(SECRET_KEY));
    assert!(tree.contains(&"•".repeat(SECRET_KEY.len())));
    fixture.finish();
}
