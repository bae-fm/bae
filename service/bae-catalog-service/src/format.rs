//! The format of a catalog's stored objects, which bae-catalog-job writes and
//! the service reads. Both use these definitions.
//!
//! A version of a catalog is immutable. Its objects are a manifest, the index
//! of each file, and each file cut into pieces of one size:
//!
//! - A documents file (each [`File`] that [`File::holds_documents`]) is a
//!   sequence of zstd blocks of documents, numbered from 0 through the file.
//!   Its index names how many documents each block holds and how long the
//!   block is. The documents and entries files number their documents alike: a
//!   release's entry has its document's number. So do the artists and matches
//!   files.
//! - A keys file is a sequence of zstd blocks of keys in order, each with a
//!   value. Its index names each block's first key and length.
//! - A lists file is a sequence of zstd chunks of the word lists that are too
//!   long to be a key's value. The key's value names them, and each chunk
//!   encodes its postings from document 0.
//!
//! The files a request about releases reads are apart from the files a request
//! about people reads ([`File::Artists`] and those after it, with
//! [`File::PeopleKeys`] and [`File::PeopleLists`]), so that the service reads
//! the indexes of the people files only for a request about people.
//!
//! Each index is one zstd frame. The catalog's `current` object names the
//! version that requests read.
//!
//! A change of this format changes [`FORMAT`], which is part of each key. The
//! release deploys the Worker that reads the new format before the job has
//! published it, so the service fails each catalog's requests from the release
//! until the job has switched that catalog. The job then removes the objects of
//! the other formats.

use crate::CatalogName;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The number of the format, in the path of every object.
pub const FORMAT: u32 = 1;

/// The size of the pieces a file is stored in: what one upload request may
/// hold.
pub const PIECE: u64 = 256 * 1024 * 1024;

/// A key's posting list this long in bytes is stored in the lists file, in
/// chunks of [`CHUNK_POSTINGS`].
pub const LONG_LIST: usize = 32 * 1024;

/// How many postings one chunk of a long list holds.
pub const CHUNK_POSTINGS: usize = 16 * 1024;

/// The bytes of a zstd block of documents before compression, above which the
/// next document starts a new block.
pub const DOCUMENT_BLOCK: usize = 128 * 1024;

/// The bytes of a zstd block of keys before compression, above which the next
/// key starts a new block.
pub const KEY_BLOCK: usize = 16 * 1024;

/// The longest word a list is kept under, in bytes.
pub const LONGEST_WORD: usize = 60;

/// How many entries of a list one document of the pages file holds: the most a
/// page of a list answers.
pub const PAGE: usize = 100;

/// What is wrong with stored bytes.
#[derive(Debug, thiserror::Error)]
#[error("stored data is damaged: {0}")]
pub struct Damaged(pub String);

fn damaged<T>(what: &str) -> Result<T, Damaged> {
    Err(Damaged(what.to_string()))
}

/// The objects a catalog is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum File {
    /// A release's or a release group's (a master's) whole answer.
    Documents,
    /// What a search result shows of a release.
    Entries,
    /// What an ISRC search shows of a recording. MusicBrainz alone has it.
    Recordings,
    Keys,
    Lists,
    /// An artist's whole answer, numbered from the artist with the most
    /// releases.
    Artists,
    /// What a search result shows of an artist.
    Matches,
    /// A work's whole answer. MusicBrainz alone has it.
    Works,
    /// A recording's answer to a search and a look-up by its id, with its
    /// releases. MusicBrainz alone has it, for the recordings that an artist
    /// has a relationship to.
    Performances,
    /// The pages of the lists: each document is up to [`PAGE`] entries of one
    /// list ([`pack_entries`]), and a list's documents follow one another.
    Pages,
    PeopleKeys,
    PeopleLists,
}

impl File {
    pub const ALL: [File; 12] = [
        File::Documents,
        File::Entries,
        File::Recordings,
        File::Keys,
        File::Lists,
        File::Artists,
        File::Matches,
        File::Works,
        File::Performances,
        File::Pages,
        File::PeopleKeys,
        File::PeopleLists,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Documents => "documents",
            Self::Entries => "entries",
            Self::Recordings => "recordings",
            Self::Keys => "keys",
            Self::Lists => "lists",
            Self::Artists => "artists",
            Self::Matches => "matches",
            Self::Works => "works",
            Self::Performances => "performances",
            Self::Pages => "pages",
            Self::PeopleKeys => "people-keys",
            Self::PeopleLists => "people-lists",
        }
    }

    /// Whether the file is a documents file.
    pub fn holds_documents(self) -> bool {
        match self {
            Self::Documents
            | Self::Entries
            | Self::Recordings
            | Self::Artists
            | Self::Matches
            | Self::Works
            | Self::Performances
            | Self::Pages => true,
            Self::Keys | Self::Lists | Self::PeopleKeys | Self::PeopleLists => false,
        }
    }
}

/// The statistics of a word field that ranking a search result needs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FieldStats {
    /// How many documents have the field.
    pub documents: u64,
    /// The mean number of words the field has.
    pub mean_length: f64,
}

/// What a version holds: the objects a reader asks for and what it reads of
/// them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    /// The size of each piece of a file, the last one excepted.
    pub piece: u64,
    /// Each file the version has, and its length in bytes.
    pub files: BTreeMap<String, u64>,
    /// Each word field's statistics, by the key kind's letter.
    pub fields: BTreeMap<char, FieldStats>,
}

/// The catalog's pointer to the version that requests read.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Current {
    pub version: String,
    /// The names of the copies of the data that have the version.
    pub copies: Vec<String>,
    /// When the job switched to the version, in seconds since 1970.
    pub switched: u64,
}

/// The key of the catalog's `current` object.
pub fn current_key(catalog: CatalogName) -> String {
    format!("v{FORMAT}/{}/current", catalog.as_str())
}

/// The start of the keys of a catalog's versions and pointer.
pub fn catalog_prefix(catalog: CatalogName) -> String {
    format!("v{FORMAT}/{}/", catalog.as_str())
}

/// The start of the keys of every format's objects.
pub const EVERY_FORMAT: &str = "v";

/// The format that the object at `key` was written in, when the object is one
/// of `catalog`'s.
pub fn format_of(catalog: CatalogName, key: &str) -> Option<u32> {
    let (format, rest) = key.strip_prefix(EVERY_FORMAT)?.split_once('/')?;
    rest.strip_prefix(catalog.as_str())?.strip_prefix('/')?;
    format.parse().ok()
}

/// The start of the keys of one version's objects.
pub fn version_prefix(catalog: CatalogName, version: &str) -> String {
    format!("{}{version}/", catalog_prefix(catalog))
}

pub fn manifest_key(prefix: &str) -> String {
    format!("{prefix}manifest.json")
}

pub fn index_key(prefix: &str, file: File) -> String {
    format!("{prefix}{}.index", file.name())
}

pub fn piece_key(prefix: &str, file: File, piece: u64) -> String {
    format!("{prefix}{}.{piece}", file.name())
}

/// What a key finds. The letter leads each key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// A release's id (MusicBrainz: its MBID) to its document.
    Release,
    /// A release group's MBID, or a master's id, to its document.
    Group,
    /// A Disc ID to the documents of its releases.
    Disc,
    /// A barcode to its releases.
    Barcode,
    /// A catalog number to its releases.
    CatalogNumber,
    /// An ISRC to its recordings.
    Isrc,
    /// A Discogs release's id to the MBIDs of the releases that link it.
    DiscogsRelease,
    /// A Discogs master's id to the MBIDs of the release groups that link it.
    DiscogsMaster,
    /// A word of a release's own artists' names to its releases.
    Artist,
    /// A word of the names of a release's track artists to its releases.
    /// Discogs alone has it.
    TrackArtist,
    /// A word of a release's title to its releases.
    Title,
    /// A word, or two words in a row, of a label's name to its releases.
    Label,
    /// An artist's id (MusicBrainz: its MBID) to the artist's number and lists.
    Person,
    /// The words of one of an artist's names, joined by spaces, to the artists
    /// of that name.
    Name,
    /// A word of an artist's names to the artists.
    NameWord,
    /// A work's MBID to its document.
    Work,
    /// A recording's MBID to its document of the performances file.
    Performance,
    /// A release group's MBID to the pages of its releases.
    GroupReleases,
}

impl Kind {
    pub fn letter(self) -> char {
        match self {
            Self::Release => 'r',
            Self::Group => 'g',
            Self::Disc => 'd',
            Self::Barcode => 'b',
            Self::CatalogNumber => 'c',
            Self::Isrc => 'i',
            Self::DiscogsRelease => 'n',
            Self::DiscogsMaster => 'm',
            Self::Artist => 'a',
            Self::TrackArtist => 't',
            Self::Title => 'v',
            Self::Label => 'l',
            Self::Person => 'p',
            Self::Name => 'x',
            Self::NameWord => 'w',
            Self::Work => 'k',
            Self::Performance => 'q',
            Self::GroupReleases => 'h',
        }
    }

    /// The key that finds `value`.
    pub fn key(self, value: &[u8]) -> Vec<u8> {
        let mut key = Vec::with_capacity(value.len() + 1);
        key.push(self.letter() as u8);
        key.extend_from_slice(value);
        key
    }
}

/// A Discogs page that MusicBrainz links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscogsPage {
    Release(u32),
    Master(u32),
}

impl DiscogsPage {
    /// The page at `address`, or `None` for any other address.
    pub fn parse(address: &str) -> Option<Self> {
        let path = address.strip_prefix("https://www.discogs.com/")?;
        let (kind, id) = path.split_once('/')?;
        let number =
            id.bytes().all(|byte| byte.is_ascii_digit()).then(|| id.parse().ok()).flatten()?;
        match kind {
            "release" => Some(Self::Release(number)),
            "master" => Some(Self::Master(number)),
            _ => None,
        }
    }

    /// The kind and value of the key of the page's links.
    pub fn key(self) -> (Kind, String) {
        match self {
            Self::Release(id) => (Kind::DiscogsRelease, id.to_string()),
            Self::Master(id) => (Kind::DiscogsMaster, id.to_string()),
        }
    }
}

pub fn put_number(out: &mut Vec<u8>, mut number: u64) {
    while number >= 128 {
        out.push(number as u8 | 128);
        number >>= 7;
    }
    out.push(number as u8);
}

/// Reads bytes from the front, failing where they end early.
pub struct Cursor<'a>(pub &'a [u8]);

impl<'a> Cursor<'a> {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn byte(&mut self) -> Result<u8, Damaged> {
        match self.0.split_first() {
            Some((&byte, rest)) => {
                self.0 = rest;
                Ok(byte)
            }
            None => damaged("a value ends early"),
        }
    }

    pub fn number(&mut self) -> Result<u64, Damaged> {
        let (mut number, mut shift) = (0u64, 0);
        loop {
            let byte = self.byte()?;
            if shift > 63 {
                return damaged("a number is too long");
            }
            number |= u64::from(byte & 127) << shift;
            if byte < 128 {
                return Ok(number);
            }
            shift += 7;
        }
    }

    /// A number that must fit a document's number or a length held in memory.
    pub fn small(&mut self) -> Result<u32, Damaged> {
        u32::try_from(self.number()?).or_else(|error| damaged(&error.to_string()))
    }

    pub fn bytes(&mut self, length: usize) -> Result<&'a [u8], Damaged> {
        if length > self.0.len() {
            return damaged("a value ends early");
        }
        let (bytes, rest) = self.0.split_at(length);
        self.0 = rest;
        Ok(bytes)
    }

    pub fn length_and_bytes(&mut self) -> Result<&'a [u8], Damaged> {
        let length = self.small()? as usize;
        self.bytes(length)
    }
}

/// Documents as one block holds them before compression.
pub fn pack_documents(documents: &[Vec<u8>]) -> Vec<u8> {
    let mut raw = Vec::new();
    put_number(&mut raw, documents.len() as u64);
    for document in documents {
        put_number(&mut raw, document.len() as u64);
    }
    for document in documents {
        raw.extend_from_slice(document);
    }
    raw
}

/// The document at `position` of an unpacked block.
pub fn unpack_document(raw: &[u8], position: usize) -> Result<&[u8], Damaged> {
    let mut cursor = Cursor(raw);
    let count = cursor.small()? as usize;
    if position >= count {
        return damaged("a block holds fewer documents than its index says");
    }
    let (mut before, mut length) = (0usize, 0usize);
    for i in 0..count {
        let next = cursor.small()? as usize;
        if i < position {
            before += next;
        } else if i == position {
            length = next;
        }
    }
    cursor.bytes(before)?;
    cursor.bytes(length)
}

/// One block of a documents file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentBlock {
    /// The number of the block's first document.
    pub first: u32,
    pub offset: u64,
    pub length: u32,
}

/// Where each document of a file is.
#[derive(Debug, Default)]
pub struct DocumentIndex {
    blocks: Vec<DocumentBlock>,
    documents: u32,
}

impl DocumentIndex {
    /// The index's bytes, from each block's count of documents and length.
    pub fn encode(blocks: &[(u32, u32)]) -> Vec<u8> {
        let mut out = Vec::new();
        for (documents, length) in blocks {
            put_number(&mut out, u64::from(*documents));
            put_number(&mut out, u64::from(*length));
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Damaged> {
        let mut cursor = Cursor(bytes);
        let (mut blocks, mut first, mut offset) = (Vec::new(), 0u32, 0u64);
        while !cursor.is_empty() {
            let documents = cursor.small()?;
            let length = cursor.small()?;
            blocks.push(DocumentBlock { first, offset, length });
            first = first.checked_add(documents).ok_or_else(|| Damaged("too many".into()))?;
            offset += u64::from(length);
        }
        Ok(Self { blocks, documents: first })
    }

    /// The block that holds `document`.
    pub fn block_of(&self, document: u32) -> Result<DocumentBlock, Damaged> {
        if document >= self.documents {
            return damaged("a key names a document past the last");
        }
        let at = self.blocks.partition_point(|block| block.first <= document);
        Ok(self.blocks[at - 1])
    }

    /// The number of the first document after those of `block`.
    pub fn after(&self, block: DocumentBlock) -> Result<u32, Damaged> {
        let at = self.blocks.partition_point(|other| other.first <= block.first);
        Ok(self.blocks.get(at).map_or(self.documents, |next| next.first))
    }
}

/// Appends a key and its value to a block of keys, whose last key was `last`.
pub fn append_key(block: &mut Vec<u8>, last: &[u8], key: &[u8], value: &[u8]) {
    let shared = key.iter().zip(last).take_while(|(a, b)| a == b).count();
    put_number(block, shared as u64);
    put_number(block, (key.len() - shared) as u64);
    block.extend_from_slice(&key[shared..]);
    put_number(block, value.len() as u64);
    block.extend_from_slice(value);
}

/// The value of `key` in an unpacked block of keys.
pub fn find_key<'a>(raw: &'a [u8], key: &[u8]) -> Result<Option<&'a [u8]>, Damaged> {
    let mut cursor = Cursor(raw);
    let mut at = Vec::new();
    while !cursor.is_empty() {
        let shared = cursor.small()? as usize;
        let rest = cursor.length_and_bytes()?;
        if shared > at.len() {
            return damaged("a key shares more than the key before it has");
        }
        at.truncate(shared);
        at.extend_from_slice(rest);
        let value = cursor.length_and_bytes()?;
        if at == key {
            return Ok(Some(value));
        }
        if at.as_slice() > key {
            break;
        }
    }
    Ok(None)
}

/// Which block of the keys file a key would be in.
#[derive(Debug, Default)]
pub struct KeyIndex {
    firsts: Vec<(Vec<u8>, u64, u32)>,
}

impl KeyIndex {
    /// The index's bytes, from each block's first key and length.
    pub fn encode(blocks: &[(Vec<u8>, u32)]) -> Vec<u8> {
        let mut out = Vec::new();
        for (first, length) in blocks {
            put_number(&mut out, first.len() as u64);
            out.extend_from_slice(first);
            put_number(&mut out, u64::from(*length));
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Damaged> {
        let mut cursor = Cursor(bytes);
        let (mut firsts, mut offset) = (Vec::new(), 0u64);
        while !cursor.is_empty() {
            let first = cursor.length_and_bytes()?.to_vec();
            let length = cursor.small()?;
            firsts.push((first, offset, length));
            offset += u64::from(length);
        }
        Ok(Self { firsts })
    }

    /// The offset and length of the block that holds `key` if any block does:
    /// `None` for a key before the first.
    pub fn block_of(&self, key: &[u8]) -> Option<(u64, u32)> {
        let at = self.firsts.partition_point(|(first, _, _)| first.as_slice() <= key);
        let (_, offset, length) = self.firsts.get(at.checked_sub(1)?)?;
        Some((*offset, *length))
    }
}

/// Numbers in ascending order, as a key's value holds them.
pub fn encode_numbers(numbers: &[u32]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut last = 0;
    for &number in numbers {
        put_number(&mut out, u64::from(number - last));
        last = number;
    }
    out
}

pub fn decode_numbers(bytes: &[u8]) -> Result<Vec<u32>, Damaged> {
    let mut cursor = Cursor(bytes);
    let (mut numbers, mut last) = (Vec::new(), 0u32);
    while !cursor.is_empty() {
        last = last.checked_add(cursor.small()?).ok_or_else(|| Damaged("too high".into()))?;
        numbers.push(last);
    }
    Ok(numbers)
}

/// A release a word finds: how long the field is and how often the word is in
/// it, which ranking reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Posting {
    pub document: u32,
    pub length: u8,
    pub times: u8,
}

/// Postings in document order, the first counted from document 0.
pub fn encode_postings(postings: &[Posting]) -> Vec<u8> {
    let mut out = Vec::with_capacity(postings.len() * 3);
    let mut last = 0;
    for posting in postings {
        let step = u64::from(posting.document - last);
        put_number(&mut out, step << 1 | u64::from(posting.times > 1));
        out.push(posting.length);
        if posting.times > 1 {
            out.push(posting.times);
        }
        last = posting.document;
    }
    out
}

pub fn decode_postings(bytes: &[u8], out: &mut Vec<Posting>) -> Result<(), Damaged> {
    let mut cursor = Cursor(bytes);
    let mut last = 0u32;
    while !cursor.is_empty() {
        let step = cursor.number()?;
        let document = u32::try_from(step >> 1)
            .ok()
            .and_then(|step| last.checked_add(step))
            .ok_or_else(|| Damaged("a list names too high a document".into()))?;
        let length = cursor.byte()?;
        let times = if step & 1 == 1 { cursor.byte()? } else { 1 };
        out.push(Posting { document, length, times });
        last = document;
    }
    Ok(())
}

/// One chunk of a long list in the lists file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk {
    /// The first document the chunk names.
    pub first: u32,
    pub offset: u64,
    pub length: u32,
}

/// The value of a word's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordList {
    /// The postings themselves.
    Short { count: u32, postings: Vec<u8> },
    /// The postings are in the lists file.
    Long { count: u32, chunks: Vec<Chunk> },
}

impl WordList {
    pub fn count(&self) -> u32 {
        match self {
            Self::Short { count, .. } | Self::Long { count, .. } => *count,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::Short { count, postings } => {
                out.push(0);
                put_number(&mut out, u64::from(*count));
                out.extend_from_slice(postings);
            }
            Self::Long { count, chunks } => {
                out.push(1);
                put_number(&mut out, u64::from(*count));
                put_number(&mut out, chunks.first().map_or(0, |chunk| chunk.offset));
                put_number(&mut out, chunks.len() as u64);
                let mut last = 0;
                for chunk in chunks {
                    put_number(&mut out, u64::from(chunk.first - last));
                    put_number(&mut out, u64::from(chunk.length));
                    last = chunk.first;
                }
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Damaged> {
        let mut cursor = Cursor(bytes);
        match cursor.byte()? {
            0 => {
                let count = cursor.small()?;
                Ok(Self::Short { count, postings: cursor.0.to_vec() })
            }
            1 => {
                let count = cursor.small()?;
                let mut offset = cursor.number()?;
                let chunks = cursor.small()?;
                let mut first = 0u32;
                let chunks = (0..chunks)
                    .map(|_| {
                        first = first
                            .checked_add(cursor.small()?)
                            .ok_or_else(|| Damaged("too high".into()))?;
                        let length = cursor.small()?;
                        let chunk = Chunk { first, offset, length };
                        offset += u64::from(length);
                        Ok(chunk)
                    })
                    .collect::<Result<_, Damaged>>()?;
                Ok(Self::Long { count, chunks })
            }
            _ => damaged("a word list of no known shape"),
        }
    }
}

/// The entries of a document of the pages file, each a JSON object, which
/// holds no line break of its own.
pub fn entries(document: &[u8]) -> impl Iterator<Item = &[u8]> {
    document.split(|byte| *byte == b'\n')
}

/// A document of the pages file that holds `entries`.
pub fn pack_entries(entries: &[Vec<u8>]) -> Vec<u8> {
    entries.join(&b'\n')
}

/// A list's place in the pages file: its first document, and how many entries
/// it has, [`PAGE`] in each document but the last. A list of no entries has no
/// document.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PagedList {
    pub first: u32,
    pub entries: u32,
}

impl PagedList {
    pub fn put(self, out: &mut Vec<u8>) {
        put_number(out, u64::from(self.first));
        put_number(out, u64::from(self.entries));
    }

    pub fn read(cursor: &mut Cursor<'_>) -> Result<Self, Damaged> {
        Ok(Self { first: cursor.small()?, entries: cursor.small()? })
    }

    /// The numbers of the documents that hold the entries from `from` to
    /// `to`, where `to` is at most the list's count of entries.
    pub fn documents(self, from: u32, to: u32) -> std::ops::Range<u32> {
        let page = PAGE as u32;
        match from < to {
            true => self.first + from / page..self.first + to.div_ceil(page),
            false => 0..0,
        }
    }
}

/// The value of a MusicBrainz artist's key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MusicBrainzPerson {
    /// The artist's number in the artists file.
    pub number: u32,
    /// The relationships to release groups, releases and recordings.
    pub relationships: PagedList,
    /// The release groups that credit the artist, as MusicBrainz's
    /// `website-default` lists them.
    pub release_groups: PagedList,
    pub works: PagedList,
}

impl MusicBrainzPerson {
    pub fn encode(self) -> Vec<u8> {
        let mut out = Vec::new();
        put_number(&mut out, u64::from(self.number));
        for list in [self.relationships, self.release_groups, self.works] {
            list.put(&mut out);
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Damaged> {
        let mut cursor = Cursor(bytes);
        Ok(Self {
            number: cursor.small()?,
            relationships: PagedList::read(&mut cursor)?,
            release_groups: PagedList::read(&mut cursor)?,
            works: PagedList::read(&mut cursor)?,
        })
    }
}

/// The value of a Discogs artist's key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DiscogsPerson {
    /// The artist's number in the artists file.
    pub number: u32,
    /// The masters and releases the artist has a part in.
    pub releases: PagedList,
}

impl DiscogsPerson {
    pub fn encode(self) -> Vec<u8> {
        let mut out = Vec::new();
        put_number(&mut out, u64::from(self.number));
        self.releases.put(&mut out);
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Damaged> {
        let mut cursor = Cursor(bytes);
        Ok(Self { number: cursor.small()?, releases: PagedList::read(&mut cursor)? })
    }
}

/// A document of the recordings file: the numbers of the releases the recording
/// is on, then what a search shows of the recording itself, a JSON object.
pub fn pack_recording(releases: &[u32], recording: &[u8]) -> Vec<u8> {
    let releases = encode_numbers(releases);
    let mut document = Vec::with_capacity(releases.len() + recording.len() + 2);
    put_number(&mut document, releases.len() as u64);
    document.extend_from_slice(&releases);
    document.extend_from_slice(recording);
    document
}

pub fn unpack_recording(document: &[u8]) -> Result<(Vec<u32>, &[u8]), Damaged> {
    let mut cursor = Cursor(document);
    let releases = decode_numbers(cursor.length_and_bytes()?)?;
    Ok((releases, cursor.0))
}

/// The 16 bytes of a MusicBrainz id in its written form.
pub fn mbid_bytes(mbid: &str) -> Option<[u8; 16]> {
    if mbid.len() != 36 {
        return None;
    }
    let mut bytes = [0u8; 16];
    let mut digits = mbid.bytes().enumerate().filter_map(|(at, byte)| {
        let dash = matches!(at, 8 | 13 | 18 | 23);
        (!dash || byte != b'-').then_some(byte)
    });
    for byte in &mut bytes {
        let high = char::from(digits.next()?).to_digit(16)?;
        let low = char::from(digits.next()?).to_digit(16)?;
        *byte = (high << 4 | low) as u8;
    }
    digits.next().is_none().then_some(bytes)
}

/// A MusicBrainz id as it is written.
pub fn mbid_text(bytes: &[u8; 16]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(36);
    for (at, byte) in bytes.iter().enumerate() {
        if matches!(at, 4 | 6 | 8 | 10) {
            text.push('-');
        }
        text.push(char::from(HEX[usize::from(byte >> 4)]));
        text.push(char::from(HEX[usize::from(byte & 15)]));
    }
    text
}

#[cfg(test)]
#[path = "format_tests.rs"]
mod tests;
