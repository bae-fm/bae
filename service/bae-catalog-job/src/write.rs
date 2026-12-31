//! Writes one version of a catalog: its files, cut into pieces as they are
//! stored, their indexes and the manifest.

use crate::{files, BuildError};
use bae_catalog_service::format::{
    self, Chunk, DocumentIndex, FieldStats, File, KeyIndex, Kind, Manifest, PagedList, Posting,
    WordList, CHUNK_POSTINGS, DOCUMENT_BLOCK, KEY_BLOCK, LONG_LIST, PAGE,
};
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// The zstd level of the files. Higher levels take far longer to build and
/// make the files little smaller.
const LEVEL: i32 = 12;

/// How many blocks are compressed at once.
const BATCH: usize = 256;

fn compress(bytes: &[u8]) -> Result<Vec<u8>, BuildError> {
    zstd::bulk::compress(bytes, LEVEL).map_err(BuildError::Compress)
}

fn compress_all(blocks: &[Vec<u8>]) -> Result<Vec<Vec<u8>>, BuildError> {
    blocks.par_iter().map(|block| compress(block)).collect()
}

/// A file written as pieces of one size.
struct Pieces {
    directory: PathBuf,
    file: File,
    size: u64,
    written: u64,
    open: Option<std::fs::File>,
}

impl Pieces {
    fn new(directory: &Path, file: File, size: u64) -> Self {
        Self { directory: directory.to_path_buf(), file, size, written: 0, open: None }
    }

    fn append(&mut self, mut bytes: &[u8]) -> Result<(), BuildError> {
        while !bytes.is_empty() {
            let within = self.written % self.size;
            if within == 0 {
                let name = format!("{}.{}", self.file.name(), self.written / self.size);
                self.open = Some(files::create(&self.directory.join(name))?);
            }
            let take = bytes.len().min((self.size - within) as usize);
            let (now, later) = bytes.split_at(take);
            if let Some(open) = &mut self.open {
                open.write_all(now).map_err(BuildError::Write)?;
            }
            self.written += take as u64;
            bytes = later;
        }
        Ok(())
    }
}

/// The version being written.
pub(crate) struct Version {
    directory: PathBuf,
    piece: u64,
    files: BTreeMap<String, u64>,
    /// Each word field's statistics, by the key kind's letter.
    fields: BTreeMap<char, FieldStats>,
}

impl Version {
    pub(crate) fn create(directory: &Path, piece: u64) -> Result<Self, BuildError> {
        files::create_directory(directory)?;
        Ok(Self {
            directory: directory.to_path_buf(),
            piece,
            files: BTreeMap::new(),
            fields: BTreeMap::new(),
        })
    }

    pub(crate) fn documents(&self, file: File) -> Documents {
        Documents {
            pieces: Pieces::new(&self.directory, file, self.piece),
            pending: Vec::new(),
            pending_bytes: 0,
            blocks: Vec::new(),
            counts: Vec::new(),
            index: Vec::new(),
            added: 0,
        }
    }

    fn put_index(&mut self, file: File, index: &[u8]) -> Result<(), BuildError> {
        let path = self.directory.join(format!("{}.index", file.name()));
        files::write(&path, &compress(index)?)
    }

    pub(crate) fn finish_documents(&mut self, mut documents: Documents) -> Result<(), BuildError> {
        documents.cut();
        documents.flush()?;
        let file = documents.pieces.file;
        self.files.insert(file.name().to_string(), documents.pieces.written);
        self.put_index(file, &DocumentIndex::encode(&documents.index))
    }

    /// Write `keys` into the keys file `keys_file` and their long word lists
    /// into `lists_file`.
    pub(crate) fn finish_keys(
        &mut self,
        keys: Keys,
        keys_file: File,
        lists_file: File,
    ) -> Result<(), BuildError> {
        let mut writer = KeyWriter {
            keys: Pieces::new(&self.directory, keys_file, self.piece),
            lists: Pieces::new(&self.directory, lists_file, self.piece),
            block: Vec::new(),
            first: Vec::new(),
            last: Vec::new(),
            queued: Vec::new(),
            index: Vec::new(),
        };
        // The kinds in the order of their letters, which lead the keys.
        let mut kinds: Vec<(Kind, Entries)> = keys.kinds.into_iter().collect();
        kinds.sort_by_key(|(kind, _)| kind.letter());
        for (kind, entries) in kinds {
            match entries {
                Entries::Numbers(entries) => writer.numbers(kind, entries)?,
                Entries::Values(entries) => writer.values(kind, entries)?,
                Entries::Words(words) => {
                    self.fields.insert(kind.letter(), words.stats());
                    writer.words(kind, words)?;
                }
            }
        }
        writer.cut();
        writer.flush()?;
        self.files.insert(keys_file.name().to_string(), writer.keys.written);
        self.files.insert(lists_file.name().to_string(), writer.lists.written);
        self.put_index(keys_file, &KeyIndex::encode(&writer.index))
    }

    /// Write the manifest, which completes the version.
    pub(crate) fn finish(self) -> Result<(), BuildError> {
        let manifest = Manifest { piece: self.piece, files: self.files, fields: self.fields };
        let manifest = serde_json::to_vec(&manifest).map_err(BuildError::Json)?;
        files::write(&self.directory.join("manifest.json"), &manifest)
    }
}

/// A documents file being written, its documents added in the order of their
/// numbers.
pub(crate) struct Documents {
    pieces: Pieces,
    pending: Vec<Vec<u8>>,
    pending_bytes: usize,
    /// Blocks not yet compressed, and each one's count of documents.
    blocks: Vec<Vec<u8>>,
    counts: Vec<u32>,
    /// Each written block's count of documents and length.
    index: Vec<(u32, u32)>,
    added: u32,
}

impl Documents {
    /// The number the next document added has.
    pub(crate) fn next_number(&self) -> u32 {
        self.added
    }

    /// Add the entries of a list, [`PAGE`] to a document.
    pub(crate) fn add_list(&mut self, entries: &[Vec<u8>]) -> Result<PagedList, BuildError> {
        let list = PagedList { first: self.added, entries: entries.len() as u32 };
        for page in entries.chunks(PAGE) {
            self.add(format::pack_entries(page))?;
        }
        Ok(list)
    }

    pub(crate) fn add(&mut self, document: Vec<u8>) -> Result<(), BuildError> {
        self.added += 1;
        self.pending_bytes += document.len();
        self.pending.push(document);
        if self.pending_bytes >= DOCUMENT_BLOCK {
            self.cut();
        }
        if self.blocks.len() >= BATCH {
            self.flush()?;
        }
        Ok(())
    }

    fn cut(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        self.counts.push(self.pending.len() as u32);
        self.blocks.push(format::pack_documents(&self.pending));
        self.pending.clear();
        self.pending_bytes = 0;
    }

    fn flush(&mut self) -> Result<(), BuildError> {
        for (block, count) in compress_all(&self.blocks)?.into_iter().zip(&self.counts) {
            self.index.push((*count, block.len() as u32));
            self.pieces.append(&block)?;
        }
        self.blocks.clear();
        self.counts.clear();
        Ok(())
    }
}

/// The releases a word of one field finds.
#[derive(Default)]
pub(crate) struct Words {
    lists: HashMap<Box<str>, Vec<Posting>>,
    documents: u64,
    total: u64,
}

impl Words {
    /// Add the field's words of `document`, which is higher than each one
    /// added before.
    fn add(&mut self, document: u32, words: Vec<String>) {
        if words.is_empty() {
            return;
        }
        self.documents += 1;
        self.total += words.len() as u64;
        let length = words.len().min(255) as u8;
        for word in words {
            let word = bae_catalog_service::text::bounded(&word);
            let list = match self.lists.get_mut(word) {
                Some(list) => list,
                None => self.lists.entry(word.into()).or_default(),
            };
            match list.last_mut() {
                Some(last) if last.document == document => {
                    last.times = last.times.saturating_add(1);
                }
                _ => list.push(Posting { document, length, times: 1 }),
            }
        }
    }

    fn stats(&self) -> FieldStats {
        let mean_length = match self.documents {
            0 => 0.0,
            documents => self.total as f64 / documents as f64,
        };
        FieldStats { documents: self.documents, mean_length }
    }
}

/// A key and one of the fixed-size parts of its value.
type Part = (Box<[u8]>, Box<[u8]>);

/// The keys of one kind, as they are gathered.
enum Entries {
    /// A key and one of the numbers its value holds.
    Numbers(Vec<(Box<[u8]>, u32)>),
    Values(Vec<Part>),
    Words(Words),
}

/// The keys of a version, gathered in any order.
#[derive(Default)]
pub(crate) struct Keys {
    kinds: HashMap<Kind, Entries>,
}

impl Keys {
    /// Have the key of `kind` and `value` name `number`.
    pub(crate) fn number(&mut self, kind: Kind, value: &[u8], number: u32) {
        let entries = self.kinds.entry(kind).or_insert_with(|| Entries::Numbers(Vec::new()));
        match entries {
            Entries::Numbers(entries) => entries.push((value.into(), number)),
            Entries::Values(_) | Entries::Words(_) => unreachable!("{kind:?} holds numbers"),
        }
    }

    /// Have the key of `kind` and `value` hold `part`.
    pub(crate) fn part(&mut self, kind: Kind, value: &[u8], part: &[u8]) {
        let entries = self.kinds.entry(kind).or_insert_with(|| Entries::Values(Vec::new()));
        match entries {
            Entries::Values(entries) => entries.push((value.into(), part.into())),
            Entries::Numbers(_) | Entries::Words(_) => unreachable!("{kind:?} holds values"),
        }
    }

    /// The words of the field of `kind` in `document`. Each field's documents
    /// are added in the order of their numbers.
    pub(crate) fn words(&mut self, kind: Kind, document: u32, words: Vec<String>) {
        let entries = self.kinds.entry(kind).or_insert_with(|| Entries::Words(Words::default()));
        match entries {
            Entries::Words(entries) => entries.add(document, words),
            Entries::Numbers(_) | Entries::Values(_) => unreachable!("{kind:?} holds words"),
        }
    }
}

struct KeyWriter {
    keys: Pieces,
    lists: Pieces,
    block: Vec<u8>,
    first: Vec<u8>,
    last: Vec<u8>,
    /// Blocks not yet compressed, each with its first key.
    queued: Vec<(Vec<u8>, Vec<u8>)>,
    /// Each written block's first key and length.
    index: Vec<(Vec<u8>, u32)>,
}

impl KeyWriter {
    /// Add a key, which is after each one added before.
    fn add(&mut self, key: Vec<u8>, value: &[u8]) -> Result<(), BuildError> {
        if self.block.len() >= KEY_BLOCK {
            self.cut();
        }
        if self.queued.len() >= BATCH {
            self.flush()?;
        }
        if self.block.is_empty() {
            self.first.clone_from(&key);
            self.last.clear();
        }
        format::append_key(&mut self.block, &self.last, &key, value);
        self.last = key;
        Ok(())
    }

    fn cut(&mut self) {
        if !self.block.is_empty() {
            self.queued.push((std::mem::take(&mut self.first), std::mem::take(&mut self.block)));
        }
    }

    fn flush(&mut self) -> Result<(), BuildError> {
        let blocks: Vec<Vec<u8>> =
            self.queued.iter_mut().map(|(_, block)| std::mem::take(block)).collect();
        for (block, (first, _)) in compress_all(&blocks)?.into_iter().zip(self.queued.drain(..)) {
            self.index.push((first, block.len() as u32));
            self.keys.append(&block)?;
        }
        Ok(())
    }

    fn numbers(
        &mut self,
        kind: Kind,
        mut entries: Vec<(Box<[u8]>, u32)>,
    ) -> Result<(), BuildError> {
        entries.par_sort_unstable();
        entries.dedup();
        for group in entries.chunk_by(|a, b| a.0 == b.0) {
            let numbers: Vec<u32> = group.iter().map(|(_, number)| *number).collect();
            self.add(kind.key(&group[0].0), &format::encode_numbers(&numbers))?;
        }
        Ok(())
    }

    fn values(&mut self, kind: Kind, mut entries: Vec<Part>) -> Result<(), BuildError> {
        entries.par_sort_unstable();
        entries.dedup();
        for group in entries.chunk_by(|a, b| a.0 == b.0) {
            let value: Vec<u8> = group.iter().flat_map(|(_, part)| part.iter().copied()).collect();
            self.add(kind.key(&group[0].0), &value)?;
        }
        Ok(())
    }

    fn words(&mut self, kind: Kind, words: Words) -> Result<(), BuildError> {
        let mut lists: Vec<(Box<str>, Vec<Posting>)> = words.lists.into_iter().collect();
        lists.par_sort_unstable_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        for (word, postings) in lists {
            let count = postings.len() as u32;
            let encoded = format::encode_postings(&postings);
            let list = if encoded.len() < LONG_LIST {
                WordList::Short { count, postings: encoded }
            } else {
                let parts: Vec<Vec<u8>> =
                    postings.chunks(CHUNK_POSTINGS).map(format::encode_postings).collect();
                let chunks = compress_all(&parts)?
                    .into_iter()
                    .zip(postings.chunks(CHUNK_POSTINGS))
                    .map(|(chunk, held)| {
                        let at = Chunk {
                            first: held[0].document,
                            offset: self.lists.written,
                            length: chunk.len() as u32,
                        };
                        self.lists.append(&chunk)?;
                        Ok(at)
                    })
                    .collect::<Result<_, BuildError>>()?;
                WordList::Long { count, chunks }
            };
            self.add(kind.key(word.as_bytes()), &list.encode())?;
        }
        Ok(())
    }
}
