//! The app hands core its language at launch and again when the system's changes; a failure is
//! shown, not dropped.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    strings::{LocalePreferences, Strings},
    BridgeError,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::sort_language::SortLanguage;
use gpui::{AppContext, Entity, TestAppContext};

use crate::test_strings::strings_in;

/// What the app tells core, in order, and what it shows of core's refusals. Each write takes the
/// next answer the test gives it.
struct Core {
    told: Rc<RefCell<Vec<String>>>,
    shown: Rc<RefCell<Vec<BridgeError>>>,
    answers: async_channel::Sender<Result<(), BridgeError>>,
    strings: Entity<Strings>,
    sort_language: SortLanguage,
}

impl Core {
    /// The app shown in `language`, once the library's open told core `told`.
    fn new(language: &str, told: &str, cx: &mut TestAppContext) -> Self {
        let strings = cx.new(|_| strings_in(language));
        let (answers, answered) = async_channel::unbounded();
        let calls = Rc::new(RefCell::new(Vec::new()));
        let shown = Rc::new(RefCell::new(Vec::new()));
        let record = calls.clone();
        let show = shown.clone();
        let sort_language = SortLanguage::new(
            move |tag| {
                let (record, answered) = (record.clone(), answered.clone());
                async move {
                    record.borrow_mut().push(tag);
                    answered.recv().await.expect("the test answers each write")
                }
            },
            strings.clone(),
            told.into(),
            UnansweredCount::default(),
            move |error, _| show.borrow_mut().push(error.clone()),
        );
        Self { told: calls, shown, answers, strings, sort_language }
    }

    fn change_to(&self, preferred: &[&str], cx: &mut TestAppContext) {
        let preferences = LocalePreferences {
            languages: preferred.iter().map(|language| (*language).into()).collect(),
            ..Default::default()
        };
        self.strings.update(cx, |strings, cx| strings.refresh(preferences.resolve(), cx));
    }

    fn apply(&mut self, cx: &mut TestAppContext) {
        cx.update(|cx| self.sort_language.apply(cx));
        cx.run_until_parked();
    }

    fn answer(&self, answer: Result<(), BridgeError>, cx: &mut TestAppContext) {
        self.answers.try_send(answer).expect("the app takes answers");
        cx.run_until_parked();
    }
}

#[gpui::test]
fn the_first_preferred_language_is_told_at_launch_and_after_a_change(cx: &mut TestAppContext) {
    let mut core = Core::new("sv-SE", "en", cx);
    core.apply(cx);
    core.answer(Ok(()), cx);
    core.apply(cx);
    core.change_to(&["ru-RU", "en"], cx);
    core.apply(cx);
    core.answer(Ok(()), cx);
    assert_eq!(*core.told.borrow(), ["sv-SE", "ru-RU"]);
}

#[gpui::test]
fn no_preferred_language_is_the_root_order(cx: &mut TestAppContext) {
    let mut core = Core::new("sv", "en", cx);
    core.change_to(&[], cx);
    core.apply(cx);
    core.answer(Ok(()), cx);
    assert_eq!(*core.told.borrow(), ["und"]);
}

#[gpui::test]
fn a_refusal_is_shown_and_the_same_language_can_be_written_again(cx: &mut TestAppContext) {
    let mut core = Core::new("sv", "en", cx);
    let refusal = BridgeError::internal("Core refused the language");
    core.apply(cx);
    core.answer(Err(refusal.clone()), cx);
    assert_eq!(*core.shown.borrow(), [refusal]);
    core.apply(cx);
    core.answer(Ok(()), cx);
    assert_eq!(*core.told.borrow(), ["sv", "sv"]);
}

#[gpui::test]
fn one_write_is_under_way_at_a_time_and_a_closed_library_makes_no_queued_one(
    cx: &mut TestAppContext,
) {
    let mut core = Core::new("sv", "en", cx);
    core.apply(cx);
    core.change_to(&["ru"], cx);
    core.apply(cx);
    assert_eq!(*core.told.borrow(), ["sv"]);
    core.answer(Ok(()), cx);
    assert_eq!(*core.told.borrow(), ["sv", "ru"]);
    core.change_to(&["es"], cx);
    core.apply(cx);
    let written = core.sort_language.close().expect("a write is under way");
    core.answers.try_send(Ok(())).expect("the app takes answers");
    cx.run_until_parked();
    drop(written);
    assert_eq!(*core.told.borrow(), ["sv", "ru"]);
}
