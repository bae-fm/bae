use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{
    KeyedDetailDelivery, KeyedDetailQuery, PeopleLists, PeopleWindow, PersonEditorReads,
    PersonReads, PersonSources, PersonWrites, WorkPageReads, WorkPageValue,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::pull_queue::detail_values;
use crate::{FakeWorkReads, OwedAnswers, PullQueue, RecordedCall};

/// The answers a fixture supplies for each request, in delivery order.
#[derive(Clone)]
pub struct FakeAnswers<K, V>(Vec<(K, Vec<Result<V, BridgeError>>)>);

impl<K, V> Default for FakeAnswers<K, V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<K: PartialEq + std::fmt::Debug, V: Clone> FakeAnswers<K, V> {
    pub(super) fn entries_mut(&mut self) -> &mut [(K, Vec<Result<V, BridgeError>>)] {
        &mut self.0
    }

    pub fn set(&mut self, key: K, answers: Vec<Result<V, BridgeError>>) {
        if let Some((_, previous)) = self.0.iter_mut().find(|(given, _)| given == &key) {
            *previous = answers;
        } else {
            self.0.push((key, answers));
        }
    }

    pub(super) fn get(
        &self,
        name: &str,
        key: &K,
    ) -> Result<Vec<Result<V, BridgeError>>, BridgeError> {
        self.0
            .iter()
            .find(|(given, _)| given == key)
            .map(|(_, answers)| answers.clone())
            .ok_or_else(|| {
                BridgeError::internal(format!("The test supplied no answer for {name}({key:?})"))
            })
    }
}

#[derive(Default)]
pub struct FakePersonEditor {
    pub text: FakeAnswers<BridgePersonEditTextRequest, Option<BridgePersonEditText>>,
    pub pictures: FakeAnswers<String, BridgePersonPictures>,
    pub picture: FakeAnswers<(String, String), Option<BridgePersonPicture>>,
    pub kept: FakeAnswers<(String, String), bool>,
    pub preview: FakeAnswers<(String, String), Option<BridgeMergePreview>>,
    pub menus: FakeAnswers<(String, Option<String>), BridgePersonSourceMenus>,
    pub source_pictures: FakeAnswers<String, BridgePersonSourcePictures>,
    pub picture_bytes: FakeAnswers<String, Vec<u8>>,
    pub catalog_search: FakeAnswers<(BridgeLookupCatalog, String), BridgeCatalogSearchState>,
    pub catalog_people: FakeAnswers<String, BridgeCatalogPeopleState>,
    pub edit: FakeAnswers<String, BridgePersonHead>,
    pub keep_picture: FakeAnswers<(String, Vec<u8>), String>,
    pub set_main_picture: FakeAnswers<(String, String), ()>,
    pub remove_picture: FakeAnswers<(String, String), ()>,
    pub link_record: FakeAnswers<(String, BridgeLookupCatalog, String), BridgePersonHead>,
    pub keep_source_picture: FakeAnswers<(String, String), String>,
    pub merge: FakeAnswers<(String, String, String), BridgePersonHead>,
}

#[derive(Default)]
pub struct FakePeopleFixtures {
    pub head: FakeAnswers<String, Option<BridgePersonHead>>,
    pub sections: FakeAnswers<(String, u64), BridgePersonSections>,
    pub shown_text: FakeAnswers<(String, String), BridgePersonShownText>,
    pub windows: FakeAnswers<(String, u64, u64), BridgePeopleListView>,
    pub counts: FakeAnswers<String, BridgePeopleListCount>,
    pub works: Option<Arc<[WorkPageValue]>>,
    pub editor: FakePersonEditor,
}

type DetailQueue<K, V> = PullQueue<KeyedDetailDelivery<K, V>>;
type HeadQueue = DetailQueue<String, BridgePersonHead>;

#[derive(Default)]
struct PersonHeads {
    changed: HashMap<String, BridgePersonHead>,
    reads: Vec<(String, Weak<HeadQueue>)>,
}

impl PersonHeads {
    fn point(
        &mut self,
        person_id: &String,
        read: &Arc<HeadQueue>,
        fixture: &FakeAnswers<String, Option<BridgePersonHead>>,
    ) -> Result<(), BridgeError> {
        let answers = match self.changed.get(person_id) {
            Some(head) => vec![Ok(Some(head.clone()))],
            None => fixture.get("subscribe_person_head", person_id)?,
        };
        owe_details(read, person_id, answers);
        let weak = Arc::downgrade(read);
        self.reads.retain(|(_, prior)| prior.strong_count() > 0 && !prior.ptr_eq(&weak));
        self.reads.push((person_id.clone(), weak));
        Ok(())
    }

    fn publish(&mut self, person_id: String, head: BridgePersonHead) {
        self.reads.retain(|(request, weak)| {
            let Some(read) = weak.upgrade() else { return false };
            if *request == person_id {
                read.owe(Ok(KeyedDetailDelivery {
                    id: Some(person_id.clone()),
                    value: Some(head.clone()),
                }));
            }
            true
        });
        self.changed.insert(person_id, head);
    }
}

/// The live reads a fixture can answer again, by what each asked.
struct LiveReads<K, V>(Mutex<Vec<(K, Weak<PullQueue<V>>)>>);

impl<K, V> Default for LiveReads<K, V> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<K: PartialEq, V: Clone> LiveReads<K, V> {
    fn follow(&self, key: K, read: &Arc<PullQueue<V>>) {
        let mut reads = self.0.lock().unwrap();
        reads.retain(|(_, read)| read.strong_count() > 0);
        reads.push((key, Arc::downgrade(read)));
    }

    fn owe(&self, key: &K, answer: V) {
        for (asked, read) in self.0.lock().unwrap().iter() {
            if asked == key {
                if let Some(read) = read.upgrade() {
                    read.owe(Ok(answer.clone()));
                }
            }
        }
    }
}

pub struct FakePeople {
    line: OwedAnswers,
    pictures: LiveReads<String, BridgePersonPictures>,
    kept: LiveReads<(String, String), bool>,
    fixtures: Arc<FakePeopleFixtures>,
    works: FakeWorkReads,
    heads: Arc<Mutex<PersonHeads>>,
    edits: Mutex<Vec<BridgePersonEdit>>,
}

impl FakePeople {
    pub fn new(line: OwedAnswers, fixtures: Arc<FakePeopleFixtures>) -> Self {
        let works = FakeWorkReads::with_pages(line.clone(), fixtures.works.clone());
        Self {
            line,
            pictures: LiveReads::default(),
            kept: LiveReads::default(),
            fixtures,
            works,
            heads: Arc::default(),
            edits: Mutex::default(),
        }
    }

    /// Answer the live reads of the person's kept pictures again, as a write that changed them
    /// does.
    pub fn answer_pictures(&self, person_id: &str, pictures: BridgePersonPictures) {
        self.pictures.owe(&person_id.to_owned(), pictures);
    }

    /// Answer the live reads of whether the library keeps the source picture at `url` again.
    pub fn answer_kept(&self, person_id: &str, url: &str, kept: bool) {
        self.kept.owe(&(person_id.to_owned(), url.to_owned()), kept);
    }

    pub fn edits(&self) -> Vec<BridgePersonEdit> {
        self.edits.lock().unwrap().clone()
    }

    fn read<K: PartialEq + std::fmt::Debug, V: Clone + Send + 'static>(
        &self,
        name: &str,
        key: K,
        fixture: &FakeAnswers<K, V>,
    ) -> Result<Arc<PulledValues<V>>, BridgeError> {
        let read = self.queue(name, &key, fixture)?;
        Ok(PulledValues::map(read, std::convert::identity))
    }

    /// The buffer of one live read, owing the fixture's answers for `key`.
    fn queue<K: PartialEq + std::fmt::Debug, V: Clone + Send + 'static>(
        &self,
        name: &str,
        key: &K,
        fixture: &FakeAnswers<K, V>,
    ) -> Result<Arc<PullQueue<V>>, BridgeError> {
        let request = RecordedCall::new(name, &format!("{key:?}"));
        let answers = match fixture.get(name, key) {
            Ok(answers) => answers,
            Err(error) => {
                self.line.record(&request)?;
                return Err(error);
            }
        };
        let read = PullQueue::subscribe(&self.line, request, true);
        for answer in answers {
            read.owe(answer);
        }
        Ok(read)
    }

    fn detail<
        K: Clone + PartialEq + std::fmt::Debug + Send + 'static,
        V: Clone + Send + 'static,
    >(
        &self,
        name: &'static str,
        key: K,
        answer: impl Fn(&K, &Arc<DetailQueue<K, V>>) -> Result<(), BridgeError> + 'static,
    ) -> Result<KeyedDetailQuery<K, V>, BridgeError> {
        let read = PullQueue::new(&self.line, name);
        let controlled = read.clone();
        let line = self.line.clone();
        let awaiting = Arc::new(Mutex::new(None));
        let target = awaiting.clone();
        let set_id = Box::new(move |key: K| {
            line.record(&RecordedCall::new(&format!("{name}.set_id"), &format!("{key:?}")))?;
            target.lock().unwrap().replace(key.clone());
            controlled.expect_answer();
            answer(&key, &controlled)
        });
        set_id(key)?;
        Ok(KeyedDetailQuery { set_id, values: detail_values(read, awaiting) })
    }
}

fn owe_details<K: Clone, V>(
    read: &DetailQueue<K, V>,
    id: &K,
    answers: Vec<Result<Option<V>, BridgeError>>,
) {
    for answer in answers {
        read.owe(answer.map(|value| KeyedDetailDelivery { id: Some(id.clone()), value }));
    }
}

impl PeopleLists for FakePeople {
    fn people_window(
        &self,
        list: BridgePeopleList,
        first: u64,
        last: u64,
    ) -> Result<PeopleWindow, BridgeError> {
        let name = "subscribe_people_list_view";
        let key = format!("{list:?}");
        let request = RecordedCall::new(name, &format!("{key}, {first}, {last}"));
        let answers = match self.fixtures.windows.get(name, &(key.clone(), first, last)) {
            Ok(answers) => answers,
            Err(error) => {
                self.line.record(&request)?;
                return Err(error);
            }
        };
        let read = PullQueue::subscribe(&self.line, request, true);
        for answer in answers {
            read.owe(answer);
        }
        let line = self.line.clone();
        let fixtures = self.fixtures.clone();
        let visible = read.clone();
        let set_visible = Box::new(move |first, last| {
            let name = "people_list_view.set_visible";
            let range = (key.clone(), first, last);
            let request = RecordedCall::new(name, &format!("{range:?}"));
            if line.record(&request).is_ok() {
                match fixtures.windows.get(name, &range) {
                    Ok(answers) => {
                        for answer in answers {
                            visible.owe(answer);
                        }
                    }
                    Err(error) => visible.owe(Err(error)),
                }
            }
        });
        Ok(PeopleWindow { set_visible, values: PulledValues::map(read, std::convert::identity) })
    }

    fn people_count(
        &self,
        list: BridgePeopleList,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        self.read("subscribe_people_list_count", format!("{list:?}"), &self.fixtures.counts)
    }
}

impl PersonReads for FakePeople {
    fn person_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePersonHead>, BridgeError> {
        let heads = self.heads.clone();
        let fixtures = self.fixtures.clone();
        self.detail("subscribe_person_head", id, move |id, read| {
            heads.lock().unwrap().point(id, read, &fixtures.head)
        })
    }

    fn person_sections(
        &self,
        id: String,
        tiles_per_row: u64,
    ) -> Result<Arc<PulledValues<BridgePersonSections>>, BridgeError> {
        self.read("subscribe_person_sections", (id, tiles_per_row), &self.fixtures.sections)
    }

    fn person_shown_text(
        &self,
        id: String,
        language: String,
    ) -> Result<Arc<PulledValues<BridgePersonShownText>>, BridgeError> {
        self.read("subscribe_person_shown_text", (id, language), &self.fixtures.shown_text)
    }
}

impl PersonEditorReads for FakePeople {
    fn person_edit_text(
        &self,
        request: BridgePersonEditTextRequest,
    ) -> Result<KeyedDetailQuery<BridgePersonEditTextRequest, BridgePersonEditText>, BridgeError>
    {
        let fixtures = self.fixtures.clone();
        let name = "subscribe_person_edit_text";
        self.detail(name, request, move |request, read| {
            let answers = fixtures.editor.text.get(name, request)?;
            owe_details(read, request, answers);
            Ok(())
        })
    }

    fn person_pictures(
        &self,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonPictures>>, BridgeError> {
        let name = "subscribe_person_pictures";
        let read = self.queue(name, &person_id, &self.fixtures.editor.pictures)?;
        self.pictures.follow(person_id, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }

    fn person_picture(
        &self,
        person_id: String,
        picture_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgePersonPicture>>>, BridgeError> {
        self.read(
            "subscribe_person_picture",
            (person_id, picture_id),
            &self.fixtures.editor.picture,
        )
    }

    fn source_picture_kept(
        &self,
        person_id: String,
        url: String,
    ) -> Result<Arc<PulledValues<bool>>, BridgeError> {
        let name = "subscribe_source_picture_kept";
        let key = (person_id, url);
        let read = self.queue(name, &key, &self.fixtures.editor.kept)?;
        self.kept.follow(key, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }

    fn merge_preview(
        &self,
        person_id: String,
        other_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeMergePreview>>>, BridgeError> {
        self.read("subscribe_merge_preview", (person_id, other_id), &self.fixtures.editor.preview)
    }
}

impl PersonSources for FakePeople {
    async fn source_menus(
        self: Arc<Self>,
        person_id: String,
        language: Option<String>,
    ) -> Result<Arc<PulledValues<BridgePersonSourceMenus>>, BridgeError> {
        let key = (person_id, language);
        let call = "subscribe_source_menus";
        self.line
            .call(call, &format!("{key:?}"), || self.read(call, key, &self.fixtures.editor.menus))
            .await
    }

    async fn source_pictures(
        self: Arc<Self>,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonSourcePictures>>, BridgeError> {
        let key = person_id;
        let call = "subscribe_source_pictures";
        self.line
            .call(call, &format!("{key:?}"), || {
                self.read(call, key, &self.fixtures.editor.source_pictures)
            })
            .await
    }

    async fn catalog_artist_search(
        self: Arc<Self>,
        catalog: BridgeLookupCatalog,
        name: String,
    ) -> Result<Arc<PulledValues<BridgeCatalogSearchState>>, BridgeError> {
        let key = (catalog, name);
        let call = "subscribe_catalog_artist_search";
        self.line
            .call(call, &format!("{key:?}"), || {
                self.read(call, key, &self.fixtures.editor.catalog_search)
            })
            .await
    }

    async fn catalog_people(
        self: Arc<Self>,
        name: String,
    ) -> Result<Arc<PulledValues<BridgeCatalogPeopleState>>, BridgeError> {
        let key = name;
        let call = "subscribe_catalog_people";
        self.line
            .call(call, &format!("{key:?}"), || {
                self.read(call, key, &self.fixtures.editor.catalog_people)
            })
            .await
    }

    async fn picture_bytes(self: Arc<Self>, url: String) -> Result<Vec<u8>, BridgeError> {
        self.line
            .image("source_picture_bytes", &url, || {
                single_answer(&self.fixtures.editor.picture_bytes, "source_picture_bytes", &url)
            })
            .await
    }
}

impl PersonWrites for FakePeople {
    async fn edit_person(
        self: Arc<Self>,
        person_id: String,
        edit: BridgePersonEdit,
    ) -> Result<(), BridgeError> {
        let key = person_id;
        let call = "edit_person";
        self.line
            .call(call, &format!("{key:?}"), || {
                self.edits.lock().unwrap().push(edit);
                let head = single_answer(&self.fixtures.editor.edit, call, &key)?;
                self.heads.lock().unwrap().publish(key, head);
                Ok(())
            })
            .await
    }

    async fn keep_person_picture(
        self: Arc<Self>,
        person_id: String,
        bytes: Vec<u8>,
    ) -> Result<String, BridgeError> {
        let key = (person_id, bytes);
        let call = "keep_person_picture";
        self.line
            .call(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.keep_picture, call, &key)
            })
            .await
    }

    async fn set_main_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> Result<(), BridgeError> {
        let key = (person_id, picture_id);
        let call = "set_main_person_picture";
        self.line
            .call(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.set_main_picture, call, &key)
            })
            .await
    }

    async fn remove_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> Result<(), BridgeError> {
        let key = (person_id, picture_id);
        let call = "remove_person_picture";
        self.line
            .call(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.remove_picture, call, &key)
            })
            .await
    }

    async fn link_person_catalog_record(
        self: Arc<Self>,
        person_id: String,
        catalog: BridgeLookupCatalog,
        record_id: String,
    ) -> Result<(), BridgeError> {
        let key = (person_id, catalog, record_id);
        let call = "link_person_catalog_record";
        self.line
            .call(call, &format!("{key:?}"), || {
                let head = single_answer(&self.fixtures.editor.link_record, call, &key)?;
                self.heads.lock().unwrap().publish(key.0, head);
                Ok(())
            })
            .await
    }

    async fn keep_person_source_picture(
        self: Arc<Self>,
        person_id: String,
        url: String,
    ) -> Result<String, BridgeError> {
        let key = (person_id, url);
        let call = "keep_person_source_picture";
        self.line
            .call(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.keep_source_picture, call, &key)
            })
            .await
    }

    async fn merge_people(
        self: Arc<Self>,
        person_id: String,
        other_id: String,
        kept: BridgeKeptName,
    ) -> Result<(), BridgeError> {
        let key = (person_id, other_id, format!("{kept:?}"));
        let call = "merge_people";
        self.line
            .call(call, &format!("{key:?}"), || {
                let head = single_answer(&self.fixtures.editor.merge, call, &key)?;
                self.heads.lock().unwrap().publish(key.0, head);
                Ok(())
            })
            .await
    }
}

fn single_answer<K: PartialEq + std::fmt::Debug, V: Clone>(
    fixture: &FakeAnswers<K, V>,
    name: &str,
    key: &K,
) -> Result<V, BridgeError> {
    let answers = fixture.get(name, key)?;
    let [answer] = answers.as_slice() else {
        return Err(BridgeError::internal(format!(
            "The test must supply one answer for {name}({key:?})"
        )));
    };
    answer.clone()
}

impl WorkPageReads for FakePeople {
    fn subscribe_work_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgeWorkSummary>, BridgeError> {
        self.works.subscribe_work_head(id)
    }

    fn subscribe_work_parts(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgeWorkSummary>>, BridgeError> {
        self.works.subscribe_work_parts(id)
    }

    fn subscribe_work_releases(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgeWorkReleaseSummary>>, BridgeError> {
        self.works.subscribe_work_releases(id)
    }

    fn subscribe_work_tracks(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgeTrackRow>>, BridgeError> {
        self.works.subscribe_work_tracks(id)
    }

    fn subscribe_work_sections(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgeWorkSections>, BridgeError> {
        self.works.subscribe_work_sections(id)
    }
}
