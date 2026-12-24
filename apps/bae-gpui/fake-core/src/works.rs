use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::{
    BridgeError, BridgeTrackRow, BridgeWorkReleaseSummary, BridgeWorkSections, BridgeWorkSummary,
};
use bae_gpui_bae_kit_services::{
    KeyedDetailDelivery, KeyedDetailQuery, WorkPageReads, WorkPageValue,
};

use crate::pull_queue::detail_values;
use crate::{OwedAnswers, PullQueue, RecordedCall};

#[derive(Clone)]
enum WorkFixtures {
    Driven,
    Pages(Option<Arc<[WorkPageValue]>>),
}

type WorkQueue<V> = PullQueue<KeyedDetailDelivery<String, V>>;

struct WorkFeed<V> {
    reads: Mutex<Vec<Weak<WorkQueue<V>>>>,
    next_failure: Arc<Mutex<Option<BridgeError>>>,
}

impl<V: Clone + Send + 'static> WorkFeed<V> {
    fn new() -> Self {
        Self { reads: Mutex::default(), next_failure: Arc::default() }
    }

    fn subscribe(
        &self,
        line: &OwedAnswers,
        name: &'static str,
        id: String,
        fixture: impl Fn(&str) -> Result<Option<KeyedDetailDelivery<String, V>>, BridgeError> + 'static,
    ) -> Result<KeyedDetailQuery<String, V>, BridgeError> {
        let read = PullQueue::new(line, name);
        let control = read.clone();
        let line = line.clone();
        let awaiting = Arc::new(Mutex::new(None));
        let target = awaiting.clone();
        let failure = self.next_failure.clone();
        let set_id = Box::new(move |id: String| {
            line.record(&RecordedCall::new(&format!("{name}.set_id"), &id))?;
            let value = fixture(&id)?;
            target.lock().unwrap().replace(id);
            control.expect_answer();
            if let Some(error) = failure.lock().unwrap().take() {
                control.owe(Err(error));
            } else if let Some(answer) = value {
                control.owe(Ok(answer));
            }
            Ok(())
        });
        set_id(id)?;
        self.reads.lock().unwrap().push(Arc::downgrade(&read));
        Ok(KeyedDetailQuery { set_id, values: detail_values(read, awaiting) })
    }

    fn owe(&self, answer: Result<KeyedDetailDelivery<String, V>, BridgeError>) {
        self.reads.lock().unwrap().retain(|weak| {
            let Some(read) = weak.upgrade() else { return false };
            read.owe(answer.clone());
            true
        });
    }

    fn answer(&self, id: &str, value: Option<V>) {
        self.owe(Ok(KeyedDetailDelivery { id: Some(id.into()), value }));
    }
}

/// Fixtures for the five work subscriptions. A driven feed also lets a test
/// deliver a response for the previous request after the reader retargets.
pub struct FakeWorkReads {
    line: OwedAnswers,
    fixtures: WorkFixtures,
    head: WorkFeed<BridgeWorkSummary>,
    parts: WorkFeed<Vec<BridgeWorkSummary>>,
    releases: WorkFeed<Vec<BridgeWorkReleaseSummary>>,
    tracks: WorkFeed<Vec<BridgeTrackRow>>,
    sections: WorkFeed<BridgeWorkSections>,
}

impl FakeWorkReads {
    pub fn new(line: OwedAnswers) -> Self {
        Self {
            line,
            fixtures: WorkFixtures::Driven,
            head: WorkFeed::new(),
            parts: WorkFeed::new(),
            releases: WorkFeed::new(),
            tracks: WorkFeed::new(),
            sections: WorkFeed::new(),
        }
    }

    pub(crate) fn with_pages(line: OwedAnswers, pages: Option<Arc<[WorkPageValue]>>) -> Self {
        Self { fixtures: WorkFixtures::Pages(pages), ..Self::new(line) }
    }

    pub fn answer(&self, id: &str) {
        self.answer_except_tracks(id);
        self.answer_tracks(id, Some(Vec::new()));
    }

    pub fn answer_except_tracks(&self, id: &str) {
        self.head.answer(
            id,
            Some(BridgeWorkSummary {
                work_id: id.into(),
                title: format!("Title of {id}"),
                composer_names: Some("Composer Name".into()),
                representative_cover: None,
            }),
        );
        self.parts.answer(id, Some(Vec::new()));
        self.releases.answer(id, Some(Vec::new()));
        self.sections.answer(
            id,
            Some(BridgeWorkSections { child_work_count: 0, release_count: 0, track_count: 0 }),
        );
    }

    pub fn answer_tracks(&self, id: &str, tracks: Option<Vec<BridgeTrackRow>>) {
        self.tracks.answer(id, tracks);
    }

    /// The next head read asked answers with `error` in place of its work.
    pub fn fail_next_head(&self, error: BridgeError) {
        *self.head.next_failure.lock().unwrap() = Some(error);
    }

    pub fn fail_parts(&self, error: BridgeError) {
        self.parts.owe(Err(error));
    }

    fn fixture<V>(
        &self,
        name: &'static str,
        select: impl Fn(&WorkPageValue) -> V + 'static,
    ) -> impl Fn(&str) -> Result<Option<KeyedDetailDelivery<String, V>>, BridgeError> + 'static
    {
        let fixtures = self.fixtures.clone();
        move |id| match &fixtures {
            WorkFixtures::Driven => Ok(None),
            WorkFixtures::Pages(Some(pages)) => Ok(Some(KeyedDetailDelivery {
                id: Some(id.into()),
                value: pages.iter().find(|page| page.work.work_id == id).map(&select),
            })),
            WorkFixtures::Pages(None) => {
                Err(BridgeError::internal(format!("The test supplied no answer for {name}({id})")))
            }
        }
    }
}

macro_rules! subscribe {
    ($field:ident, $fn:ident, $value:ty, $select:ident) => {
        fn $fn(&self, id: String) -> Result<KeyedDetailQuery<String, $value>, BridgeError> {
            let name = stringify!($fn);
            self.$field.subscribe(
                &self.line,
                name,
                id,
                self.fixture(name, |page| page.$select.clone()),
            )
        }
    };
}

impl WorkPageReads for FakeWorkReads {
    subscribe!(head, subscribe_work_head, BridgeWorkSummary, work);
    subscribe!(parts, subscribe_work_parts, Vec<BridgeWorkSummary>, parts);
    subscribe!(releases, subscribe_work_releases, Vec<BridgeWorkReleaseSummary>, releases);
    subscribe!(tracks, subscribe_work_tracks, Vec<BridgeTrackRow>, tracks);
    subscribe!(sections, subscribe_work_sections, BridgeWorkSections, sections);
}
