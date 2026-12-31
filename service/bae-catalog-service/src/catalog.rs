//! One version of a catalog as requests read it: its indexes, and how its keys,
//! documents and lists are read. The blocks read lately and the indexes of the
//! people files are kept by the service, for each version it has open.

use crate::format::{
    self, Chunk, Damaged, DocumentBlock, DocumentIndex, File, KeyIndex, Manifest, WordList,
};
use crate::serve::{Bucket, Failure, Host, Read, Service};
use crate::CatalogName;
use futures_util::future::try_join_all;
use std::collections::{HashMap, VecDeque};
use std::io::Read as _;
use std::ops::Range;
use std::sync::Arc;

/// Two blocks this close are read in one request, the bytes between them
/// with them: a request to storage costs more time than the bytes.
const GAP: u64 = 64 * 1024;

/// The bytes of unpacked blocks a version keeps.
const KEPT_BYTES: usize = 12 * 1024 * 1024;

/// The bytes of a documents file read at once while a long run of documents is
/// read a part at a time, unless one block is longer.
const RUN_READ: u64 = 1024 * 1024;

pub(crate) struct Catalog {
    name: CatalogName,
    bucket: Bucket,
    version: String,
    prefix: String,
    manifest: Manifest,
    documents: DocumentIndex,
    entries: DocumentIndex,
    recordings: Option<DocumentIndex>,
    keys: KeyIndex,
}

/// The indexes of the files a request about people reads.
pub(crate) struct People {
    keys: KeyIndex,
    documents: HashMap<File, DocumentIndex>,
}

/// The files of keys a request can look up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Keyed {
    /// The keys of releases, in [`File::Keys`] and [`File::Lists`].
    #[default]
    Releases,
    /// The keys of people, in [`File::PeopleKeys`] and [`File::PeopleLists`].
    People,
}

/// Where a block is: its file, and the offset of its packed bytes in the file.
type BlockAt = (File, u64);

/// A block, and when it was last read.
struct KeptBlock {
    bytes: Arc<[u8]>,
    used: u64,
}

/// The unpacked blocks of one version read lately, the least lately used
/// dropped first.
#[derive(Default)]
pub(crate) struct Blocks {
    kept: HashMap<BlockAt, KeptBlock>,
    bytes: usize,
    used: u64,
}

impl Blocks {
    pub(crate) fn get(&mut self, at: (File, u64)) -> Option<Arc<[u8]>> {
        self.used += 1;
        let block = self.kept.get_mut(&at)?;
        block.used = self.used;
        Some(Arc::clone(&block.bytes))
    }

    pub(crate) fn put(&mut self, at: (File, u64), bytes: Arc<[u8]>) {
        self.used += 1;
        self.bytes += bytes.len();
        if let Some(old) = self.kept.insert(at, KeptBlock { bytes, used: self.used }) {
            self.bytes -= old.bytes.len();
        }
        if self.bytes <= KEPT_BYTES {
            return;
        }
        let mut by_use: Vec<_> = self.kept.iter().map(|(at, block)| (block.used, *at)).collect();
        by_use.sort_unstable_by_key(|(used, _)| *used);
        for (_, at) in by_use {
            if self.bytes <= KEPT_BYTES / 4 * 3 {
                break;
            }
            if let Some(block) = self.kept.remove(&at) {
                self.bytes -= block.bytes.len();
            }
        }
    }
}

/// Blocks that are read together: the bytes from `start` to `end` of a file, and
/// the offset and length of each block in them.
struct Run {
    start: u64,
    end: u64,
    blocks: Vec<(u64, u32)>,
}

fn unpack(bytes: &[u8]) -> Result<Vec<u8>, Damaged> {
    let mut decoder = ruzstd::decoding::StreamingDecoder::new(bytes)
        .map_err(|error| Damaged(error.to_string()))?;
    let mut unpacked = Vec::new();
    decoder.read_to_end(&mut unpacked).map_err(|error| Damaged(error.to_string()))?;
    Ok(unpacked)
}

async fn whole<H: Host>(host: &H, bucket: &Bucket, key: String) -> Result<Vec<u8>, Failure> {
    Ok(host.read(Read { bucket: bucket.clone(), key, range: None }).await?)
}

/// The unpacked index of `file`.
async fn index<H: Host>(
    host: &H,
    bucket: &Bucket,
    prefix: &str,
    file: File,
) -> Result<Vec<u8>, Failure> {
    Ok(unpack(&whole(host, bucket, format::index_key(prefix, file)).await?)?)
}

impl Catalog {
    pub(crate) async fn open<H: Host>(
        host: &H,
        name: CatalogName,
        bucket: Bucket,
        version: String,
    ) -> Result<Self, Failure> {
        let prefix = format::version_prefix(name, &version);
        let manifest = whole(host, &bucket, format::manifest_key(&prefix)).await?;
        let manifest: Manifest = serde_json::from_slice(&manifest)
            .map_err(|error| Failure::Fault(format!("the manifest doesn't parse: {error}")))?;
        let index = |file: File| index(host, &bucket, &prefix, file);
        let has_recordings = manifest.files.contains_key(File::Recordings.name());
        let (documents, entries, keys, recordings) = futures_util::try_join!(
            index(File::Documents),
            index(File::Entries),
            index(File::Keys),
            async {
                match has_recordings {
                    true => index(File::Recordings).await.map(Some),
                    false => Ok(None),
                }
            },
        )?;
        Ok(Self {
            name,
            documents: DocumentIndex::decode(&documents)?,
            entries: DocumentIndex::decode(&entries)?,
            recordings: recordings.map(|bytes| DocumentIndex::decode(&bytes)).transpose()?,
            keys: KeyIndex::decode(&keys)?,
            bucket,
            version,
            prefix,
            manifest,
        })
    }

    pub(crate) fn name(&self) -> CatalogName {
        self.name
    }

    pub(crate) fn version(&self) -> &str {
        &self.version
    }

    pub(crate) fn is(&self, name: CatalogName, bucket: &Bucket, version: &str) -> bool {
        self.name == name && self.bucket == *bucket && self.version == version
    }

    /// Whether `other` is the same version of the same catalog, read from the
    /// same copy.
    pub(crate) fn same_version(&self, other: &Catalog) -> bool {
        other.is(self.name, &self.bucket, &self.version)
    }
}

/// One request's reads of a version.
pub(crate) struct Reader<'a, H> {
    service: &'a Service,
    catalog: &'a Catalog,
    /// The indexes of the people files, which a request about people reads with.
    people: Option<Arc<People>>,
    host: &'a H,
}

impl<'a, H: Host> Reader<'a, H> {
    pub(crate) fn new(service: &'a Service, catalog: &'a Catalog, host: &'a H) -> Self {
        Self { service, catalog, people: None, host }
    }

    pub(crate) fn host(&self) -> &'a H {
        self.host
    }

    pub(crate) fn run<'r>(&'r self, file: File, range: Range<u32>) -> DocumentRun<'r, 'a, H> {
        DocumentRun::new(self, file, range)
    }

    pub(crate) fn manifest(&self) -> &Manifest {
        &self.catalog.manifest
    }

    /// This request's reads with the indexes of the people files, which are
    /// read unless the service has them. A version without those files can't
    /// answer about people, which is a failure of the service and never an
    /// absence.
    ///
    /// Two requests may both read them, as two may both open a version. One of
    /// the two is kept.
    pub(crate) async fn with_people(&self) -> Result<Self, Failure> {
        let people = match self.service.kept_people(self.catalog) {
            Some(people) => people,
            None => {
                let read = Arc::new(self.read_people().await?);
                self.service.keep_people(self.catalog, read)
            }
        };
        let Self { service, catalog, host, .. } = *self;
        Ok(Self { service, catalog, people: Some(people), host })
    }

    async fn read_people(&self) -> Result<People, Failure> {
        let has = |file: File| self.catalog.manifest.files.contains_key(file.name());
        if !has(File::PeopleKeys) {
            return Err(Failure::Fault("the version has no files about people".to_string()));
        }
        let files: Vec<File> = File::ALL
            .into_iter()
            .filter(|&file| {
                matches!(
                    file,
                    File::Artists | File::Matches | File::Works | File::Performances | File::Pages
                ) && has(file)
            })
            .collect();
        let read = |file| index(self.host, &self.catalog.bucket, &self.catalog.prefix, file);
        let (keys, indexes) = futures_util::try_join!(
            read(File::PeopleKeys),
            try_join_all(files.iter().map(|&file| read(file))),
        )?;
        let documents = files
            .into_iter()
            .zip(indexes)
            .map(|(file, bytes)| Ok((file, DocumentIndex::decode(&bytes)?)))
            .collect::<Result<_, Damaged>>()?;
        Ok(People { keys: KeyIndex::decode(&keys)?, documents })
    }

    fn people(&self) -> Result<&People, Failure> {
        self.people
            .as_deref()
            .ok_or_else(|| Failure::Fault("the people indexes aren't read".to_string()))
    }

    fn document_index(&self, file: File) -> Result<&DocumentIndex, Failure> {
        let missing = || Failure::Fault(format!("the version has no {}", file.name()));
        match file {
            File::Documents => Ok(&self.catalog.documents),
            File::Entries => Ok(&self.catalog.entries),
            File::Recordings => self.catalog.recordings.as_ref().ok_or_else(missing),
            File::Artists | File::Matches | File::Works | File::Performances | File::Pages => {
                self.people()?.documents.get(&file).ok_or_else(missing)
            }
            File::Keys | File::Lists | File::PeopleKeys | File::PeopleLists => {
                Err(Failure::Fault(format!("{} holds no documents", file.name())))
            }
        }
    }

    /// The bytes of `length` at `offset` of `file`, which may be in more than
    /// one piece.
    async fn span(&self, file: File, offset: u64, length: u64) -> Result<Vec<u8>, Failure> {
        let piece = self.catalog.manifest.piece;
        let mut reads = Vec::new();
        let mut done = 0;
        while done < length {
            let at = offset + done;
            let within = at % piece;
            let take = (length - done).min(piece - within);
            let read = Read {
                bucket: self.catalog.bucket.clone(),
                key: format::piece_key(&self.catalog.prefix, file, at / piece),
                range: Some((within, take)),
            };
            reads.push(async move {
                let bytes = self.host.read(read).await?;
                match bytes.len() as u64 == take {
                    true => Ok(bytes),
                    false => Err(Failure::Fault(format!(
                        "storage gave {} bytes of {} for {take}",
                        bytes.len(),
                        file.name()
                    ))),
                }
            });
            done += take;
        }
        Ok(try_join_all(reads).await?.concat())
    }

    /// The unpacked blocks of `file` at each offset and length, in the order
    /// asked. Blocks that are near each other are read together.
    async fn blocks(&self, file: File, wanted: &[(u64, u32)]) -> Result<Vec<Arc<[u8]>>, Failure> {
        let mut found: HashMap<u64, Arc<[u8]>> = HashMap::new();
        let mut missing: Vec<(u64, u32)> = Vec::new();
        for &(offset, length) in wanted {
            match self.service.kept_block(self.catalog, (file, offset)) {
                Some(block) => {
                    found.insert(offset, block);
                }
                None => missing.push((offset, length)),
            }
        }
        missing.sort_unstable();
        missing.dedup();
        let mut runs: Vec<Run> = Vec::new();
        for (offset, length) in missing {
            let end = offset + u64::from(length);
            match runs.last_mut() {
                Some(run) if offset <= run.end + GAP => {
                    run.end = end.max(run.end);
                    run.blocks.push((offset, length));
                }
                _ => runs.push(Run { start: offset, end, blocks: vec![(offset, length)] }),
            }
        }
        let read = try_join_all(runs.into_iter().map(|Run { start, end, blocks }| async move {
            let bytes = self.span(file, start, end - start).await?;
            let mut unpacked = Vec::with_capacity(blocks.len());
            for (offset, length) in blocks {
                let from = (offset - start) as usize;
                let block: Arc<[u8]> = unpack(&bytes[from..from + length as usize])?.into();
                unpacked.push((offset, block));
            }
            Ok::<_, Failure>(unpacked)
        }))
        .await?;
        for (offset, block) in read.into_iter().flatten() {
            self.service.keep_block(self.catalog, (file, offset), Arc::clone(&block));
            found.insert(offset, block);
        }
        Ok(wanted.iter().map(|(offset, _)| Arc::clone(&found[offset])).collect())
    }

    /// Each key's value, or `None` for a key the data doesn't have.
    pub(crate) async fn values(
        &self,
        keyed: Keyed,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<Vec<u8>>>, Failure> {
        let (index, file) = match keyed {
            Keyed::Releases => (&self.catalog.keys, File::Keys),
            Keyed::People => (&self.people()?.keys, File::PeopleKeys),
        };
        let places: Vec<_> = keys.iter().map(|key| index.block_of(key)).collect();
        let wanted: Vec<(u64, u32)> = places.iter().copied().flatten().collect();
        let mut blocks = self.blocks(file, &wanted).await?.into_iter();
        keys.iter()
            .zip(places)
            .map(|(key, place)| {
                let Some(_) = place else { return Ok(None) };
                let block = blocks.next().ok_or_else(|| Damaged("a block is missing".into()))?;
                Ok(format::find_key(&block, key)?.map(<[u8]>::to_vec))
            })
            .collect()
    }

    /// The value of `key`, which the data may not have.
    pub(crate) async fn value(&self, keyed: Keyed, key: Vec<u8>) -> Result<Vec<u8>, Failure> {
        let value = self.values(keyed, std::slice::from_ref(&key)).await?.pop().flatten();
        value.ok_or(Failure::NotFound)
    }

    /// The documents of `file` with each number, in the order asked.
    pub(crate) async fn documents(
        &self,
        file: File,
        numbers: &[u32],
    ) -> Result<Vec<Vec<u8>>, Failure> {
        let index = self.document_index(file)?;
        let places =
            numbers.iter().map(|&number| index.block_of(number)).collect::<Result<Vec<_>, _>>()?;
        let wanted: Vec<(u64, u32)> =
            places.iter().map(|block| (block.offset, block.length)).collect();
        let blocks = self.blocks(file, &wanted).await?;
        numbers
            .iter()
            .zip(places)
            .zip(blocks)
            .map(|((&number, place), block)| {
                let position = (number - place.first) as usize;
                Ok(format::unpack_document(&block, position)?.to_vec())
            })
            .collect()
    }

    /// The one document of `file` numbered `number`.
    pub(crate) async fn document(&self, file: File, number: u32) -> Result<Vec<u8>, Failure> {
        let mut documents = self.documents(file, &[number]).await?;
        documents.pop().ok_or_else(|| Failure::Fault("no document was read".to_string()))
    }

    /// The document of `file` that the key finds, which the data may not have.
    pub(crate) async fn document_of(
        &self,
        keyed: Keyed,
        file: File,
        key: Vec<u8>,
    ) -> Result<Vec<u8>, Failure> {
        let value = self.value(keyed, key).await?;
        let numbers = format::decode_numbers(&value)?;
        let number = numbers.first().ok_or_else(|| Damaged("a key names no document".into()))?;
        self.document(file, *number).await
    }

    /// The unpacked chunks of a long list.
    pub(crate) async fn chunks(
        &self,
        keyed: Keyed,
        chunks: &[Chunk],
    ) -> Result<Vec<Arc<[u8]>>, Failure> {
        let file = match keyed {
            Keyed::Releases => File::Lists,
            Keyed::People => File::PeopleLists,
        };
        let wanted: Vec<(u64, u32)> =
            chunks.iter().map(|chunk| (chunk.offset, chunk.length)).collect();
        self.blocks(file, &wanted).await
    }

    /// The word lists of each key, `None` for a word the data doesn't have.
    pub(crate) async fn word_lists(
        &self,
        keyed: Keyed,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<WordList>>, Failure> {
        self.values(keyed, keys)
            .await?
            .into_iter()
            .map(|value| Ok(value.map(|value| WordList::decode(&value)).transpose()?))
            .collect()
    }
}

/// The documents of a file numbered within a range, a block at a time and in
/// order. The blocks are read a run at a time and not kept, so that a long
/// range takes the memory of one run.
pub(crate) struct DocumentRun<'r, 'a, H> {
    reader: &'r Reader<'a, H>,
    file: File,
    next: u32,
    end: u32,
    /// The bytes read, which start at `start` of the file.
    bytes: Vec<u8>,
    start: u64,
    /// The blocks of those bytes not yet given.
    blocks: VecDeque<DocumentBlock>,
}

impl<'r, 'a, H: Host> DocumentRun<'r, 'a, H> {
    fn new(reader: &'r Reader<'a, H>, file: File, range: Range<u32>) -> Self {
        Self {
            reader,
            file,
            next: range.start,
            end: range.end,
            bytes: Vec::new(),
            start: 0,
            blocks: VecDeque::new(),
        }
    }

    /// The documents of the range that the next block holds, or `None` after
    /// the last.
    pub(crate) async fn next(&mut self) -> Result<Option<Vec<Vec<u8>>>, Failure> {
        if self.next >= self.end {
            return Ok(None);
        }
        let index = self.reader.document_index(self.file)?;
        if self.blocks.is_empty() {
            let mut length = 0u64;
            let mut at = self.next;
            while at < self.end {
                let block = index.block_of(at)?;
                if !self.blocks.is_empty() && length + u64::from(block.length) > RUN_READ {
                    break;
                }
                length += u64::from(block.length);
                at = index.after(block)?;
                self.blocks.push_back(block);
            }
            self.start = self.blocks.front().map_or(0, |block| block.offset);
            self.bytes = self.reader.span(self.file, self.start, length).await?;
        }
        let block = self.blocks.pop_front().ok_or_else(|| Damaged("a block is missing".into()))?;
        let from = (block.offset - self.start) as usize;
        let unpacked = unpack(&self.bytes[from..from + block.length as usize])?;
        let end = index.after(block)?.min(self.end);
        let documents = (self.next..end)
            .map(|number| {
                format::unpack_document(&unpacked, (number - block.first) as usize)
                    .map(<[u8]>::to_vec)
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.next = end;
        Ok(Some(documents))
    }
}
