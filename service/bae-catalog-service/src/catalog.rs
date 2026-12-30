//! One version of a catalog as requests read it: its indexes, and how its keys,
//! documents and lists are read. The blocks read lately are kept by the service,
//! for each version it has open.

use crate::format::{self, Chunk, Damaged, DocumentIndex, File, KeyIndex, Manifest, WordList};
use crate::serve::{Bucket, Failure, Host, Read, Service};
use crate::CatalogName;
use futures_util::future::try_join_all;
use std::collections::HashMap;
use std::io::Read as _;
use std::sync::Arc;

/// Two blocks this close are read in one request, the bytes between them
/// with them: a request to storage costs more time than the bytes.
const GAP: u64 = 64 * 1024;

/// The bytes of unpacked blocks a version keeps.
const KEPT_BYTES: usize = 12 * 1024 * 1024;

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
        let index = |file: File| {
            let key = format::index_key(&prefix, file);
            let bucket = &bucket;
            async move { Ok::<_, Failure>(unpack(&whole(host, bucket, key).await?)?) }
        };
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
    host: &'a H,
}

impl<'a, H: Host> Reader<'a, H> {
    pub(crate) fn new(service: &'a Service, catalog: &'a Catalog, host: &'a H) -> Self {
        Self { service, catalog, host }
    }

    pub(crate) fn manifest(&self) -> &Manifest {
        &self.catalog.manifest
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
    pub(crate) async fn values(&self, keys: &[Vec<u8>]) -> Result<Vec<Option<Vec<u8>>>, Failure> {
        let places: Vec<_> = keys.iter().map(|key| self.catalog.keys.block_of(key)).collect();
        let wanted: Vec<(u64, u32)> = places.iter().copied().flatten().collect();
        let mut blocks = self.blocks(File::Keys, &wanted).await?.into_iter();
        keys.iter()
            .zip(places)
            .map(|(key, place)| {
                let Some(_) = place else { return Ok(None) };
                let block = blocks.next().ok_or_else(|| Damaged("a block is missing".into()))?;
                Ok(format::find_key(&block, key)?.map(<[u8]>::to_vec))
            })
            .collect()
    }

    async fn value(&self, key: Vec<u8>) -> Result<Option<Vec<u8>>, Failure> {
        Ok(self.values(std::slice::from_ref(&key)).await?.pop().flatten())
    }

    /// The documents of `file` with each number, in the order asked.
    pub(crate) async fn documents(
        &self,
        file: File,
        numbers: &[u32],
    ) -> Result<Vec<Vec<u8>>, Failure> {
        let index = match file {
            File::Documents => &self.catalog.documents,
            File::Entries => &self.catalog.entries,
            File::Recordings => self
                .catalog
                .recordings
                .as_ref()
                .ok_or_else(|| Failure::Fault("the version has no recordings".to_string()))?,
            File::Keys | File::Lists => {
                return Err(Failure::Fault(format!("{} holds no documents", file.name())))
            }
        };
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

    /// The document that the key finds, which the data may not have.
    pub(crate) async fn document_of(&self, key: Vec<u8>) -> Result<Vec<u8>, Failure> {
        let value = self.value(key).await?.ok_or(Failure::NotFound)?;
        let numbers = format::decode_numbers(&value)?;
        let number = numbers.first().ok_or_else(|| Damaged("a key names no document".into()))?;
        let mut documents = self.documents(File::Documents, std::slice::from_ref(number)).await?;
        documents.pop().ok_or_else(|| Failure::Fault("no document was read".to_string()))
    }

    /// The unpacked chunks of a long list.
    pub(crate) async fn chunks(&self, chunks: &[Chunk]) -> Result<Vec<Arc<[u8]>>, Failure> {
        let wanted: Vec<(u64, u32)> =
            chunks.iter().map(|chunk| (chunk.offset, chunk.length)).collect();
        self.blocks(File::Lists, &wanted).await
    }

    /// The word lists of each key, `None` for a word the data doesn't have.
    pub(crate) async fn word_lists(
        &self,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Option<WordList>>, Failure> {
        self.values(keys)
            .await?
            .into_iter()
            .map(|value| Ok(value.map(|value| WordList::decode(&value)).transpose()?))
            .collect()
    }
}
