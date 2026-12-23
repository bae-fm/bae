//! The identifier band's presses, fields and answers, and what a screen reader reads of it.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeBarcodeStep, BridgeCatalogCandidate, BridgeCatalogStep, BridgeChipLook, BridgeChipState,
    BridgeChipTrailing, BridgeDiscIdRow, BridgeDiscIdStep, BridgeIdentifyRun, BridgeIsrcStep,
    BridgeLookupChoiceEdit, BridgeLookupState, BridgeSearchStep, BridgeSignalValueRow,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_release_editing::{GpuiIdentifierBand, IdentifierBandActions, IdentifierBandWindow};
use bae_gpui_work_budgets::run_answer;
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, TestAppContext, Window,
};

use super::bare_run;
use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::english,
};

type Edits = Rc<RefCell<Vec<BridgeLookupChoiceEdit>>>;

struct BandFixture {
    band: Entity<GpuiIdentifierBand>,
    stack: Entity<Presentations>,
    /// The window's root focus, which the stack finds its popovers' controls under.
    root: FocusHandle,
}

impl Render for BandFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .size_full()
                .track_focus(&self.root)
                .child(div().w(px(600.)).child(self.band.clone()))
                .child(self.stack.clone()),
            cx,
        )
    }
}

async fn open(run: BridgeIdentifyRun) -> (ComponentWindow<BandFixture>, Edits) {
    let edits = Edits::default();
    let sent = edits.clone();
    let window = ComponentWindow::open(move |window, cx| {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::STANDARD), cx);
        let strings = cx.new(|_| english());
        let root = cx.focus_handle();
        let stack = cx.new(|cx| {
            Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
        });
        let actions = IdentifierBandActions {
            edit: Rc::new(move |edit, _, _| sent.borrow_mut().push(edit)),
            retry_failed: Rc::new(|_, _| {}),
        };
        let parts = IdentifierBandWindow { theme, strings, stack: stack.clone() };
        let band = cx.new(|cx| GpuiIdentifierBand::new(run, actions, parts, window, cx));
        BandFixture { band, stack, root }
    })
    .await;
    (window, edits)
}

fn chip(look: BridgeChipLook, trailing: BridgeChipTrailing) -> BridgeChipState {
    BridgeChipState { look, trailing }
}

fn isrcs(chip: BridgeChipState) -> BridgeIsrcStep {
    let codes: Vec<_> = (1..=11).map(|number| format!("XX00000000{number:02}")).collect();
    BridgeIsrcStep::Read {
        shown: codes[0].clone(),
        more_count: 10,
        isrcs: codes,
        lookup: BridgeLookupState::LookingUp,
        chip,
    }
}

/// A Disc ID, two barcodes, the ISRCs still asked about, and two catalog numbers that no
/// release confirms.
fn stated_run() -> BridgeIdentifyRun {
    let barcode = |value: &str| BridgeSignalValueRow {
        value: value.into(),
        excluded: false,
        chip: chip(BridgeChipLook::On, BridgeChipTrailing::Nothing),
    };
    BridgeIdentifyRun {
        disc_id: BridgeDiscIdStep::Read {
            discs: vec![BridgeDiscIdRow {
                disc_id: "v8n2Kq1Z".into(),
                lookup: BridgeLookupState::NoMatch,
                chip: chip(BridgeChipLook::On, BridgeChipTrailing::Nothing),
            }],
        },
        barcode: BridgeBarcodeStep::Rows {
            rows: vec![barcode("0412345678901"), barcode("0412345678902")],
        },
        catalog: BridgeCatalogStep::Numbers {
            rows: Vec::new(),
            candidates: ["HR-1042", "HR-1042-2"]
                .map(|value| BridgeCatalogCandidate { value: value.into() })
                .to_vec(),
            candidate_count: 2,
        },
        isrc: isrcs(chip(BridgeChipLook::On, BridgeChipTrailing::Searching)),
        ..bare_run()
    }
}

#[gpui::test]
async fn a_press_on_a_chip_sends_one_edit_with_that_identifier(_cx: &mut TestAppContext) {
    let (mut window, edits) = open(stated_run()).await;

    window.input("Press a barcode chip", |input| input.click("identifier-barcode-0412345678902"));

    let toggle = BridgeLookupChoiceEdit::ToggleBarcode { code: "0412345678902".into() };
    assert_eq!(edits.take(), [toggle]);

    window.input("List the catalog numbers", |input| input.click("identifier-candidates"));
    window.input("Press a catalog number", |input| input.click("identifier-candidate-HR-1042"));

    let choose = BridgeLookupChoiceEdit::ChooseCatalog { number: "HR-1042".into() };
    assert_eq!(edits.take(), [choose]);
    window.finish();
}

#[gpui::test]
async fn leaving_a_changed_title_field_searches_by_the_new_words(_cx: &mut TestAppContext) {
    let run = BridgeIdentifyRun {
        search: BridgeSearchStep::Searched {
            album: "Low Tide Hours".into(),
            artist: "Mara Quill".into(),
            chip: chip(BridgeChipLook::Found, BridgeChipTrailing::Nothing),
        },
        ..bare_run()
    };
    let (mut window, edits) = open(run).await;
    window.input("Focus the artist", |input| input.click("identifier-title-artist"));
    window.input("Leave the artist unchanged", |input| input.click("identifier-title-album"));
    assert_eq!(edits.take(), []);

    window.input("Focus the artist again", |input| input.click("identifier-title-artist"));
    window.input("Select the artist", |input| input.shortcut("ctrl-a"));
    window.input("Type an artist", |input| input.type_text("J"));
    window.input("Leave the artist changed", |input| input.click("identifier-title-album"));

    let search =
        BridgeLookupChoiceEdit::SearchBy { album: "Low Tide Hours".into(), artist: "J".into() };
    assert_eq!(edits.take(), [search]);
    window.finish();
}

#[gpui::test]
async fn an_answer_for_one_chip_draws_the_band_once_and_changes_that_chip(
    _cx: &mut TestAppContext,
) {
    // The ISRC chip ends the band, so no chip moves as its width changes.
    let last = || BridgeIdentifyRun { catalog: BridgeCatalogStep::NoneFound, ..stated_run() };
    let (mut window, _) = open(last()).await;
    let before = window.input.painted_texts();
    let answered = BridgeIdentifyRun {
        isrc: isrcs(chip(BridgeChipLook::Found, BridgeChipTrailing::Nothing)),
        ..last()
    };

    let handle = window.window;
    let work = window.app.counted(run_answer("Answer the ISRCs"), |app| {
        app.cx
            .update(|cx| {
                handle.update(cx, |fixture, window, cx| {
                    fixture.band.update(cx, |band, cx| band.show(answered, window, cx));
                })
            })
            .unwrap();
    });

    let band = std::any::type_name::<GpuiIdentifierBand>();
    let renders: usize =
        work.values().filter_map(|window| window.renders.get(band)).flat_map(|r| r.values()).sum();
    assert_eq!(renders, 1);
    let mut expected = before;
    expected.retain(|(words, _)| words != "Searching…");
    assert_eq!(window.input.painted_texts(), expected);
    window.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_each_chip_and_each_code(_cx: &mut TestAppContext) {
    let (mut window, _) = open(stated_run()).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let read = |window: &mut ComponentWindow<BandFixture>| {
        window
            .input
            .read_in_order()
            .into_iter()
            .filter_map(|node| {
                let role = node["aria"]["role"].as_str()?.to_owned();
                let label = node["aria"]["label"].as_str()?.to_owned();
                Some((role, label))
            })
            .collect::<Vec<_>>()
    };
    let named = |role: &str, label: &str| (role.to_owned(), label.to_owned());

    let chips = read(&mut window);
    let expected = [
        named("Button", "Disc ID, v8n2Kq1Z"),
        named("Button", "Barcode, 0412345678901"),
        named("Button", "Barcode, 0412345678902"),
        named("Group", "ISRC"),
        named("Label", "ISRC"),
        named("Label", "XX0000000001"),
        named("Button", "+10"),
        named("Button", "+2 more"),
    ];
    let at = chips.iter().position(|node| *node == expected[0]).expect("the band is read");
    assert_eq!(&chips[at..at + expected.len()], expected, "{chips:#?}");

    window.input.click_accessible("Button", "+10", "identifier-isrc-more");
    window.app.settle().unwrap();

    let open = read(&mut window);
    for number in 1..=11 {
        let code = named("Label", &format!("XX00000000{number:02}"));
        assert!(open.contains(&code), "{code:?} is not read: {open:#?}");
    }
    window.input.shortcut("escape");
    window.app.settle().unwrap();
    let tree = window.input.tree();
    let focused = tree["gpui_focus"].as_str().expect("a control has the keys");
    assert_eq!(tree["nodes"][focused]["aria"]["label"], "+10");
    window.finish();
}
