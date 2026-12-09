//! The audio of a library release, read where coven has it: the bytes of a
//! file as a [`bae_audio::ReadableFile`], with no copy of the file anywhere.

use crate::service::CueImageOpener;
use crate::types::CueAnalyzedAudioFile;
use crate::ImportError;
use bae_audio::ReadableFile;
use bae_records::Records;
use bae_store::{BlockingFileReader, FileStream};
use std::collections::HashMap;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Arc;

/// The bytes one read of coven's stream fetches, so the demuxer's many small
/// reads of a file's neighbouring bytes make one read of the stream.
const WINDOW: usize = 1024 * 1024;

/// A coven stream read as a file, from a thread of the blocking pool.
struct StreamFile {
    reader: BufReader<BlockingFileReader>,
    size: u64,
}

impl StreamFile {
    fn new(stream: &Arc<FileStream>, runtime: tokio::runtime::Handle) -> Self {
        Self {
            reader: BufReader::with_capacity(WINDOW, stream.blocking_reader(runtime)),
            size: stream.plaintext_size(),
        }
    }
}

impl ReadableFile for StreamFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.reader.read(buf)
    }

    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.reader.seek(to)
    }

    fn size(&self) -> std::io::Result<u64> {
        Ok(self.size)
    }
}

/// The audio files of a library release, opened through coven for the search
/// of each CUE image for where its tracks start.
pub(crate) struct LibraryImages {
    records: Records,
    /// One place, which each image's stream holds while the search reads it.
    /// The searches run one after the other.
    lease: coven::FileLease,
    runtime: tokio::runtime::Handle,
    /// The coven file of the release file each image path names.
    files: HashMap<PathBuf, coven::FileId>,
}

impl LibraryImages {
    pub(crate) fn new(
        records: Records,
        lease: coven::FileLease,
        runtime: tokio::runtime::Handle,
        files: HashMap<PathBuf, coven::FileId>,
    ) -> Self {
        Self { records, lease, runtime, files }
    }
}

impl CueImageOpener for LibraryImages {
    fn open_for_search(
        &self,
        image: &CueAnalyzedAudioFile,
    ) -> Result<[Box<dyn ReadableFile>; bae_audio::SEEK_LANDING_PLACES], ImportError> {
        let file = *self.files.get(&image.path).ok_or_else(|| ImportError::Internal {
            detail: format!(
                "a CUE sheet's audio at {} is none of the release's files",
                image.path.display()
            ),
        })?;
        // The stream keeps the lease's one place until it drops, and both
        // openings of the search read through it.
        let stream = self.runtime.block_on(bae_store::ReleaseFileSource::open(
            &self.records,
            file,
            &self.lease,
        ))?;
        let stream = Arc::new(stream);
        Ok([
            Box::new(StreamFile::new(&stream, self.runtime.clone())),
            Box::new(StreamFile::new(&stream, self.runtime.clone())),
        ])
    }
}
