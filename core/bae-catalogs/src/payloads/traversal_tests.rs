use super::*;
use crate::source_release::UnfetchedDocument;
use crate::test_documents::{linked_discogs_master, linked_discogs_release, linked_release_group};
use bae_util::test_channels::HANG_GUARD;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A local server answering MusicBrainz and Discogs requests by path, the
/// fakes whose requests reach it, and the providers asking them.
struct ProviderServer {
    requests: Arc<Mutex<HashMap<String, usize>>>,
    task: tokio::task::JoinHandle<()>,
    fakes: crate::fake_catalogs::FakeCatalogs,
    providers: crate::providers::Providers,
}

impl ProviderServer {
    /// Answers are keyed by request path, a MusicBrainz URL lookup's by
    /// `url:` and the resource it asks about, and a Wikidata request's by
    /// `wikidata:` and the ids it asks for. A lookup asking about several
    /// resources is answered as MusicBrainz answers it, from each one's own
    /// answer: the documents of those answered 200, and every one answered
    /// 404 left out. Anything else is answered 599.
    async fn start(answers: HashMap<String, (u16, String)>) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(HashMap::new()));
        let recorded = requests.clone();
        let task = bae_util::test_spawn::task(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0; 4096];
                let length = stream.read(&mut buffer).await.unwrap();
                let request = std::str::from_utf8(&buffer[..length]).unwrap();
                let path = request.split_whitespace().nth(1).unwrap();
                let url = reqwest::Url::parse(&format!("http://fixture.example{path}")).unwrap();
                let resources: Vec<String> = url
                    .query_pairs()
                    .filter(|(key, _)| key == "resource")
                    .map(|(_, resource)| format!("url:{resource}"))
                    .collect();
                let key = if url.path() == "/w/api.php" {
                    let (_, ids) = url.query_pairs().find(|(key, _)| key == "ids").unwrap();
                    format!("wikidata:{ids}")
                } else if url.path() == "/ws/2/url" {
                    let mut named = resources.clone();
                    named.sort();
                    named.join(" ")
                } else {
                    url.path().to_owned()
                };
                *recorded.lock().unwrap().entry(key.clone()).or_insert(0) += 1;
                let unexpected = || (599, format!("Unexpected provider request: {key}"));
                let (status, body) = match resources.as_slice() {
                    [_, _, ..] => {
                        several_resources(&answers, &resources).unwrap_or_else(unexpected)
                    }
                    _ => answers.get(&key).cloned().unwrap_or_else(unexpected),
                };
                let response = format!("HTTP/1.1 {status} Response\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });
        let http = bae_util::http::Http::for_test()
            .serve("musicbrainz.org", &origin)
            .serve("api.discogs.com", &origin)
            .serve("www.wikidata.org", &origin);
        let fakes = crate::fake_catalogs::FakeCatalogs::over(http);
        Self { requests, task, providers: fakes.providers(), fakes }
    }

    fn requests(&self) -> HashMap<String, usize> {
        self.requests.lock().unwrap().clone()
    }
}

/// MusicBrainz's answer about several `resources`, from each one's own
/// answer, or `None` when one has none. One answered with neither a document
/// nor a 404 answers the whole request so.
fn several_resources(
    answers: &HashMap<String, (u16, String)>,
    resources: &[String],
) -> Option<(u16, String)> {
    let mut urls = Vec::new();
    for resource in resources {
        match answers.get(resource)? {
            (200, body) => {
                let mut document: serde_json::Value = serde_json::from_str(body).unwrap();
                document["resource"] = resource.trim_start_matches("url:").into();
                urls.push(document);
            }
            (404, _) => {}
            failed => return Some(failed.clone()),
        }
    }
    Some((
        200,
        serde_json::json!({"url-count": urls.len(), "url-offset": 0, "urls": urls}).to_string(),
    ))
}

impl Drop for ProviderServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn release_json(id: &str, group: Option<&str>, urls: &[&str]) -> String {
    serde_json::json!({
        "id": id, "title": "Album Title",
        "release-group": group.map(|id| serde_json::json!({"id":id})),
        "relations": urls.iter().map(|url| serde_json::json!({"url":{"resource":url}})).collect::<Vec<_>>(),
        "cover-art-archive":{"front":false,"darkened":false}
    }).to_string()
}

#[tokio::test]
async fn failed_canonical_group_is_not_requested_again_through_another_alias() {
    // A 400 is neither cached nor retried by the provider, so its HTTP count
    // measures traversal's own duplicate-request protection.
    let server = ProviderServer::start(HashMap::from([(
        "/ws/2/release-group/shared-group".into(),
        (400, "Rejected group request".into()),
    )]))
    .await;
    server.fakes.seed_discogs_release(
        "910001",
        serde_json::json!({"id":910001,"title":"Album Title","master_id":910002}).to_string(),
    );
    server.fakes.seed_discogs_master("910002", serde_json::json!({"id":910002}).to_string());
    server.fakes.seed_discogs_page_lookup(&[
        (DiscogsPage::Release("910001".into()), Some("mb-release")),
        (DiscogsPage::Master("910002".into()), Some("shared-group")),
    ]);
    server.fakes.seed_musicbrainz_release(
        "mb-release",
        release_json("mb-release", Some("shared-group"), &[]),
    );
    let discogs = server.fakes.discogs_client("fixture-token");
    let payloads = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "910001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(server.requests(), HashMap::from([("/ws/2/release-group/shared-group".into(), 1)]));
    assert_eq!(
        stored_keys(&payloads),
        vec![
            (PayloadSource::DiscogsMaster, "910002".into()),
            (PayloadSource::MusicBrainz, "mb-release".into()),
            (PayloadSource::MusicBrainzDiscogsXref, "910001".into()),
        ]
    );
}

/// A MusicBrainz release linking a Discogs release as itself, its group
/// linking that release's master, and each Discogs page's MusicBrainz URL
/// lookup leading back — every answer by the path it is asked on.
fn linked_pair_answers() -> HashMap<String, (u16, String)> {
    let release = release_json(
        "cycle-release",
        Some("cycle-group"),
        &["https://www.discogs.com/release/920001", "https://www.discogs.com/release/920001"],
    );
    let group = serde_json::json!({"id":"cycle-group", "relations":[
        {"url":{"resource":"https://www.discogs.com/master/920002"}},
        {"url":{"resource":"https://www.discogs.com/master/920002"}}
    ]})
    .to_string();
    HashMap::from([
        ("/ws/2/release/cycle-release".into(), (200, release)),
        ("/ws/2/release-group/cycle-group".into(), (200, group)),
        ("/releases/920001".into(), (200, serde_json::json!({"id":920001,"title":"Album Title","master_id":920002}).to_string())),
        ("/masters/920002".into(), (200, serde_json::json!({"id":920002,"title":"Album Title"}).to_string())),
        ("url:https://www.discogs.com/release/920001".into(), (200, serde_json::json!({"relations":[
            {"type":"discogs","target-type":"release","release":{"id":"cycle-release"}}
        ]}).to_string())),
        ("url:https://www.discogs.com/master/920002".into(), (200, serde_json::json!({"relations":[
            {"type":"discogs","target-type":"release_group","release_group":{"id":"cycle-group"}}
        ]}).to_string())),
    ])
}

/// The one MusicBrainz request asking about both Discogs addresses of
/// [`linked_pair_answers`], as [`ProviderServer`] records it.
const BOTH_ADDRESSES: &str =
    "url:https://www.discogs.com/master/920002 url:https://www.discogs.com/release/920001";

#[tokio::test]
async fn cyclic_release_and_album_links_fetch_each_document_once() {
    let server = ProviderServer::start(linked_pair_answers()).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let selected = LookupRef::new(LookupCatalog::MusicBrainz, "cycle-release");
    let payloads = tokio::time::timeout(
        HANG_GUARD,
        server.providers.fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        ),
    )
    .await
    .unwrap()
    .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/ws/2/release/cycle-release".into(), 1),
            ("/ws/2/release-group/cycle-group".into(), 1),
            ("/releases/920001".into(), 1),
            ("/masters/920002".into(), 1),
        ]),
        "a MusicBrainz release's read asks nothing by Discogs address"
    );
    let mut fetched = HashMap::from([(
        (PayloadSource::MusicBrainz, selected.key().to_string()),
        payloads.anchor.clone(),
    )]);
    for document in &payloads.supporting {
        assert!(
            fetched
                .insert(
                    (document.source, document.source_release_id.clone()),
                    document.json.clone()
                )
                .is_none(),
            "each fetched key occurs once"
        );
    }
    assert_eq!(fetched.len(), 4);
}

/// Reading a MusicBrainz release completely fetches the documents of the
/// Discogs release it names as itself, so reading that release completely
/// afterwards asks only about its Discogs addresses: the rest is answered by
/// the providers' response caches.
#[tokio::test]
async fn a_linked_release_is_read_from_what_fetching_its_namer_fetched() {
    let server = ProviderServer::start(linked_pair_answers()).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let namer = LookupRef::new(LookupCatalog::MusicBrainz, "cycle-release");
    server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &namer,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    let asked = server.requests();

    let named = LookupRef::new(LookupCatalog::Discogs, "920001");
    let twin = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &named,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    let mut with_addresses = asked;
    with_addresses.insert(BOTH_ADDRESSES.into(), 1);
    assert_eq!(server.requests(), with_addresses, "the twin's read asks by its addresses alone");
    assert!(twin.unfetched.is_empty(), "and it reads every document it names");
}

/// The supporting documents a read stored, by source and key.
fn stored_keys(payloads: &ReleasePayloads) -> Vec<DocumentKey> {
    let mut keys: Vec<DocumentKey> = payloads
        .supporting
        .iter()
        .map(|document| (document.source, document.source_release_id.clone()))
        .collect();
    keys.sort_by(|left, right| (left.0.as_str(), &left.1).cmp(&(right.0.as_str(), &right.1)));
    keys
}

/// Discogs release 920001, read in full from a server answering `answers`.
async fn discogs_920001_read_in_full(answers: HashMap<String, (u16, String)>) -> SourceRelease {
    let server = ProviderServer::start(answers).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "920001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap()
        .extract()
        .unwrap()
}

/// A Discogs release states a link to the MusicBrainz release linking its
/// page.
#[tokio::test]
async fn a_discogs_release_states_the_release_linking_its_page() {
    let linked = discogs_920001_read_in_full(linked_pair_answers()).await;

    assert_eq!(
        linked.links(),
        vec![MetadataRef::new(Catalog::MusicBrainz, "cycle-release").unwrap()]
    );
}

/// Where no release links a Discogs release's page and its master's page is
/// linked, it states no link and keeps the release group and what the group's
/// Wikidata item names.
#[tokio::test]
async fn a_discogs_release_whose_master_alone_is_linked_keeps_the_group() {
    let mut answers = statement_answers();
    answers.insert("url:https://www.discogs.com/release/920001".into(), (404, String::new()));

    let release = discogs_920001_read_in_full(answers).await;

    assert_eq!(release.links(), Vec::new());
    let albums: Vec<(Catalog, String)> = release
        .records()
        .iter()
        .filter(|record| record.release_ref().is_none())
        .map(|record| (record.catalog(), record.key().to_string()))
        .collect();
    assert!(albums.contains(&(Catalog::MusicBrainz, "cycle-group".into())), "{albums:?}");
    assert!(albums.contains(&(Catalog::Wikidata, "Q920003".into())), "{albums:?}");
}

/// A complete read of a Discogs release asks about no address but its own and
/// its master's, also where the MusicBrainz release linking it links another
/// Discogs release.
#[tokio::test]
async fn a_complete_read_of_a_discogs_release_asks_about_no_other_release_s_address() {
    let mut answers = linked_pair_answers();
    answers.insert(
        "/ws/2/release/cycle-release".into(),
        (
            200,
            release_json(
                "cycle-release",
                Some("cycle-group"),
                &[
                    "https://www.discogs.com/release/920001",
                    "https://www.discogs.com/release/920009",
                ],
            ),
        ),
    );
    answers.insert(
        "/releases/920009".into(),
        (
            200,
            serde_json::json!({"id":920009,"title":"Album Title","master_id":920002}).to_string(),
        ),
    );
    let server = ProviderServer::start(answers).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let payloads = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "920001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/releases/920001".into(), 1),
            ("/masters/920002".into(), 1),
            (BOTH_ADDRESSES.into(), 1),
            ("/ws/2/release/cycle-release".into(), 1),
            ("/ws/2/release-group/cycle-group".into(), 1),
            ("/releases/920009".into(), 1),
        ])
    );
    assert!(payloads.unfetched.is_empty(), "{:?}", payloads.unfetched);
}

/// A complete read of a Discogs release asks MusicBrainz about its address and
/// its master's in one request, and follows each to the MusicBrainz release
/// and release group linking it, as a lookup by each address alone did.
#[tokio::test]
async fn a_complete_read_of_a_discogs_release_asks_about_both_addresses_at_once() {
    let server = ProviderServer::start(linked_pair_answers()).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let payloads = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "920001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/releases/920001".into(), 1),
            ("/masters/920002".into(), 1),
            (BOTH_ADDRESSES.into(), 1),
            ("/ws/2/release/cycle-release".into(), 1),
            ("/ws/2/release-group/cycle-group".into(), 1),
        ])
    );
    assert_eq!(
        stored_keys(&payloads),
        vec![
            (PayloadSource::DiscogsMaster, "920002".into()),
            (PayloadSource::MusicBrainz, "cycle-release".into()),
            (PayloadSource::MusicBrainzDiscogsMasterXref, "920002".into()),
            (PayloadSource::MusicBrainzDiscogsXref, "920001".into()),
            (PayloadSource::MusicBrainzReleaseGroup, "cycle-group".into()),
        ]
    );
    let answers = linked_pair_answers();
    let document = |source, key: &str| {
        payloads
            .supporting
            .iter()
            .find(|document| document.source == source && document.source_release_id == key)
            .map(|document| document.json.clone())
            .unwrap()
    };
    assert_eq!(
        document(PayloadSource::MusicBrainzDiscogsXref, "920001"),
        answers["/ws/2/release/cycle-release"].1,
        "the release's address stands for the MusicBrainz release linking it"
    );
    assert_eq!(
        document(PayloadSource::MusicBrainzDiscogsMasterXref, "920002"),
        answers["/ws/2/release-group/cycle-group"].1,
        "the master's address stands for the release group linking it"
    );
    assert!(payloads.unfetched.is_empty(), "{:?}", payloads.unfetched);
}

/// One request answering for a known address and an unknown one: the known
/// one is followed to the MusicBrainz release linking it, and the unknown one
/// has no document and is not missing anything.
#[tokio::test]
async fn an_address_musicbrainz_does_not_know_is_absent_beside_one_it_does() {
    let mut answers = linked_pair_answers();
    answers.insert("url:https://www.discogs.com/master/920002".into(), (404, String::new()));
    answers.remove("/ws/2/release-group/cycle-group");
    let server = ProviderServer::start(answers).await;
    let release = release_json("cycle-release", None, &["https://www.discogs.com/release/920001"]);
    server.fakes.seed_musicbrainz_release("cycle-release", release);
    let discogs = server.fakes.discogs_client("fixture-token");
    let payloads = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "920001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/releases/920001".into(), 1),
            ("/masters/920002".into(), 1),
            (BOTH_ADDRESSES.into(), 1),
        ])
    );
    assert_eq!(
        stored_keys(&payloads),
        vec![
            (PayloadSource::DiscogsMaster, "920002".into()),
            (PayloadSource::MusicBrainz, "cycle-release".into()),
            (PayloadSource::MusicBrainzDiscogsXref, "920001".into()),
        ]
    );
    assert!(payloads.unfetched.is_empty(), "{:?}", payloads.unfetched);
}

/// The one request asking about both addresses failing fails both lookups it
/// carried: each is named as a document the read did not get.
#[tokio::test]
async fn a_failed_lookup_by_both_addresses_fails_both() {
    let mut answers = linked_pair_answers();
    answers.insert(
        "url:https://www.discogs.com/master/920002".into(),
        (400, "Rejected URL request".into()),
    );
    let server = ProviderServer::start(answers).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let payloads = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "920001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/releases/920001".into(), 1),
            ("/masters/920002".into(), 1),
            (BOTH_ADDRESSES.into(), 1),
        ])
    );
    assert_eq!(stored_keys(&payloads), vec![(PayloadSource::DiscogsMaster, "920002".into())]);
    let mut unfetched = payloads.unfetched.clone();
    unfetched.sort_by_key(|document| document.document.as_str());
    assert_eq!(
        unfetched,
        vec![
            UnfetchedDocument {
                document: PayloadSource::MusicBrainzDiscogsMasterXref,
                key: "920002".into(),
                reason: UnfetchedReason::Failed(crate::LookupFailure::Provider {
                    status: Some(400)
                }),
            },
            UnfetchedDocument {
                document: PayloadSource::MusicBrainzDiscogsXref,
                key: "920001".into(),
                reason: UnfetchedReason::Failed(crate::LookupFailure::Provider {
                    status: Some(400)
                }),
            },
        ]
    );
}

/// An identification read of a Discogs release reads its own page and its
/// master, and asks MusicBrainz nothing: no lookup by its Discogs address or
/// its master's, and no MusicBrainz page. What its pages name and it did not
/// follow is recorded as stopped short of, which only a complete read asks
/// for again.
#[tokio::test]
async fn an_identification_read_of_a_discogs_release_asks_musicbrainz_nothing() {
    let server = ProviderServer::start(linked_pair_answers()).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let selected = LookupRef::new(LookupCatalog::Discogs, "920001");
    let payloads = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Identification,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([("/releases/920001".into(), 1), ("/masters/920002".into(), 1),])
    );
    let mut unfetched = payloads.unfetched.clone();
    unfetched.sort_by_key(|document| document.key.clone());
    assert_eq!(
        unfetched,
        vec![
            UnfetchedDocument {
                document: PayloadSource::MusicBrainzDiscogsXref,
                key: "920001".into(),
                reason: UnfetchedReason::StoppedShort,
            },
            UnfetchedDocument {
                document: PayloadSource::MusicBrainzDiscogsMasterXref,
                key: "920002".into(),
                reason: UnfetchedReason::StoppedShort,
            },
        ]
    );
    let stored = payloads.extract().unwrap();
    assert_eq!(
        stored.metadata.album.first_year, None,
        "the master states no year, and nothing else is asked for one"
    );
    assert!(!stored.fetch_could_add(ReadDepth::Identification, &LookupCatalog::ALL));
    assert!(stored.fetch_could_add(ReadDepth::Complete, &LookupCatalog::ALL));
}

/// A MusicBrainz release linking a Discogs release as itself, whose release
/// group links a Wikidata item that states the album's Discogs master, with
/// every document either read could ask for answered by its path.
fn statement_answers() -> HashMap<String, (u16, String)> {
    let mut answers = linked_pair_answers();
    answers.insert(
        "/ws/2/release-group/cycle-group".into(),
        (
            200,
            serde_json::json!({"id":"cycle-group", "relations":[
                {"url":{"resource":"https://www.wikidata.org/wiki/Q920003"}}
            ]})
            .to_string(),
        ),
    );
    answers.insert(
        "wikidata:Q920003".into(),
        (
            200,
            serde_json::json!({"entities":{"Q920003":{"id":"Q920003","claims":{
                "P1954":[{"mainsnak":{"datavalue":{"value":"920002"}}}],
                "P436":[{"mainsnak":{"datavalue":{"value":"cycle-group"}}}]
            }}}})
            .to_string(),
        ),
    );
    answers
}

/// An identification read of a MusicBrainz release reads what its album
/// statements read — its release group, the Wikidata item the group links and
/// the Discogs release it links as itself — and not the Discogs master. Its statements are the ones a complete read
/// finds.
#[tokio::test]
async fn an_identification_read_of_a_musicbrainz_release_reads_what_its_statements_read() {
    let selected = LookupRef::new(LookupCatalog::MusicBrainz, "cycle-release");
    let server = ProviderServer::start(statement_answers()).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let identification = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Identification,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/ws/2/release/cycle-release".into(), 1),
            ("/ws/2/release-group/cycle-group".into(), 1),
            ("wikidata:Q920003".into(), 1),
            ("/releases/920001".into(), 1),
        ])
    );
    let mut unfetched = identification.unfetched.clone();
    unfetched.sort_by_key(|document| (document.key.clone(), document.document.as_str()));
    assert_eq!(
        unfetched,
        vec![UnfetchedDocument {
            document: PayloadSource::DiscogsMaster,
            key: "920002".into(),
            reason: UnfetchedReason::StoppedShort,
        },]
    );

    let complete_server = ProviderServer::start(statement_answers()).await;
    let complete_discogs = complete_server.fakes.discogs_client("fixture-token");
    let complete = complete_server
        .providers
        .fetch_payloads(
            Some(&complete_discogs),
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    assert!(complete.unfetched.is_empty(), "{:?}", complete.unfetched);
    let identified = identification.extract().unwrap();
    let completed = complete.extract().unwrap();
    assert_eq!(identified.album_links(), completed.album_links());
    assert_eq!(
        identified.album_links().read(),
        [MetadataRef::new(Catalog::Discogs, "920002").unwrap()]
    );
    assert_eq!(identified.links(), completed.links());
    assert_eq!(identified.metadata, completed.metadata);
}

/// A release a Disc ID lookup returned is read from that answer: the read
/// asks for what an identification read follows from the release's page — its
/// release group, the Wikidata item the group links, the Discogs release it
/// links as itself — and never for the release, whose own page it records as
/// stopped short of, which only a complete read asks for. What it read states
/// the album as a complete read does.
#[tokio::test]
async fn a_read_from_a_disc_id_answer_asks_for_no_release() {
    let answers = statement_answers();
    let answered = DiscIdRelease::new(
        "cycle-release".into(),
        answers["/ws/2/release/cycle-release"].1.clone(),
    );
    let server = ProviderServer::start(answers).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let read = server
        .providers
        .read_disc_id_release(Some(&discogs), &LookupCatalog::ALL, &answered, CallClass::REQUESTED)
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/ws/2/release-group/cycle-group".into(), 1),
            ("wikidata:Q920003".into(), 1),
            ("/releases/920001".into(), 1),
        ])
    );
    let mut unfetched = read.unfetched.clone();
    unfetched.sort_by_key(|document| (document.key.clone(), document.document.as_str()));
    assert_eq!(
        unfetched,
        vec![
            UnfetchedDocument {
                document: PayloadSource::DiscogsMaster,
                key: "920002".into(),
                reason: UnfetchedReason::StoppedShort,
            },
            UnfetchedDocument {
                document: PayloadSource::MusicBrainz,
                key: "cycle-release".into(),
                reason: UnfetchedReason::StoppedShort,
            },
        ]
    );
    let stored = read.extract().unwrap();
    assert!(!stored.fetch_could_add(ReadDepth::Identification, &LookupCatalog::ALL));
    assert!(stored.fetch_could_add(ReadDepth::Complete, &LookupCatalog::ALL));

    let complete_server = ProviderServer::start(statement_answers()).await;
    let complete_discogs = complete_server.fakes.discogs_client("fixture-token");
    let complete = complete_server
        .providers
        .fetch_payloads(
            Some(&complete_discogs),
            &LookupCatalog::ALL,
            answered.release(),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap()
        .extract()
        .unwrap();
    assert_eq!(stored.album_links(), complete.album_links());
    assert_eq!(stored.links(), complete.links());
}

#[tokio::test]
async fn ambiguous_master_backlinks_do_not_fetch_or_claim_either_album() {
    let server = ProviderServer::start(HashMap::from([
        (
            "url:https://www.discogs.com/master/930002".into(),
            (
                200,
                serde_json::json!({"relations":[
                    {"type":"discogs","target-type":"release_group","release_group":{"id":"group-a"}},
                    {"type":"discogs","target-type":"release_group","release_group":{"id":"group-b"}}
                ]})
                .to_string(),
            ),
        ),
        ("url:https://www.discogs.com/release/930001".into(), (404, String::new())),
    ]))
    .await;
    server.fakes.seed_discogs_release(
        "930001",
        serde_json::json!({"id":930001,"title":"Album Title","master_id":930002}).to_string(),
    );
    server.fakes.seed_discogs_master("930002", serde_json::json!({"id":930002}).to_string());
    let discogs = server.fakes.discogs_client("fixture-token");
    let selected = LookupRef::new(LookupCatalog::Discogs, "930001");
    let payloads = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([(
            "url:https://www.discogs.com/master/930002 url:https://www.discogs.com/release/930001"
                .into(),
            1
        )])
    );
    assert_eq!(payloads.supporting.len(), 1);
    assert_eq!(payloads.supporting[0].source, PayloadSource::DiscogsMaster);
    assert!(payloads
        .extract()
        .unwrap()
        .records()
        .iter()
        .all(|record| record.catalog() == Catalog::Discogs));
}

#[tokio::test]
async fn a_malformed_optional_group_is_skipped() {
    let selected = LookupRef::new(LookupCatalog::MusicBrainz, "optional-shape-release");
    let anchor = release_json(selected.key(), Some("optional-shape-group"), &[]);
    let server = ProviderServer::start(HashMap::from([
        ("/ws/2/release/optional-shape-release".into(), (200, anchor.clone())),
        ("/ws/2/release-group/optional-shape-group".into(), (200, "{}".into())),
    ]))
    .await;
    let fetched = server
        .providers
        .fetch_payloads(
            None,
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    assert!(fetched.supporting.is_empty());
    assert_eq!(
        fetched.unfetched,
        vec![UnfetchedDocument {
            document: PayloadSource::MusicBrainzReleaseGroup,
            key: "optional-shape-group".into(),
            reason: UnfetchedReason::Failed(crate::LookupFailure::Provider { status: None }),
        }],
        "a group that does not read is a failed answer, asked again next time"
    );
    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/ws/2/release/optional-shape-release".into(), 1),
            ("/ws/2/release-group/optional-shape-group".into(), 1),
        ])
    );
}

/// A reverse cross-reference whose document does not read is skipped, and
/// the release keeps its own record.
#[tokio::test]
async fn a_malformed_reverse_alias_is_skipped() {
    let server = ProviderServer::start(HashMap::new()).await;
    server.fakes.seed_discogs_release(
        "940001",
        serde_json::json!({"id":940001,"title":"Selected Album"}).to_string(),
    );
    server
        .fakes
        .seed_discogs_page_lookup(&[(DiscogsPage::Release("940001".into()), Some("mb-alias"))]);
    server.fakes.seed_musicbrainz_release("mb-alias", "{}".into());
    let discogs = server.fakes.discogs_client("fixture-token");
    let fetched = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "940001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    assert!(fetched.supporting.is_empty());
    assert_eq!(fetched.extract().unwrap().records().len(), 1);
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn a_malformed_required_anchor_is_rejected() {
    let selected = LookupRef::new(LookupCatalog::MusicBrainz, "required-shape-release");
    let server = ProviderServer::start(HashMap::from([(
        "/ws/2/release/required-shape-release".into(),
        (200, "{}".into()),
    )]))
    .await;
    assert!(server
        .providers
        .fetch_payloads(
            None,
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Complete,
            CallClass::REQUESTED
        )
        .await
        .is_err());
    assert_eq!(
        server.requests(),
        HashMap::from([("/ws/2/release/required-shape-release".into(), 1)])
    );
}

/// A Discogs release's master names its MusicBrainz release group back, and
/// the group names the album on other catalogs: the fetch follows the whole
/// chain.
#[tokio::test]
async fn a_master_backlink_is_followed() {
    let fakes = crate::fake_catalogs::FakeCatalogs::offline();
    let providers = fakes.providers();
    fakes.seed_discogs_release("7811", linked_discogs_release());
    fakes.seed_discogs_master("7822", linked_discogs_master());
    fakes.seed_discogs_page_lookup(&[
        (crate::musicbrainz::DiscogsPage::Release("7811".into()), None),
        (crate::musicbrainz::DiscogsPage::Master("7822".into()), Some("album-group")),
    ]);
    fakes.seed_musicbrainz_release_group("album-group", linked_release_group());
    let client = fakes.discogs_client("test-token");
    let fetched = providers
        .fetch_payloads(
            Some(&client),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "7811"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap()
        .extract()
        .unwrap();
    let records = fetched.records();
    assert!(records.iter().any(
        |record| record.page().as_str() == "https://musicbrainz.org/release-group/album-group"
    ));
    assert!(records
        .iter()
        .any(|record| record.page().as_str() == "https://www.allmusic.com/album/mw0000007811"));
    assert!(!records
        .iter()
        .any(|record| record.catalog() == Catalog::MusicBrainz && record.release_ref().is_some()));
    let parsed = fetched.every_medium_values().unwrap();
    assert_eq!(parsed.album_title, "Selected Album");
    assert_eq!(parsed.album_year, Some(1980));
    assert_eq!(parsed.pressing.typed.year, Some(2005));
    assert_eq!(crate::release_values::value_labels(&parsed), ["1.1.1", "1.2.1"]);
    assert_eq!(parsed.album_credits[0].credit.musicbrainz_artist_id.as_deref(), Some("artist-id"));
}

#[path = "traversal_unfetched_tests.rs"]
mod unfetched;
