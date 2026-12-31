//! A search of a catalog's releases, or of its artists: what every asked word
//! and every exact field finds, ranked by how well the words fit (BM25) or by
//! the documents' numbers.

use crate::catalog::{Keyed, Reader};
use crate::format::{
    decode_numbers, decode_postings, Chunk, Damaged, FieldStats, Kind, Posting, WordList,
};
use crate::serve::{Failure, Host};
use crate::text;
use std::sync::Arc;

const K1: f64 = 1.2;
const B: f64 = 0.75;

/// The most words one search looks up, which bounds what it reads. Words past
/// these are not asked for.
pub(crate) const MOST_WORDS: usize = 64;

/// One word a release must have, in any of `kinds`. The first kind is the
/// release's own field: a release that has every word there ranks before one
/// that has some only in another field.
pub(crate) struct Word {
    pub(crate) term: String,
    pub(crate) kinds: Vec<Kind>,
}

/// How what a search finds is ordered.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Order {
    /// The best fit of the words first.
    #[default]
    Fit,
    /// The lowest number first: the artists are numbered from the one with the
    /// most releases.
    Number,
}

/// What a search asks for. A release is found when it has every word and every
/// exact value.
#[derive(Default)]
pub(crate) struct Search {
    /// Which keys the words and exact values are looked up in.
    pub(crate) keyed: Keyed,
    pub(crate) order: Order,
    pub(crate) words: Vec<Word>,
    /// Keys whose releases are the whole answer for their field: a catalog
    /// number or a barcode.
    pub(crate) exact: Vec<Vec<u8>>,
}

impl Search {
    /// Every word of `text`, each in any of `kinds`. A field of no words finds
    /// nothing, so it is asked for as a word no release has.
    pub(crate) fn add_words(&mut self, text: &str, kinds: &[Kind]) {
        self.ask(text::words(text), kinds);
    }

    /// The words of `text` that aren't stop words, or all of them when it has
    /// no others: a release's names often lack an article or a conjunction
    /// that a person writes, such as "the", "and" or "&".
    pub(crate) fn add_words_but_stop_words(&mut self, text: &str, kinds: &[Kind]) {
        let mut words = text::words(text);
        if !words.iter().all(|word| bae_text::is_stop_word(word)) {
            words.retain(|word| !bae_text::is_stop_word(word));
        }
        self.ask(words, kinds);
    }

    fn ask(&mut self, words: Vec<String>, kinds: &[Kind]) {
        if words.is_empty() {
            self.words.push(Word { term: String::new(), kinds: kinds.to_vec() });
        }
        for term in words {
            if self.words.len() < MOST_WORDS {
                let term = text::bounded(&term).to_string();
                self.words.push(Word { term, kinds: kinds.to_vec() });
            }
        }
    }

    /// The label `name`, as each word of it or each two in a row.
    pub(crate) fn add_label(&mut self, name: &str) {
        let terms = text::asked_label_terms(name);
        if terms.is_empty() {
            self.words.push(Word { term: String::new(), kinds: vec![Kind::Label] });
        }
        for term in terms {
            if self.words.len() < MOST_WORDS {
                let term = text::bounded(&term).to_string();
                self.words.push(Word { term, kinds: vec![Kind::Label] });
            }
        }
    }

    pub(crate) fn add_catalog_number(&mut self, value: &str) {
        self.exact.push(Kind::CatalogNumber.key(text::catalog_number(value).as_bytes()));
    }

    pub(crate) fn add_barcode(&mut self, value: &str) {
        self.exact.push(Kind::Barcode.key(text::barcode(value).as_bytes()));
    }
}

/// The releases found: how many, and the numbers of those from `skip` on, at
/// most `take`, best first.
pub(crate) struct Found {
    pub(crate) count: usize,
    pub(crate) documents: Vec<u32>,
}

/// One list of a word's releases.
struct List {
    list: WordList,
    stats: FieldStats,
    /// Whether it is the release's own field.
    own: bool,
}

impl List {
    /// The weight of the word in this field: rarer words weigh more.
    fn weight(&self) -> f64 {
        let documents = self.stats.documents as f64;
        let with = f64::from(self.list.count());
        (1.0 + (documents - with + 0.5) / (with + 0.5)).ln()
    }

    fn score(&self, weight: f64, posting: &Posting) -> f32 {
        let times = f64::from(posting.times);
        let length = f64::from(posting.length) / self.stats.mean_length.max(1.0);
        (weight * times / (times + K1 * (1.0 - B + B * length))) as f32
    }
}

/// A release that every word so far found.
#[derive(Clone, Copy)]
struct Hit {
    document: u32,
    score: f32,
    /// Whether each word was in the release's own field.
    own: bool,
}

pub(crate) async fn search<H: Host>(
    reader: &Reader<'_, H>,
    search: &Search,
    skip: usize,
    take: usize,
) -> Result<Found, Failure> {
    let nothing = Found { count: 0, documents: Vec::new() };
    // Each key is read at once, so that one trip to storage answers them all.
    let word_keys: Vec<Vec<u8>> = search
        .words
        .iter()
        .flat_map(|word| word.kinds.iter().map(|kind| kind.key(word.term.as_bytes())))
        .collect();
    let (word_values, exact_values) = futures_util::try_join!(
        reader.word_lists(search.keyed, &word_keys),
        reader.values(search.keyed, &search.exact)
    )?;

    let mut candidates: Option<Vec<u32>> = None;
    for value in exact_values {
        let Some(value) = value else { return Ok(nothing) };
        let numbers = decode_numbers(&value)?;
        candidates = Some(match candidates {
            None => numbers,
            Some(before) => {
                before.into_iter().filter(|n| numbers.binary_search(n).is_ok()).collect()
            }
        });
    }

    let mut values = word_values.into_iter();
    let mut words = Vec::with_capacity(search.words.len());
    for word in &search.words {
        let mut lists = Vec::new();
        for (position, kind) in word.kinds.iter().enumerate() {
            let list = values.next().ok_or_else(|| Damaged("a list is missing".into()))?;
            let Some(list) = list else { continue };
            let stats = *reader
                .manifest()
                .fields
                .get(&kind.letter())
                .ok_or_else(|| Damaged(format!("no statistics of field {}", kind.letter())))?;
            lists.push(List { list, stats, own: position == 0 });
        }
        if lists.is_empty() {
            return Ok(nothing);
        }
        words.push(lists);
    }
    // The rarest word first: the releases it finds are the most another word
    // can keep, and only the parts of the other lists that hold one are read.
    words.sort_by_key(|lists| lists.iter().map(|list| u64::from(list.list.count())).sum::<u64>());

    let mut hits: Option<Vec<Hit>> = candidates.map(|numbers| {
        numbers.into_iter().map(|document| Hit { document, score: 0.0, own: true }).collect()
    });
    for lists in &words {
        if hits.as_ref().is_some_and(Vec::is_empty) {
            break;
        }
        hits = Some(with_word(reader, search, lists, hits).await?);
    }
    let mut hits = hits.unwrap_or_default();
    let count = hits.len();
    let best = |a: &Hit, b: &Hit| {
        b.own.cmp(&a.own).then(b.score.total_cmp(&a.score)).then(a.document.cmp(&b.document))
    };
    let end = skip.saturating_add(take).min(count);
    if skip >= end {
        return Ok(Found { count, documents: Vec::new() });
    }
    if end < count {
        hits.select_nth_unstable_by(end, best);
    }
    hits.truncate(end);
    hits.sort_unstable_by(best);
    Ok(Found { count, documents: hits[skip..].iter().map(|hit| hit.document).collect() })
}

/// The bytes of a list's postings: the whole list of a short one, and of a
/// long one the chunks that can hold one of `hits`.
async fn parts<H: Host>(
    reader: &Reader<'_, H>,
    keyed: Keyed,
    list: &WordList,
    hits: Option<&[Hit]>,
) -> Result<Vec<Arc<[u8]>>, Failure> {
    match list {
        WordList::Short { postings, .. } => Ok(vec![postings.as_slice().into()]),
        WordList::Long { chunks, .. } => {
            let wanted: Vec<Chunk> = match hits {
                None => chunks.clone(),
                Some(hits) => chunks
                    .iter()
                    .enumerate()
                    .filter(|(at, chunk)| {
                        let next = chunks.get(at + 1).map(|next| next.first);
                        let from = hits.partition_point(|hit| hit.document < chunk.first);
                        hits.get(from)
                            .is_some_and(|hit| next.is_none_or(|next| hit.document < next))
                    })
                    .map(|(_, chunk)| *chunk)
                    .collect(),
            };
            reader.chunks(keyed, &wanted).await
        }
    }
}

/// The releases of `hits` that have the word of `lists`, each with the word's
/// score added. With no `hits` yet, every release that has the word.
async fn with_word<H: Host>(
    reader: &Reader<'_, H>,
    search: &Search,
    lists: &[List],
    hits: Option<Vec<Hit>>,
) -> Result<Vec<Hit>, Failure> {
    // What each field's list adds: a release's score for the word, and
    // whether the word is in its own field.
    let mut matched: Vec<Hit> = Vec::new();
    for list in lists {
        let weight = list.weight();
        let parts = parts(reader, search.keyed, &list.list, hits.as_deref()).await?;
        let mut found = Vec::new();
        let mut postings = Vec::new();
        let mut at = 0;
        for part in parts {
            postings.clear();
            decode_postings(&part, &mut postings)?;
            for posting in &postings {
                // By number, every fit is as good as another.
                let score = match search.order {
                    Order::Fit => list.score(weight, posting),
                    Order::Number => 0.0,
                };
                match &hits {
                    None => {
                        found.push(Hit { document: posting.document, score, own: list.own });
                    }
                    Some(hits) => {
                        while at < hits.len() && hits[at].document < posting.document {
                            at += 1;
                        }
                        match hits.get(at) {
                            Some(hit) if hit.document == posting.document => found.push(Hit {
                                document: hit.document,
                                score: hit.score + score,
                                own: hit.own && list.own,
                            }),
                            _ => {}
                        }
                    }
                }
            }
        }
        matched = union(matched, found);
    }
    Ok(matched)
}

/// The releases of either list, in order. One in both keeps the first's hit,
/// which is the release's own field's.
fn union(first: Vec<Hit>, second: Vec<Hit>) -> Vec<Hit> {
    if first.is_empty() {
        return second;
    }
    let mut both = Vec::with_capacity(first.len() + second.len());
    let mut second = second.into_iter().peekable();
    for hit in first {
        while second.peek().is_some_and(|other| other.document < hit.document) {
            both.extend(second.next());
        }
        second.next_if(|other| other.document == hit.document);
        both.push(hit);
    }
    both.extend(second);
    both
}
