use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{
    BridgeError, BridgeLackedWork, BridgeTrackRow, BridgeWorkReleaseSummary, BridgeWorkSections,
    BridgeWorkSummary,
};
use bae_gpui_bae_kit_services::{KeyedDetailQuery, WorkPageReads, WorkPageValue};

use crate::{
    albums::{keyed_detail, keyed_title},
    FakeAnswers, FakeDetailAnswers, OwedAnswers,
};

#[derive(Clone)]
enum WorkFixtures {
    Driven,
    Pages(Option<Arc<[WorkPageValue]>>),
}

type WorkFeed<V> = FakeDetailAnswers<String, V>;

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
    /// The page of each work the library lacks.
    lacked: Arc<FakeAnswers<String, Option<BridgeLackedWork>>>,
    /// The error that the next head read asked answers with.
    next_head_failure: Arc<Mutex<Option<BridgeError>>>,
}

impl FakeWorkReads {
    pub fn new(line: OwedAnswers) -> Self {
        Self {
            line,
            fixtures: WorkFixtures::Driven,
            head: WorkFeed::default(),
            parts: WorkFeed::default(),
            releases: WorkFeed::default(),
            tracks: WorkFeed::default(),
            sections: WorkFeed::default(),
            lacked: Arc::default(),
            next_head_failure: Arc::default(),
        }
    }

    /// `pages` of the library's works and `lacked` of the works it lacks.
    pub(crate) fn with_pages(
        line: OwedAnswers,
        pages: Option<Arc<[WorkPageValue]>>,
        lacked: Arc<FakeAnswers<String, Option<BridgeLackedWork>>>,
    ) -> Self {
        Self { fixtures: WorkFixtures::Pages(pages), lacked, ..Self::new(line) }
    }

    pub fn answer(&self, id: &str) {
        self.answer_except_tracks(id);
        self.answer_tracks(id, Some(Vec::new()));
    }

    pub fn answer_except_tracks(&self, id: &str) {
        self.head.answer(
            id.into(),
            Some(BridgeWorkSummary {
                work_id: id.into(),
                title: format!("Title of {id}"),
                composer_names: Some("Composer Name".into()),
                representative_cover: None,
            }),
        );
        self.parts.answer(id.into(), Some(Vec::new()));
        self.releases.answer(id.into(), Some(Vec::new()));
        self.sections.answer(
            id.into(),
            Some(BridgeWorkSections { child_work_count: 0, release_count: 0, track_count: 0 }),
        );
    }

    pub fn answer_tracks(&self, id: &str, tracks: Option<Vec<BridgeTrackRow>>) {
        self.tracks.answer(id.into(), tracks);
    }

    /// The next head read asked answers with `error` in place of its work.
    pub fn fail_next_head(&self, error: BridgeError) {
        *self.next_head_failure.lock().unwrap() = Some(error);
    }

    pub fn fail_parts(&self, error: BridgeError) {
        self.parts.fail(error);
    }

    /// What the pages say the work `id` answers the read `name` with: nothing in a driven
    /// feed.
    fn fixture<V>(
        &self,
        name: &'static str,
        select: impl Fn(&WorkPageValue) -> V + 'static,
    ) -> impl Fn(&String) -> Result<Option<Option<V>>, BridgeError> + 'static {
        let fixtures = self.fixtures.clone();
        move |id| match &fixtures {
            WorkFixtures::Driven => Ok(None),
            WorkFixtures::Pages(Some(pages)) => {
                Ok(Some(pages.iter().find(|page| page.work.work_id == *id).map(&select)))
            }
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
            let fixture = self.fixture(name, |page| page.$select.clone());
            self.$field.open_answering(&self.line, name, id, move |id| Ok(fixture(id)?.map(Ok)))
        }
    };
}

impl WorkPageReads for FakeWorkReads {
    fn subscribe_work_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgeWorkSummary>, BridgeError> {
        let name = "subscribe_work_head";
        let fixture = self.fixture(name, |page| page.work.clone());
        let failure = self.next_head_failure.clone();
        self.head.open_answering(&self.line, name, id, move |id| {
            let known = fixture(id)?;
            Ok(match failure.lock().unwrap().take() {
                Some(error) => Some(Err(error)),
                None => known.map(Ok),
            })
        })
    }

    subscribe!(parts, subscribe_work_parts, Vec<BridgeWorkSummary>, parts);
    subscribe!(releases, subscribe_work_releases, Vec<BridgeWorkReleaseSummary>, releases);
    subscribe!(tracks, subscribe_work_tracks, Vec<BridgeTrackRow>, tracks);
    subscribe!(sections, subscribe_work_sections, BridgeWorkSections, sections);

    fn lacked_work(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgeLackedWork>, BridgeError> {
        keyed_detail(&self.line, "subscribe_lacked_work", id, self.lacked.clone())
    }

    fn lacked_work_title(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, String>, BridgeError> {
        let pages = self.lacked.clone();
        keyed_title(&self.line, "subscribe_lacked_work_title", id, pages, |page| page.title)
    }
}
