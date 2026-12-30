use super::*;
use crate::test_fixtures::raw_server;
use bae_util::test_host::FakeHost;
use coven::FixedClock;
use serde_json::json;
use std::sync::atomic::Ordering;

const API: &str = "/w/api.php";

/// A client on `host`, its requests spaced on a clock only the test moves.
fn spaced(host: &FakeHost) -> (Arc<Wikidata>, Arc<FixedClock>) {
    let clock = Arc::new(FixedClock::new(std::time::UNIX_EPOCH));
    let http = Http::for_test().serve("www.wikidata.org", host.base_url()).on_clock(clock.clone());
    (Arc::new(Wikidata::new(http, Diagnostics::noop())), clock)
}

/// A client on `host` with no spacing, its retry waits passing as armed.
fn unspaced(host: &FakeHost) -> Wikidata {
    Wikidata::for_test(Http::for_test().serve("www.wikidata.org", host.base_url()))
}

/// An answer about every item of `ids`, each stating its own id as the album's
/// Discogs master.
fn entities(ids: impl IntoIterator<Item = String>) -> String {
    let entities: serde_json::Map<String, serde_json::Value> = ids
        .into_iter()
        .map(|id| {
            let claims = json!({ "P1954": [{ "mainsnak": { "datavalue": { "value": id } } }] });
            (id.clone(), json!({ "type": "item", "id": id, "claims": claims }))
        })
        .collect();
    json!({ "entities": entities, "success": 1 }).to_string()
}

fn items(numbers: std::ops::RangeInclusive<u32>) -> Vec<String> {
    numbers.map(|number| format!("Q{number}")).collect()
}

/// The ids each request to the API asked for, in request order.
fn asked(host: &FakeHost) -> Vec<Vec<String>> {
    host.requests()
        .iter()
        .map(|target| {
            let url = reqwest::Url::parse(&format!("http://fixture.example{target}")).unwrap();
            let (_, ids) = url.query_pairs().find(|(key, _)| key == "ids").expect("ids are asked");
            ids.split('|').map(str::to_string).collect()
        })
        .collect()
}

type Asking = tokio::task::JoinHandle<Result<String, WikidataError>>;

fn ask(wikidata: &Arc<Wikidata>, item: &str, class: CallClass) -> Asking {
    let wikidata = wikidata.clone();
    let item = item.to_string();
    bae_util::test_spawn::task(async move { wikidata.fetch_entity(&item, class).await })
}

/// The first slot of an idle limiter is free: spent, every later call waits.
async fn spend_the_free_slot(wikidata: &Wikidata) {
    drop(wikidata.limiter.wait(CallClass::REQUESTED).await);
}

async fn queued(wikidata: &Wikidata, priority: CallPriority, count: usize) -> Vec<u64> {
    wikidata.limiter.queued_tickets_reaching(priority, count).await
}

async fn discogs_master_of(asking: Asking) -> String {
    let document = asking.await.unwrap().expect("the item is answered");
    let entity = parse_entity(&document).unwrap();
    entity.claims["P1954"][0].clone()
}

#[tokio::test]
async fn items_waiting_together_go_in_one_request() {
    let host = FakeHost::start().await;
    host.route(API, 200, entities(items(1..=3)));
    let (wikidata, clock) = spaced(&host);
    spend_the_free_slot(&wikidata).await;
    let mut asking = Vec::new();
    for (waiting, item) in items(1..=3).iter().enumerate() {
        asking.push(ask(&wikidata, item, CallClass::REQUESTED));
        queued(&wikidata, CallPriority::Requested, waiting + 1).await;
    }

    clock.advance(REQUEST_INTERVAL);

    for (asking, item) in asking.into_iter().zip(items(1..=3)) {
        assert_eq!(discogs_master_of(asking).await, item);
    }
    assert_eq!(asked(&host), [items(1..=3)]);
}

/// Calls for one item wait for one answer, the calls of a request in flight
/// among them, and an item answered is asked for no more.
#[tokio::test]
async fn an_item_is_asked_for_once() {
    let host = FakeHost::start().await;
    host.route(API, 200, entities(items(1..=1)));
    host.hold(API);
    let wikidata = Arc::new(unspaced(&host));
    let first = ask(&wikidata, "Q1", CallClass::REQUESTED);
    host.wait_for_request(API, 1).await;
    let second = ask(&wikidata, "Q1", CallClass::AWAITED);

    host.release();

    assert_eq!(discogs_master_of(first).await, "Q1");
    assert_eq!(discogs_master_of(second).await, "Q1");
    assert_eq!(discogs_master_of(ask(&wikidata, "Q1", CallClass::REQUESTED)).await, "Q1");
    assert_eq!(asked(&host), [items(1..=1)]);
}

#[tokio::test]
async fn an_awaited_item_goes_before_background_ones_past_fifty() {
    let host = FakeHost::start().await;
    host.route(API, 200, entities(items(1..=61)));
    let (wikidata, clock) = spaced(&host);
    spend_the_free_slot(&wikidata).await;
    let mut asking = Vec::new();
    let mut places = Vec::new();
    for (waiting, item) in items(1..=60).iter().enumerate() {
        asking.push(ask(&wikidata, item, CallClass::BACKGROUND));
        places = queued(&wikidata, CallPriority::Background, waiting + 1).await;
    }
    asking.push(ask(&wikidata, "Q61", CallClass::AWAITED));
    queued(&wikidata, CallPriority::Awaited, 1).await;

    clock.advance(REQUEST_INTERVAL);
    host.wait_for_request(API, 1).await;
    let first: Vec<String> = std::iter::once("Q61".to_string()).chain(items(1..=49)).collect();
    assert_eq!(asked(&host), std::slice::from_ref(&first));

    // The fifty answered leave the queue before the next slot opens.
    let later = asking.split_off(49);
    for asking in asking {
        discogs_master_of(asking).await;
    }
    // The eleven left over keep their places.
    assert_eq!(wikidata.limiter.queued_tickets(CallPriority::Background), places[49..]);
    clock.advance(REQUEST_INTERVAL);
    for asking in later {
        discogs_master_of(asking).await;
    }
    assert_eq!(asked(&host), [first, items(50..=60)]);
}

/// The call whose slot opened sent the request; dropped, the others' items are
/// asked for again and its own is not.
#[tokio::test]
async fn a_cancelled_sender_leaves_the_other_items_answered() {
    let host = FakeHost::start().await;
    host.route(API, 200, entities(items(1..=3)));
    host.hold(API);
    let (wikidata, clock) = spaced(&host);
    spend_the_free_slot(&wikidata).await;
    let mut asking = Vec::new();
    for (waiting, item) in items(1..=3).iter().enumerate() {
        asking.push(ask(&wikidata, item, CallClass::REQUESTED));
        queued(&wikidata, CallPriority::Requested, waiting + 1).await;
    }
    clock.advance(REQUEST_INTERVAL);
    host.wait_for_request(API, 1).await;

    let sender = asking.remove(0);
    sender.abort();
    host.wait_for_abandoned(API, 1).await;
    queued(&wikidata, CallPriority::Requested, 2).await;
    host.release();
    clock.advance(REQUEST_INTERVAL);

    for (asking, item) in asking.into_iter().zip(items(2..=3)) {
        assert_eq!(discogs_master_of(asking).await, item);
    }
    assert_eq!(asked(&host), [items(1..=3), items(2..=3)]);
}

#[tokio::test]
async fn a_cancelled_item_not_yet_sent_leaves_the_request() {
    let host = FakeHost::start().await;
    host.route(API, 200, entities(items(1..=3)));
    let (wikidata, clock) = spaced(&host);
    spend_the_free_slot(&wikidata).await;
    let mut asking = Vec::new();
    for (waiting, item) in items(1..=3).iter().enumerate() {
        asking.push(ask(&wikidata, item, CallClass::REQUESTED));
        queued(&wikidata, CallPriority::Requested, waiting + 1).await;
    }
    let cancelled = asking.remove(1);
    cancelled.abort();
    assert!(cancelled.await.unwrap_err().is_cancelled());

    clock.advance(REQUEST_INTERVAL);

    for asking in asking {
        discogs_master_of(asking).await;
    }
    assert_eq!(asked(&host), [["Q1", "Q3"]]);
}

/// An API error arrives under an HTTP success. A passing one is retried after
/// the wait the response asked for.
#[tokio::test]
async fn a_passing_api_error_is_retried() {
    let error = json!({ "error": { "code": "maxlag", "info": "Waiting" } }).to_string();
    let (url, requests, _) = raw_server(vec![
        format!(
            "HTTP/1.1 200 OK\r\nRetry-After: 5\r\nContent-Length: {}\r\n\r\n{error}",
            error.len()
        ),
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}",
            entities(items(1..=1)).len(),
            entities(items(1..=1))
        ),
    ])
    .await;
    let clock =
        Arc::new(coven::PollingClock::new(Arc::new(FixedClock::new(std::time::UNIX_EPOCH))));
    let wikidata = Wikidata::for_test(
        Http::for_test().serve("www.wikidata.org", &url).on_clock(clock.clone()),
    );

    wikidata.fetch_entity("Q1", CallClass::REQUESTED).await.expect("the retry is answered");

    assert_eq!(requests.load(Ordering::SeqCst), 2);
    assert_eq!(clock.waited(), [Duration::from_secs(5)]);
}

/// A failed request fails each item it carried and is kept for none: each is
/// asked for again.
#[tokio::test]
async fn an_api_error_fails_each_item_and_is_kept_for_none() {
    let host = FakeHost::start().await;
    host.route(API, 200, json!({ "error": { "code": "badvalue" } }).to_string());
    let (wikidata, clock) = spaced(&host);
    spend_the_free_slot(&wikidata).await;
    let first = ask(&wikidata, "Q1", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 1).await;
    let second = ask(&wikidata, "Q2", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 2).await;
    clock.advance(REQUEST_INTERVAL);

    for asking in [first, second] {
        let error = asking.await.unwrap().unwrap_err();
        assert!(matches!(&error, WikidataError::Api { code, .. } if code == "badvalue"), "{error}");
    }

    host.reroute(API, 200, entities(items(1..=2)));
    let again = ask(&wikidata, "Q1", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 1).await;
    clock.advance(REQUEST_INTERVAL);
    assert_eq!(discogs_master_of(again).await, "Q1");
    assert_eq!(host.requests().len(), 2);
}

/// Wikidata refuses a whole request over an id past its last item. That item
/// is missing, and the others are asked for again.
#[tokio::test]
async fn an_id_wikidata_refuses_fails_alone() {
    let host = FakeHost::start().await;
    let refusal = json!({ "error": { "code": "no-such-entity", "id": "Q999999999999" } });
    host.route("Q999999999999", 200, refusal.to_string());
    host.route(API, 200, entities(items(1..=2)));
    let (wikidata, clock) = spaced(&host);
    spend_the_free_slot(&wikidata).await;
    let first = ask(&wikidata, "Q1", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 1).await;
    let refused = ask(&wikidata, "Q999999999999", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 2).await;
    let second = ask(&wikidata, "Q2", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 3).await;

    clock.advance(REQUEST_INTERVAL);
    let refused = refused.await.unwrap().unwrap_err();
    assert!(matches!(refused, WikidataError::NotFound(_)), "{refused}");
    queued(&wikidata, CallPriority::Requested, 2).await;
    clock.advance(REQUEST_INTERVAL);

    assert_eq!(discogs_master_of(first).await, "Q1");
    assert_eq!(discogs_master_of(second).await, "Q2");
    assert_eq!(asked(&host)[1], ["Q1", "Q2"]);

    // The refusal is kept as the answer of no item.
    let again = ask(&wikidata, "Q999999999999", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 1).await;
    clock.advance(REQUEST_INTERVAL);
    again.await.unwrap().unwrap_err();
    assert_eq!(asked(&host)[2], ["Q999999999999"]);
}

macro_rules! no_item_ids {
    ($($test:ident: $id:literal,)*) => {$(
        #[test]
        fn $test() {
            assert!(!is_item_id($id));
        }
    )*};
}

no_item_ids! {
    an_empty_string_is_no_item_id: "",
    a_q_alone_is_no_item_id: "Q",
    item_zero_is_no_item_id: "Q0",
    a_number_led_by_zero_is_no_item_id: "Q042",
    a_property_id_is_no_item_id: "P18",
    a_small_q_is_no_item_id: "q42",
    two_ids_are_no_item_id: "Q42|Q43",
    a_word_after_q_is_no_item_id: "Qfoo",
}

#[tokio::test]
async fn an_id_that_is_no_item_id_is_missing_without_asking() {
    let host = FakeHost::start().await;
    let wikidata = unspaced(&host);

    let error = wikidata.fetch_entity("Qfoo", CallClass::REQUESTED).await.unwrap_err();

    assert!(matches!(error, WikidataError::NotFound(_)), "{error}");
    assert_eq!(host.requests(), Vec::<String>::new());
}

/// The answer Wikidata gives for a missing item and for one merged into
/// another, which it gives under the id asked for.
#[tokio::test]
async fn a_missing_item_and_a_merged_one_are_answered_beside_others() {
    let host = FakeHost::start().await;
    let answer = json!({ "entities": {
        "Q6": { "id": "Q6", "missing": "" },
        "Q900": {
            "redirects": { "from": "Q900", "to": "Q96" },
            "type": "item", "id": "Q96", "claims": {}
        }
    }, "success": 1 });
    host.route(API, 200, answer.to_string());
    let (wikidata, clock) = spaced(&host);
    spend_the_free_slot(&wikidata).await;
    let missing = ask(&wikidata, "Q6", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 1).await;
    let merged = ask(&wikidata, "Q900", CallClass::REQUESTED);
    queued(&wikidata, CallPriority::Requested, 2).await;

    clock.advance(REQUEST_INTERVAL);

    let missing = missing.await.unwrap().unwrap_err();
    assert!(matches!(missing, WikidataError::NotFound(_)), "{missing}");
    let merged = parse_entity(&merged.await.unwrap().unwrap()).unwrap();
    assert_eq!(merged.item, "Q96");
    assert_eq!(host.requests().len(), 1);
}

/// An album's answer has no sitelinks, so it answers no person: reading the
/// same item as a person's asks for it, sitelinks and all.
#[tokio::test]
async fn a_person_read_after_the_album_read_has_their_wikipedia_pages() {
    let host = FakeHost::start().await;
    host.route(API, 200, entities(items(42..=42)));
    let person = json!({ "entities": { "Q42": {
        "claims": {},
        "sitelinks": { "enwiki": { "title": "Test Person" } }
    } } });
    host.route("/wiki/Special:EntityData/Q42.json", 200, person.to_string());
    let wikidata = unspaced(&host);

    wikidata.fetch_entity("Q42", CallClass::REQUESTED).await.unwrap();
    let person = wikidata.fetch_person("Q42", CallClass::REQUESTED).await.unwrap();

    assert_eq!(
        person.wikipedia_pages,
        BTreeMap::from([("en".to_string(), "Test Person".to_string())])
    );
    assert_eq!(host.requests().len(), 2);
}
