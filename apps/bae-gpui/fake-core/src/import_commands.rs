use std::{
    cell::RefCell,
    collections::VecDeque,
    rc::Rc,
    sync::{Arc, Weak},
};

use bae_gpui_bae_kit::{BridgeCatalogApplyStep, BridgeError, BridgePaneOutcome};
use bae_gpui_bae_kit_services::{CatalogApply, ImportAnswer, ImportCandidateHandle};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeAnswers, OwedAnswers, PullQueue};

/// The commands on candidates. Each command is recorded on the line, and answers once the test
/// hands it on: it succeeds unless the test gave another answer.
#[derive(Default)]
pub struct FakeImportCommands {
    line: OwedAnswers,
    /// What the next pane commands and picks answer.
    pub outcomes: RefCell<VecDeque<Result<BridgePaneOutcome, BridgeError>>>,
    /// What the next writes and lookups fail with.
    pub failures: RefCell<VecDeque<BridgeError>>,
    /// The text each document's read answers, by the document's file id.
    pub documents: RefCell<FakeAnswers<String, String>>,
    steps: RefCell<Weak<PullQueue<Option<BridgeCatalogApplyStep>>>>,
}

impl FakeImportCommands {
    pub fn new(line: OwedAnswers) -> Rc<Self> {
        Rc::new(Self { line, ..Self::default() })
    }

    /// Give the newest catalog apply's read its next step.
    pub fn owe_step(&self, step: Option<BridgeCatalogApplyStep>) {
        self.steps.borrow().upgrade().expect("a pick follows its step").owe(Ok(step));
    }

    fn call<V: 'static>(
        &self,
        name: &'static str,
        arguments: String,
        answer: Result<V, BridgeError>,
    ) -> ImportAnswer<V> {
        let line = self.line.clone();
        Box::pin(async move { line.call(name, &arguments, || answer).await })
    }

    fn outcome(&self, name: &'static str, arguments: String) -> ImportAnswer<BridgePaneOutcome> {
        let answer = self.outcomes.borrow_mut().pop_front().unwrap_or(Ok(BridgePaneOutcome::Done));
        self.call(name, arguments, answer)
    }

    fn write<V: 'static>(
        &self,
        name: &'static str,
        arguments: String,
        value: V,
    ) -> ImportAnswer<V> {
        let failure = self.failures.borrow_mut().pop_front();
        self.call(name, arguments, failure.map_or(Ok(value), Err))
    }

    /// A new apply's read, which first says the apply waits on nothing.
    fn catalog_apply(&self) -> CatalogApply {
        let source = PullQueue::new(&self.line, "subscribe_catalog_apply_step");
        source.owe(Ok(None));
        self.steps.replace(Arc::downgrade(&source));
        CatalogApply { apply: None, steps: PulledValues::map(source, std::convert::identity) }
    }

    pub fn candidates(self: &Rc<Self>) -> ImportCandidateHandle {
        let applies = self.clone();
        let select = self.clone();
        let run = self.clone();
        let edit = self.clone();
        let clear = self.clone();
        let document = self.clone();
        let rerun = self.clone();
        let release = self.clone();
        let candidate_covers = self.clone();
        let release_covers = self.clone();
        ImportCandidateHandle {
            catalog_apply: Box::new(move || applies.catalog_apply()),
            select_release: Box::new(move |key, link, _| {
                select.outcome("select_candidate_release", format!("{key:?}, {link:?}"))
            }),
            run: Box::new(move |key, command| {
                run.outcome("candidate_command", format!("{key:?}, {command:?}"))
            }),
            edit: Box::new(move |key, change| {
                edit.write("candidate_edit", format!("{key:?}, {change:?}"), ())
            }),
            clear_metadata: Box::new(move |key| {
                clear.write("clear_candidate_metadata", format!("{key:?}"), 0)
            }),
            read_document: Box::new(move |key, file| {
                let answer =
                    document.documents.borrow().get("read_candidate_document", &file).and_then(
                        |answers| crate::import_list::first_of(answers, "read_candidate_document"),
                    );
                document.call("read_candidate_document", format!("{key:?}, {file:?}"), answer)
            }),
            rerun_identify: Box::new(move |key| {
                rerun.line.record_infallible(&format!("rerun_identify_for_candidate({key:?})"));
            }),
            identify_release: Box::new(move |id, change| {
                release.write("identify_release", format!("{id:?}, {change:?}"), ())
            }),
            refresh_candidate_covers: Box::new(move |key| {
                candidate_covers.write("refresh_candidate_covers", format!("{key:?}"), ())
            }),
            refresh_release_covers: Box::new(move |id| {
                release_covers.write("refresh_release_covers", format!("{id:?}"), ())
            }),
        }
    }
}
