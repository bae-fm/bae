//! Albums' items, asked of Wikidata's API up to [`MOST_ITEMS`] in one
//! request.
//!
//! Each call waiting for an item waits for a rate-limit slot of its own. The
//! call whose slot opens first sends one request for the items waiting then,
//! its own line's first, and every call waiting for one of them takes its
//! answer from that request and gives up its place. When a sending call is
//! dropped, its items wait again, and a call still waiting for one asks for it
//! again.

use std::collections::HashMap;
use std::pin::pin;
use std::sync::Mutex;

use tokio::sync::Notify;

use super::*;
use crate::rate_limiter::{Admitted, CallPriority};

/// The most items `wbgetentities` takes in one request from a client with no
/// bot rights (<https://www.wikidata.org/w/api.php?action=help&modules=wbgetentities>).
const MOST_ITEMS: usize = 50;

/// What Wikidata said of one item: its entity document, or `None` for an item
/// it does not have.
type Said = Option<String>;

/// What a request came to for one item.
type Answer = Result<Said, WikidataError>;

/// The album items Wikidata has answered about, and those calls wait for now.
pub(super) struct Albums {
    /// Every answer kept, by the item asked for.
    kept: SessionCache<Said>,
    wanted: Mutex<Wanted>,
    /// Woken whenever a request takes items, answers them or gives them back.
    moved: Notify,
}

#[derive(Default)]
struct Wanted {
    /// The items calls wait for that have no answer yet.
    items: HashMap<String, Item>,
    /// The answers not yet taken, by the number of the call each is for.
    answers: HashMap<u64, Answer>,
    /// Numbers the calls in the order they arrive.
    calls: u64,
}

/// One item calls wait for: from the first call for it until a request
/// answers it, or until its last call leaves while no request carries it.
struct Item {
    /// The number of the call that began the wait.
    arrived: u64,
    /// Each call waiting for it, by the call's number.
    calls: Vec<(u64, CallClass)>,
    /// Whether a request in flight carries it.
    sent: bool,
}

/// Where one call stands.
enum Standing {
    /// No request carries its item.
    Waiting,
    /// A request in flight carries its item.
    Sent,
    Answered(Answer),
}

/// One call's wait for an item, until dropped.
struct Want<'a> {
    albums: &'a Albums,
    item: &'a str,
    call: u64,
}

/// The items one request carries. Dropped, the items it was given no answer
/// for wait again.
struct Batch<'a> {
    albums: &'a Albums,
    items: Vec<String>,
}

impl Albums {
    pub(super) fn new() -> Self {
        Self {
            kept: SessionCache::new("Wikidata album answers", PROVIDER_RESPONSE_CAPACITY),
            wanted: Mutex::default(),
            moved: Notify::new(),
        }
    }

    /// Nothing done under the lock panics on a state this module can make, so
    /// a poisoned lock says nothing about it, and the `Drop`s here take it.
    fn lock(&self) -> std::sync::MutexGuard<'_, Wanted> {
        self.wanted.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// A call for `item`: answered at once by a kept answer, and otherwise
    /// one of those waiting for the item.
    fn want<'a>(&'a self, item: &'a str, class: CallClass) -> Want<'a> {
        let mut wanted = self.lock();
        let call = wanted.calls;
        wanted.calls += 1;
        // Looked for under the lock an answer is kept under, so a call finds
        // the answer or the item it can wait for, never neither.
        match self.kept.get_cloned(item) {
            Some(said) => {
                wanted.answers.insert(call, Ok(said));
            }
            None => wanted
                .items
                .entry(item.to_string())
                .or_insert_with(|| Item { arrived: call, calls: Vec::new(), sent: false })
                .calls
                .push((call, class)),
        }
        Want { albums: self, item, call }
    }

    /// Take the items one request carries: up to [`MOST_ITEMS`] of those
    /// waiting, those of the first line first and of each line the earliest
    /// wanted. `priority` says which line a call is in now, and an item is in
    /// the first line any of its calls is in.
    fn take(&self, priority: impl Fn(CallClass) -> CallPriority) -> Batch<'_> {
        let mut wanted = self.lock();
        let mut waiting: Vec<(CallPriority, u64, String)> = wanted
            .items
            .iter()
            .filter(|(_, item)| !item.sent)
            .map(|(key, item)| {
                let first = item
                    .calls
                    .iter()
                    .map(|(_, class)| priority(*class))
                    .min()
                    .expect("a waiting item has a call waiting for it");
                (first, item.arrived, key.clone())
            })
            .collect();
        waiting.sort_unstable();
        let items: Vec<String> =
            waiting.into_iter().take(MOST_ITEMS).map(|(_, _, key)| key).collect();
        for key in &items {
            wanted.items.get_mut(key).expect("an item just listed is there").sent = true;
        }
        self.moved.notify_waiters();
        Batch { albums: self, items }
    }

    /// Pre-populate an item's answer with its entity document.
    #[cfg(any(test, feature = "test-utils"))]
    pub(super) fn seed(&self, item: &str, document: String) {
        self.kept.put(item, Some(document));
    }
}

impl Want<'_> {
    /// Where this call stands, taking its answer when it has one.
    fn standing(&self) -> Standing {
        let mut wanted = self.albums.lock();
        if let Some(answer) = wanted.answers.remove(&self.call) {
            return Standing::Answered(answer);
        }
        if wanted.items[self.item].sent {
            Standing::Sent
        } else {
            Standing::Waiting
        }
    }

    /// Whether this call has no answer and no request carries its item.
    fn is_waiting(&self) -> bool {
        let wanted = self.albums.lock();
        !wanted.answers.contains_key(&self.call) && !wanted.items[self.item].sent
    }
}

impl Batch<'_> {
    /// Give the calls waiting for each item what the request came to for it,
    /// and keep what Wikidata said. A failure is kept for no item.
    fn answer(mut self, answers: Vec<(String, Answer)>) {
        let mut wanted = self.albums.lock();
        for (key, answer) in answers {
            // Answered, the item is no longer this batch's to give back: a
            // later call for it starts it again.
            self.items.retain(|sent| *sent != key);
            if let Ok(said) = &answer {
                self.albums.kept.put(key.clone(), said.clone());
            }
            let item = wanted.items.remove(&key).expect("a sent item stays until it is answered");
            for (call, _) in item.calls {
                wanted.answers.insert(call, answer.clone());
            }
        }
        self.albums.moved.notify_waiters();
    }
}

impl Drop for Batch<'_> {
    fn drop(&mut self) {
        let mut wanted = self.albums.lock();
        for key in &self.items {
            let Some(item) = wanted.items.get_mut(key) else {
                warn!("Wikidata item {} left while a request carried it", key);
                continue;
            };
            if item.calls.is_empty() {
                wanted.items.remove(key);
            } else {
                item.sent = false;
            }
        }
        self.albums.moved.notify_waiters();
    }
}

impl Drop for Want<'_> {
    fn drop(&mut self) {
        let mut wanted = self.albums.lock();
        wanted.answers.remove(&self.call);
        let Some(item) = wanted.items.get_mut(self.item) else {
            return;
        };
        item.calls.retain(|(call, _)| *call != self.call);
        if item.calls.is_empty() && !item.sent {
            wanted.items.remove(self.item);
        }
    }
}

/// Whether `item` is an item's id, `Q` and its number. `wbgetentities` refuses
/// a whole request over one id it cannot read, so no other id joins one.
fn is_item_id(item: &str) -> bool {
    item.strip_prefix('Q').is_some_and(|number| {
        number.starts_with(|first: char| matches!(first, '1'..='9'))
            && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// What `wbgetentities` answers: the entities asked for, or an error.
#[derive(Deserialize)]
struct Reply {
    error: Option<ReplyError>,
    /// Each entity by the id asked for. A merged item's entity is the one it
    /// leads to, under that item's own `id`, and an item Wikidata does not
    /// have is marked `missing`.
    entities: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Deserialize)]
struct ReplyError {
    code: String,
    /// The id a `no-such-entity` error refuses the request over.
    id: Option<String>,
}

/// What a reply's `entities` say of `item`: the document of the one entity they
/// give for it, in the shape [`parse_entity`] reads. An entity it cannot read
/// is a failure, which is kept for no item.
fn item_answer(item: &str, entities: &mut HashMap<String, serde_json::Value>) -> Answer {
    let Some(entity) = entities.remove(item) else {
        return Err(WikidataError::Other(format!("Wikidata's answer says nothing of {item}")));
    };
    if entity.get("missing").is_some() {
        return Ok(None);
    }
    let Some(id) = entity.get("id").and_then(serde_json::Value::as_str).map(str::to_owned) else {
        return Err(WikidataError::Other(format!("Wikidata's entity for {item} has no id")));
    };
    let mut document = serde_json::Map::new();
    document.insert(id, entity);
    let document = serde_json::json!({ "entities": document }).to_string();
    parse_entity(&document)
        .map_err(|e| WikidataError::Other(format!("Failed to parse JSON: {}", e)))?;
    Ok(Some(document))
}

impl Wikidata {
    /// An album's item as an entity document: the item's claims under its own
    /// id, which for a merged item is the item it leads to.
    pub async fn fetch_entity(
        &self,
        item: &str,
        class: CallClass,
    ) -> Result<String, WikidataError> {
        if !is_item_id(item) {
            return Err(WikidataError::NotFound(item.to_string()));
        }
        // Not [`Self::retried`]: the request reports its own faults, once for
        // the items it carries.
        let clock = self.http.clock().as_ref();
        bae_util::retry::retry_with_backoff_if(clock, RETRY, ENTITY_FETCH, repeat, || {
            self.fetch_entity_once(item, class)
        })
        .await
    }

    async fn fetch_entity_once(
        &self,
        item: &str,
        class: CallClass,
    ) -> Result<String, WikidataError> {
        let want = self.albums.want(item, class);
        let said = loop {
            // Registered before the look, so a move after it is not missed.
            let mut moved = pin!(self.albums.moved.notified());
            moved.as_mut().enable();
            match want.standing() {
                Standing::Answered(answer) => break answer?,
                Standing::Sent => moved.await,
                Standing::Waiting => {
                    if let Some(admitted) = self.slot_for(&want, class).await {
                        self.send_waiting(admitted).await;
                    }
                }
            }
        };
        said.ok_or_else(|| WikidataError::NotFound(item.to_string()))
    }

    /// Wait for a rate-limit slot for as long as `want`'s item waits, keeping
    /// one place in the limiter's line: `None` once a request carries the item
    /// or has answered it, which gives the place up.
    async fn slot_for(&self, want: &Want<'_>, class: CallClass) -> Option<Admitted<'_>> {
        let mut slot = pin!(self.limiter.wait(class));
        loop {
            let mut moved = pin!(self.albums.moved.notified());
            moved.as_mut().enable();
            if !want.is_waiting() {
                return None;
            }
            tokio::select! {
                // A call whose item was taken gives up its place before it
                // looks at the slot.
                biased;
                _ = moved => {}
                admitted = &mut slot => return Some(admitted),
            }
        }
    }

    /// Spend an open slot on one request for the items waiting now.
    async fn send_waiting(&self, _admitted: Admitted<'_>) {
        let batch = self.albums.take(|class| self.limiter.priority_now(class));
        if batch.items.is_empty() {
            return;
        }
        let answers = match self.ask_items(&batch.items).await {
            Ok(answers) => answers,
            Err(error) => {
                if matches!(error, WikidataError::Request(_)) {
                    self.diagnostics.report_bug(ENTITY_FETCH, &error);
                }
                batch.items.iter().map(|item| (item.clone(), Err(error.clone()))).collect()
            }
        };
        batch.answer(answers);
    }

    /// One `wbgetentities` request for `items`: an answer for each, or for the
    /// one item alone that Wikidata refused the request over.
    async fn ask_items(&self, items: &[String]) -> Result<Vec<(String, Answer)>, WikidataError> {
        let ids = items.join("|");
        let request = self
            .http
            .get(&format!("{BASE_URL}/w/api.php"))
            .query(&[
                ("action", "wbgetentities"),
                ("ids", &ids),
                ("props", "claims"),
                ("format", "json"),
            ])
            .header("Accept", "application/json")
            .build()
            .map_err(WikidataError::from_reqwest)?;
        debug!("Wikidata API request for {}", ids);
        let response = self.send(request).await?;
        let body = wikidata_body(response.answer, response.told_wait)?;
        let reply: Reply = serde_json::from_str(&body)
            .map_err(|e| WikidataError::Other(format!("Failed to parse JSON: {}", e)))?;
        if let Some(error) = reply.error {
            let refused =
                error.id.filter(|id| error.code == "no-such-entity" && items.contains(id));
            if let Some(item) = refused {
                debug!("Wikidata refused a request over {}, which it does not have", item);
                let missing = WikidataError::NotFound(item.clone());
                return Ok(vec![(item, Err(missing))]);
            }
            warn!("Wikidata API error {} for {}", error.code, ids);
            return Err(WikidataError::Api { code: error.code, told_wait: response.told_wait });
        }
        let mut entities = reply
            .entities
            .ok_or_else(|| WikidataError::Other("Wikidata's answer names no entities".into()))?;
        Ok(items.iter().map(|item| (item.clone(), item_answer(item, &mut entities))).collect())
    }
}

#[cfg(test)]
#[path = "albums_tests.rs"]
mod tests;
