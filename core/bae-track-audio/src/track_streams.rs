//! Reading a track's stored audio for a caller outside playback, which serves
//! it to a client: a release file's bytes from its start, or the track decoded
//! from its first sample.

use crate::data_source::{AudioDataReader, CovenFileReader};
use crate::TrackDecode;
use bae_audio::sparse_buffer::SharedSparseBuffer;
use bae_diagnostics::Diagnostics;
use bae_types::resolved_track_audio::ResolvedTrackAudio;
use std::sync::Arc;

/// Opens the streams a client outside playback reads a track's stored audio
/// through, each in places of the installation's budget of open files.
#[derive(Clone)]
pub struct TrackStreams {
    release_files: Arc<dyn bae_store::ReleaseFileSource>,
    /// The installation's budget of open files, which each stream takes its
    /// places from.
    files: coven::FileBudget,
    /// Where a read that panicked is reported.
    diagnostics: Diagnostics,
}

impl TrackStreams {
    pub fn new(
        release_files: Arc<dyn bae_store::ReleaseFileSource>,
        files: coven::FileBudget,
        diagnostics: Diagnostics,
    ) -> Self {
        Self { release_files, files, diagnostics }
    }

    /// The coven file `file`'s bytes, `size` long, read into a buffer from the
    /// start. A fetch that storage's connection lost is asked for again until
    /// the caller drops or cancels the buffer, or no byte has come for 30
    /// seconds, and bae logs a read that fails for good with `file`. The read
    /// holds one place of the budget of open files until the caller drops the
    /// buffer.
    pub async fn open_release_file_stream(
        &self,
        file: coven::FileId,
        size: u64,
    ) -> SharedSparseBuffer {
        self.start_release_file_stream(file, size, bae_store::lease_one(&self.files).await)
    }

    /// Starts the stream that [`Self::open_release_file_stream`] returns, in
    /// a place of `lease`.
    fn start_release_file_stream(
        &self,
        file: coven::FileId,
        size: u64,
        lease: coven::FileLease,
    ) -> SharedSparseBuffer {
        let buffer = bae_audio::sparse_buffer::create_sparse_buffer(size);
        let reader: Box<dyn AudioDataReader> = Box::new(CovenFileReader::for_client(
            self.release_files.clone(),
            file,
            self.diagnostics.clone(),
            lease,
        ));
        reader.start_reading(
            buffer.clone(),
            Box::new(move |error| {
                tracing::warn!(%file, %error, "reading release file failed");
            }),
        );
        buffer
    }

    /// Open `audio`'s stream for one decode start to finish (a transcode): the
    /// track from its first sample, as playback decodes it from its start — the
    /// silence a CUE `PREGAP` generates, then each segment, pregap included,
    /// seeked the way playback seeks it. Positions in the served stream are
    /// then positions in the track's stream, which a remote renderer reports
    /// and seeks by. The decode opens one stream per file the segments read,
    /// each in a place the decode's lease took from the budget of open files
    /// in one wait; they close when the caller drops the decode. Fails when
    /// the track reads more files than the budget has places.
    pub async fn open_track_decode(
        &self,
        audio: &ResolvedTrackAudio,
    ) -> Result<TrackDecode, coven::LeaseTooLarge> {
        let files: std::collections::HashSet<&str> =
            audio.segments.iter().map(|segment| segment.file_id.as_str()).collect();
        let lease = self.files.lease(files.len()).await?;
        let mut streams: std::collections::HashMap<String, SharedSparseBuffer> =
            std::collections::HashMap::new();
        let decode = crate::track_stream_decode(audio, |segment| {
            streams
                .entry(segment.file_id.clone())
                .or_insert_with(|| {
                    self.start_release_file_stream(segment.file, segment.file_size, lease.clone())
                })
                .clone()
        });
        Ok(TrackDecode::new(
            decode,
            audio.sample_rate.get(),
            audio.channels.get(),
            self.diagnostics.clone(),
        ))
    }
}
