//! What a playback file's buffer holds and fetches, as a pure policy.
//!
//! A file is a row of chunks, [`CHUNK_SIZE`] bytes each (coven's chunk size).
//! [`BufferPolicy`] knows which chunk numbers the buffer holds, where each
//! reader is, and which fetches are in flight. It does no I/O and touches no
//! bytes: [`BufferPolicy::step`] takes one [`Event`] and returns the
//! [`Action`]s the buffer carries out (fetch these chunks, store these landed
//! chunks, drop those, wake the readers).
//!
//! The policy keeps, for each reader, the chunks within one window behind it and
//! up to the high mark ahead of it, plus the file's head, the file's end when
//! playback pinned it, and a hinted run until a reader reaches it. A fetch
//! starts when a reader's contiguous bytes ahead fall below the low mark and
//! runs, one run at a time, until the reader has the high mark ahead. A reader
//! that has no track end yet (its decoder is still probing the file's header)
//! gets one window ahead, no more: the decoder usually seeks away from the
//! header, and read-ahead there would be fetched for nothing.
//!
//! A seek replaces its decoder, and the new decoder's reader reads the file's
//! header, and for some formats its end, before it jumps to where it plays. The
//! seek tells the buffer ([`Event::Seek`]) and, once the new decoder is ready to
//! play, that it is done ([`Event::SeekDone`]); the chunks a reader that closes
//! in between kept stay kept, so the seek finds what the buffer held. A reader
//! that closes with no seek under way leaves nothing.
//!
//! Memory is bounded: at most `behind + high` chunks for each reader and for the
//! last closed one, plus the head, the pinned end and the hinted runs.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// The size of one chunk, coven's: the unit the buffer holds, fetches and drops.
pub(crate) const CHUNK_SIZE: u64 = coven::CHUNK_SIZE as u64;

/// A reader of the buffer, by the id the buffer minted for it.
pub(crate) type ReaderId = u64;

/// The sizes the policy works to, in chunks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Shape {
    /// The most chunks one fetch covers: one window.
    run: u64,
    /// How far behind a reader the buffer keeps chunks: one window.
    behind: u64,
    /// A reader with fewer contiguous chunks than this ahead of it starts a fetch.
    low: u64,
    /// A fetch runs until the reader has this many chunks ahead (eight windows).
    high: u64,
    /// The file's first chunks, never dropped: the first window and one AVIO
    /// buffer past it.
    head: u64,
    /// The file's length in chunks.
    total: u64,
}

impl Shape {
    /// The shape for a file of `total` chunks fetched `window` bytes at a time.
    fn new(total: u64, window: u64) -> Self {
        let window_chunks = window.div_ceil(CHUNK_SIZE).max(1);
        Self {
            run: window_chunks,
            behind: window_chunks,
            low: window_chunks,
            high: 8 * window_chunks,
            head: window.saturating_add(crate::AVIO_BUFFER_SIZE as u64).div_ceil(CHUNK_SIZE),
            total,
        }
    }

    /// Chunks one reader keeps at most: behind it and up to the high mark.
    #[cfg(test)]
    pub(crate) fn per_reader(&self) -> u64 {
        self.behind + self.high
    }
}

/// Why a run is fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FetchKind {
    /// A reader needs the bytes, now or soon. One demand fetch runs at a time.
    Demand,
    /// Playback asked for the run ahead of any reader (a decode's start window,
    /// the file's end). A failed hint fetch is forgotten, and the demand
    /// fetches what a reader needs.
    Hint,
}

/// A run of chunks to fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FetchRun {
    pub(crate) chunks: Range<u64>,
    pub(crate) kind: FetchKind,
}

/// What happened to the buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event<Payload = ()> {
    /// The fill's window is `window` bytes: the policy works to it from now on.
    Window { window: u64 },
    /// A reader is at chunk `at`, after a read or a seek. The first one opens
    /// the reader.
    Moved { reader: ReaderId, at: u64 },
    /// A read served these chunks and left the reader at chunk `at`.
    Read { reader: ReaderId, chunks: Range<u64>, at: u64 },
    /// A reader at chunk `at` plays until chunk `end` (exclusive), where its
    /// track ends.
    Ceiling { reader: ReaderId, at: u64, end: u64 },
    /// A seek is replacing the decoder of the buffer's reader. A reader that
    /// closes while a seek is replacing decoders leaves its chunks kept.
    Seek,
    /// A seek's new decoder is ready to play, or the seek ended: one seek less
    /// is replacing decoders.
    SeekDone,
    /// A reader is gone.
    Closed { reader: ReaderId },
    /// Playback expects a reader to jump to `chunks` soon: fetch them, and
    /// keep them until a reader reaches them.
    Hint { chunks: Range<u64> },
    /// Playback expects the demuxer to read the file's end: fetch `chunks` and
    /// keep them for as long as the file is open.
    PinEnd { chunks: Range<u64> },
    /// The fetch of `run` landed.
    FetchLanded { run: Range<u64>, data: Payload },
    /// The fetch of `run` failed.
    FetchFailed { run: Range<u64> },
    /// The source that ran the fetches in flight ended, and with it each of
    /// them. The buffer keeps what it held, and another source is about to
    /// take the fetches the policy asks for now.
    Interrupted,
    /// The buffer lost everything it held and every fetch it had asked for (a
    /// panic left its bytes unsound).
    Lost,
}

/// What the buffer carries out for an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Action<Payload = ()> {
    Fetch(FetchRun),
    /// Keep these chunks of the fetch that just landed.
    Store {
        chunks: Range<u64>,
        fetch_start: u64,
        data: Payload,
    },
    /// Remove these held chunks.
    Drop(Range<u64>),
    /// Chunks arrived: readers waiting for bytes look again.
    WakeReaders,
}

#[derive(Debug, Clone)]
struct ReaderState {
    at: u64,
    /// Where the reader's track ends, in chunks, once its decoder knows.
    ceiling_end: Option<u64>,
    /// A fetch for this reader started and has not yet reached its end.
    filling: bool,
}

/// The policy's state. See the module docs.
#[derive(Debug)]
pub(crate) struct BufferPolicy {
    shape: Shape,
    held: BTreeSet<u64>,
    readers: BTreeMap<ReaderId, ReaderState>,
    in_flight: Vec<FetchRun>,
    hints: Vec<Range<u64>>,
    end: Option<Range<u64>>,
    /// What the reader that closed during a seek kept, until the seek's new
    /// decoder is ready to play: the new reader reads the header at the file's
    /// start (and for some formats its end) before it jumps, and finds the chunks
    /// the seek bar showed as buffered. The seek says it replaces the decoder; the
    /// policy does not guess which reader replaces which.
    retained: Option<Range<u64>>,
    /// How many seeks are replacing decoders: while any is, a reader that closes
    /// leaves its chunks in `retained`.
    seeks: u32,
}

impl BufferPolicy {
    pub(crate) fn new(total_bytes: u64, window: u64) -> Self {
        Self {
            shape: Shape::new(total_bytes.div_ceil(CHUNK_SIZE), window),
            held: BTreeSet::new(),
            readers: BTreeMap::new(),
            in_flight: Vec::new(),
            hints: Vec::new(),
            end: None,
            retained: None,
            seeks: 0,
        }
    }

    /// Take `event` and say what the buffer does about it.
    pub(crate) fn step<Payload: Copy>(&mut self, event: Event<Payload>) -> Vec<Action<Payload>> {
        let mut actions = Vec::new();
        match event {
            Event::Window { window } => {
                self.shape = Shape::new(self.shape.total, window);
            }
            Event::Moved { reader, at } => {
                if !self.move_reader(reader, at) {
                    return actions;
                }
            }
            Event::Read { reader, chunks, at } => {
                let hint_count = self.hints.len();
                self.hints.retain(|hint| hint.end <= chunks.start || chunks.end <= hint.start);
                if !self.move_reader(reader, at) && self.hints.len() == hint_count {
                    return actions;
                }
            }
            Event::Ceiling { reader, at, end } => {
                self.readers
                    .entry(reader)
                    .or_insert(ReaderState { at, ceiling_end: None, filling: false })
                    .ceiling_end = Some(end);
            }
            Event::Seek => self.seeks += 1,
            Event::SeekDone => {
                self.seeks = self.seeks.saturating_sub(1);
                if self.seeks == 0 {
                    self.retained = None;
                }
            }
            Event::Closed { reader } => {
                if let Some(closed) = self.readers.remove(&reader) {
                    self.retained = (self.seeks > 0).then(|| self.reader_keep(&closed));
                }
            }
            Event::Hint { chunks } => {
                let chunks = self.clamped(chunks);
                if !chunks.is_empty() {
                    self.hints.push(chunks.clone());
                    self.fetch_missing(chunks, &mut actions);
                }
            }
            Event::PinEnd { chunks } => {
                let chunks = self.clamped(chunks);
                if !chunks.is_empty() {
                    self.end = Some(chunks.clone());
                    self.fetch_missing(chunks, &mut actions);
                }
            }
            Event::FetchLanded { run, data } => self.land(run, data, &mut actions),
            Event::FetchFailed { run } => {
                if let Some(index) = self.in_flight.iter().position(|f| f.chunks == run) {
                    let failed = self.in_flight.remove(index);
                    if failed.kind == FetchKind::Hint {
                        self.hints.retain(|hint| *hint != failed.chunks);
                    }
                }
            }
            Event::Interrupted => {
                self.in_flight.clear();
                let expected: Vec<Range<u64>> =
                    self.hints.iter().chain(&self.end).cloned().collect();
                for chunks in expected {
                    self.fetch_missing(chunks, &mut actions);
                }
            }
            Event::Lost => {
                // Fetches in flight are forgotten with the chunks: whatever
                // lands later is kept only if a reader wants it, and the
                // readers' chunks are fetched again.
                self.in_flight.clear();
                let lost = std::mem::take(&mut self.held);
                actions.extend(runs(lost.into_iter()).into_iter().map(Action::Drop));
            }
        }
        self.drop_unkept(&mut actions);
        self.fetch_for_readers(&mut actions);
        actions
    }

    /// The runs of chunks held, ascending and none touching.
    pub(crate) fn held_runs(&self) -> Vec<Range<u64>> {
        runs(self.held.iter().copied())
    }

    /// How many chunks are held.
    pub(crate) fn held_count(&self) -> u64 {
        self.held.len() as u64
    }

    /// How many readers the policy knows.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub(crate) fn reader_count(&self) -> usize {
        self.readers.len()
    }

    /// The runs of chunks the policy keeps now, for the checks of its tests.
    #[cfg(test)]
    pub(crate) fn keep_set(&self) -> Vec<Range<u64>> {
        self.keep_ranges()
    }

    #[cfg(test)]
    pub(crate) fn reader_at(&self, reader: ReaderId) -> u64 {
        self.readers[&reader].at
    }

    #[cfg(test)]
    pub(crate) fn shape(&self) -> Shape {
        self.shape
    }

    #[cfg(test)]
    pub(crate) fn pinned_end_len(&self) -> u64 {
        self.end.as_ref().map_or(0, |end| end.end - end.start)
    }

    #[cfg(test)]
    pub(crate) fn retained_len(&self) -> u64 {
        self.retained.as_ref().map_or(0, |kept| kept.end - kept.start)
    }

    #[cfg(test)]
    pub(crate) fn hinted_len(&self) -> u64 {
        self.hints.iter().map(|hint| hint.end - hint.start).sum()
    }

    fn clamped(&self, chunks: Range<u64>) -> Range<u64> {
        chunks.start.min(self.shape.total)..chunks.end.min(self.shape.total)
    }

    /// Where the fetch for `reader` stops: the high mark ahead of it, or its
    /// track's end when that is nearer. A reader with no track end, or past it
    /// (a decoder reading the frame that straddles the boundary), gets one
    /// window.
    fn reader_end(&self, reader: &ReaderState) -> u64 {
        let reach = match reader.ceiling_end {
            Some(end) if reader.at < end => end.min(reader.at + self.shape.high),
            _ => reader.at + self.shape.low,
        };
        reach.min(self.shape.total)
    }

    /// The chunks kept for `reader`: the window behind it and up to the high
    /// mark ahead.
    fn reader_keep(&self, reader: &ReaderState) -> Range<u64> {
        reader.at.saturating_sub(self.shape.behind)
            ..(reader.at + self.shape.high).min(self.shape.total)
    }

    /// The chunks the policy keeps, as runs that may overlap.
    fn keep_ranges(&self) -> Vec<Range<u64>> {
        let shape = &self.shape;
        let mut keep = Vec::new();
        keep.push(0..shape.head.min(shape.total));
        keep.extend(self.end.clone());
        keep.extend(self.hints.iter().cloned());
        keep.extend(self.readers.values().map(|reader| self.reader_keep(reader)));
        keep.extend(self.retained.clone());
        keep
    }

    fn move_reader(&mut self, reader: ReaderId, at: u64) -> bool {
        match self.readers.get_mut(&reader) {
            Some(state) if state.at == at => return false,
            Some(state) => state.at = at,
            None => {
                self.readers.insert(reader, ReaderState { at, ceiling_end: None, filling: false });
            }
        }
        true
    }

    fn drop_unkept<Payload>(&mut self, actions: &mut Vec<Action<Payload>>) {
        let keep = self.keep_ranges();
        let doomed: Vec<u64> = self
            .held
            .iter()
            .copied()
            .filter(|chunk| !keep.iter().any(|range| range.contains(chunk)))
            .collect();
        for chunk in &doomed {
            self.held.remove(chunk);
        }
        actions.extend(runs(doomed.into_iter()).into_iter().map(Action::Drop));
    }

    fn land<Payload: Copy>(
        &mut self,
        run: Range<u64>,
        data: Payload,
        actions: &mut Vec<Action<Payload>>,
    ) {
        if let Some(index) = self.in_flight.iter().position(|f| f.chunks == run) {
            self.in_flight.remove(index);
        }
        let keep = self.keep_ranges();
        let fetch_start = run.start;
        let stored: Vec<u64> = run
            .filter(|chunk| keep.iter().any(|range| range.contains(chunk)))
            .filter(|chunk| self.held.insert(*chunk))
            .collect();
        let stored = runs(stored.into_iter());
        if !stored.is_empty() {
            actions.extend(stored.into_iter().map(|chunks| Action::Store {
                chunks,
                fetch_start,
                data,
            }));
            actions.push(Action::WakeReaders);
        }
    }

    fn in_flight_has(&self, chunk: u64) -> bool {
        self.in_flight.iter().any(|fetch| fetch.chunks.contains(&chunk))
    }

    /// Fetch the chunks of `chunks` nobody holds or is fetching, each
    /// contiguous stretch as one run.
    fn fetch_missing<Payload>(&mut self, chunks: Range<u64>, actions: &mut Vec<Action<Payload>>) {
        let missing: Vec<u64> = chunks
            .filter(|chunk| !self.held.contains(chunk) && !self.in_flight_has(*chunk))
            .collect();
        for chunks in runs(missing.into_iter()) {
            let fetch = FetchRun { chunks, kind: FetchKind::Hint };
            self.in_flight.push(fetch.clone());
            actions.push(Action::Fetch(fetch));
        }
    }

    /// Start the next demand fetch, if a reader needs one and none runs. The
    /// most-behind reader goes first: it is the playing track, and a reader
    /// ahead of it is a gapless preload.
    fn fetch_for_readers<Payload>(&mut self, actions: &mut Vec<Action<Payload>>) {
        if self.in_flight.iter().any(|fetch| fetch.kind == FetchKind::Demand) {
            return;
        }
        let mut order: Vec<(u64, ReaderId)> =
            self.readers.iter().map(|(id, reader)| (reader.at, *id)).collect();
        order.sort_unstable();
        for (at, id) in order {
            let end = self.reader_end(&self.readers[&id]);
            let Some(gap) = (at..end).find(|chunk| !self.held.contains(chunk)) else {
                self.readers.get_mut(&id).expect("a reader of the order").filling = false;
                continue;
            };
            let low = self.shape.low;
            let reader = self.readers.get_mut(&id).expect("a reader of the order");
            if !reader.filling && gap - at < low {
                reader.filling = true;
            }
            if !reader.filling {
                continue;
            }
            let Some(start) =
                (gap..end).find(|chunk| !self.held.contains(chunk) && !self.in_flight_has(*chunk))
            else {
                continue;
            };
            let limit = end.min(start + self.shape.run);
            let stop = (start..limit)
                .find(|chunk| self.held.contains(chunk) || self.in_flight_has(*chunk))
                .unwrap_or(limit);
            let fetch = FetchRun { chunks: start..stop, kind: FetchKind::Demand };
            self.in_flight.push(fetch.clone());
            actions.push(Action::Fetch(fetch));
            return;
        }
    }
}

/// `chunks`, ascending, as runs of consecutive numbers.
fn runs(chunks: impl Iterator<Item = u64>) -> Vec<Range<u64>> {
    let mut runs: Vec<Range<u64>> = Vec::new();
    for chunk in chunks {
        match runs.last_mut() {
            Some(last) if last.end == chunk => last.end += 1,
            _ => runs.push(chunk..chunk + 1),
        }
    }
    runs
}

#[cfg(test)]
#[path = "buffer_policy_tests.rs"]
mod tests;
