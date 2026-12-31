use super::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;

const C: u64 = CHUNK_SIZE;
/// The window the tests' policies work to, in chunks.
const WINDOW: u64 = 4;
/// The file's length in chunks, its last chunk short.
const TOTAL_CHUNKS: u64 = 200;
const TOTAL_BYTES: u64 = TOTAL_CHUNKS * C - 1_000;

/// The file's length in bytes of chunk `chunk`.
fn chunk_bytes(chunk: u64) -> usize {
    ((chunk + 1) * C).min(TOTAL_BYTES).saturating_sub(chunk * C) as usize
}

/// A policy with a model of the store its actions drive and of the fetches the
/// fill has started and not yet landed, as the buffer runs them.
struct Model {
    policy: BufferPolicy,
    /// What the buffer's store holds: chunk number to its length in bytes.
    store: HashMap<u64, usize>,
    /// Fetches asked for and neither landed nor failed.
    outstanding: Vec<FetchRun>,
}

impl Model {
    fn new() -> Self {
        Self {
            policy: BufferPolicy::new(TOTAL_BYTES, WINDOW * C),
            store: HashMap::new(),
            outstanding: Vec::new(),
        }
    }

    /// Give the policy `event`, carry out its actions on the model's store, and
    /// check what must hold after any step. `landed` is the fetch the event
    /// reports landing.
    fn step(&mut self, event: Event) -> Vec<Action> {
        let landed_run = match &event {
            Event::FetchLanded { run, data: () } => Some(run.clone()),
            _ => None,
        };
        match &event {
            Event::FetchLanded { run, data: () } | Event::FetchFailed { run } => {
                if let Some(index) = self.outstanding.iter().position(|f| f.chunks == *run) {
                    self.outstanding.remove(index);
                }
            }
            _ => {}
        }
        let lost = event == Event::Lost;
        if lost || event == Event::Interrupted {
            // The policy forgets the fetches it asked for; the model does too.
            self.outstanding.clear();
        }
        let in_flight_before = self.outstanding.clone();
        let actions = self.policy.step(event.clone());
        let keep = self.policy.keep_set();
        let kept = |chunk: &u64| keep.iter().any(|range| range.contains(chunk));
        for action in &actions {
            match action {
                Action::Fetch(run) => {
                    for chunk in run.chunks.clone() {
                        assert!(kept(&chunk), "fetch of chunk {chunk} outside the keep set");
                        assert!(!self.store.contains_key(&chunk), "fetch of held chunk {chunk}");
                        assert!(
                            !in_flight_before.iter().any(|f| f.chunks.contains(&chunk)),
                            "fetch of chunk {chunk} already in flight"
                        );
                    }
                    assert!(chunk_len(&run.chunks) <= WINDOW + 1, "a run longer than a window");
                    self.outstanding.push(run.clone());
                }
                Action::Store { chunks, .. } => {
                    let run = landed_run.clone().expect("a store follows a landing");
                    assert!(
                        chunks.start >= run.start && chunks.end <= run.end.min(TOTAL_CHUNKS),
                        "a store of {chunks:?} outside the landed {run:?}"
                    );
                    for chunk in chunks.clone() {
                        // The buffer slices the landed fetch, and so does the model.
                        let length = chunk_bytes(chunk);
                        assert_eq!(
                            self.store.insert(chunk, length),
                            None,
                            "chunk {chunk} stored twice"
                        );
                    }
                }
                Action::Drop(chunks) => {
                    for chunk in chunks.clone() {
                        // A loss drops everything held, kept or not.
                        assert!(lost || !kept(&chunk), "drop of chunk {chunk} inside the keep set");
                        assert!(
                            self.store.remove(&chunk).is_some(),
                            "drop of chunk {chunk} that was not held"
                        );
                    }
                }
                Action::WakeReaders => {}
            }
        }
        self.check();
        actions
    }

    /// The invariants after every step.
    fn check(&self) {
        let policy = &self.policy;
        let keep = policy.keep_set();
        let kept = |chunk: &u64| keep.iter().any(|range| range.contains(chunk));
        let held: Vec<u64> = policy.held_runs().into_iter().flatten().collect();

        // The store is what the policy says it holds.
        let mut stored: Vec<u64> = self.store.keys().copied().collect();
        stored.sort_unstable();
        assert_eq!(stored, held, "the store and the policy disagree");

        // Everything held is in the keep set, so memory is bounded by it.
        for chunk in &held {
            assert!(kept(chunk), "chunk {chunk} held outside the keep set");
        }
        let shape = policy.shape();
        let bound = policy.reader_count() as u64 * shape.per_reader()
            + policy.retained_len()
            + shape.head
            + policy.pinned_end_len()
            + policy.hinted_len();
        assert!(policy.held_count() <= bound, "{} chunks held, bound {bound}", held.len());

        // One demand fetch at a time; none overlaps another.
        let demands = self.outstanding.iter().filter(|f| f.kind == FetchKind::Demand).count();
        assert!(demands <= 1, "{demands} demand fetches in flight");
        for (i, a) in self.outstanding.iter().enumerate() {
            for b in &self.outstanding[i + 1..] {
                assert!(
                    a.chunks.end <= b.chunks.start || b.chunks.end <= a.chunks.start,
                    "fetches overlap: {a:?} {b:?}"
                );
            }
        }
    }

    fn land(&mut self, index: usize) {
        let run = self.outstanding[index].chunks.clone();
        self.step(Event::FetchLanded { run, data: () });
    }

    /// Land every fetch outstanding, and those they ask for, until none are.
    fn settle(&mut self) {
        while !self.outstanding.is_empty() {
            self.land(0);
        }
    }

    fn held(&self) -> Vec<Range<u64>> {
        self.policy.held_runs()
    }
}

fn chunk_len(chunks: &Range<u64>) -> u64 {
    chunks.end - chunks.start
}

/// One random run of events from `seed`, checking the invariants after each.
fn random_run(seed: u64) {
    {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut model = Model::new();
        let mut readers: Vec<ReaderId> = Vec::new();
        let mut next_reader = 0;
        for _ in 0..1500 {
            match rng.random_range(0..100) {
                0..=7 => {
                    let reader = next_reader;
                    next_reader += 1;
                    readers.push(reader);
                    let at = rng.random_range(0..=TOTAL_CHUNKS);
                    model.step(Event::Moved { reader, at });
                }
                8..=11 if !readers.is_empty() => {
                    let index = rng.random_range(0..readers.len());
                    model.step(Event::Closed { reader: readers.remove(index) });
                }
                12..=39 if !readers.is_empty() => {
                    let reader = readers[rng.random_range(0..readers.len())];
                    let at = if rng.random_bool(0.2) {
                        rng.random_range(0..=TOTAL_CHUNKS)
                    } else {
                        model.policy.reader_at(reader).saturating_add(rng.random_range(0..3))
                    };
                    model.step(Event::Moved { reader, at: at.min(TOTAL_CHUNKS) });
                }
                40..=43 if !readers.is_empty() => {
                    let reader = readers[rng.random_range(0..readers.len())];
                    let at = model.policy.reader_at(reader);
                    let end = (at + rng.random_range(0..60)).min(TOTAL_CHUNKS);
                    model.step(Event::Ceiling { reader, at, end });
                }
                44..=46 => {
                    let start = rng.random_range(0..TOTAL_CHUNKS);
                    let len = rng.random_range(1..=WINDOW + 1);
                    model.step(Event::Hint { chunks: start..start + len });
                }
                47 => {
                    let len = rng.random_range(1..=WINDOW + 1);
                    model.step(Event::PinEnd { chunks: TOTAL_CHUNKS - len..TOTAL_CHUNKS });
                }
                53 => {
                    model.step(Event::Seek);
                }
                54 => {
                    model.step(Event::SeekDone);
                }
                48 => {
                    model.step(Event::Lost);
                }
                55 => {
                    model.step(Event::Interrupted);
                }
                49..=52 if !model.outstanding.is_empty() => {
                    let index = rng.random_range(0..model.outstanding.len());
                    let run = model.outstanding[index].chunks.clone();
                    model.step(Event::FetchFailed { run });
                }
                _ if !model.outstanding.is_empty() => {
                    let index = rng.random_range(0..model.outstanding.len());
                    model.land(index);
                }
                _ => {}
            }
        }
        model.settle();
    }
}

/// Each seed is its own test, so the runner runs them in parallel.
macro_rules! random_runs {
    ($($name:ident: $seed:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                random_run($seed);
            }
        )*
    };
}

random_runs! {
    random_run_keeps_every_invariant_0: 0,
    random_run_keeps_every_invariant_1: 1,
    random_run_keeps_every_invariant_2: 2,
    random_run_keeps_every_invariant_3: 3,
    random_run_keeps_every_invariant_4: 4,
    random_run_keeps_every_invariant_5: 5,
    random_run_keeps_every_invariant_6: 6,
    random_run_keeps_every_invariant_7: 7,
}

#[test]
fn a_reader_with_no_track_end_gets_one_window_ahead() {
    let mut model = Model::new();
    let actions = model.step(Event::Moved { reader: 0, at: 0 });
    assert_eq!(
        actions,
        vec![Action::Fetch(FetchRun { chunks: 0..WINDOW, kind: FetchKind::Demand })]
    );
    model.settle();
    assert_eq!(model.held(), vec![0..WINDOW]);
}

#[test]
fn a_reader_with_a_track_end_fills_to_the_high_mark_then_waits_for_the_low_mark() {
    let mut model = Model::new();
    let shape = model.policy.shape();
    model.step(Event::Ceiling { reader: 0, at: 0, end: TOTAL_CHUNKS });
    model.settle();
    assert_eq!(model.held(), vec![0..shape.high], "the fetch runs to the high mark and stops");

    // Reading on, the reader's chunks ahead stay above the low mark: no fetch.
    let moved = model.step(Event::Moved { reader: 0, at: shape.high - shape.low });
    assert!(!moved.iter().any(|action| matches!(action, Action::Fetch(_))), "{moved:?}");
    // One chunk further, they fall below it: the fetch fills to the high mark again.
    model.step(Event::Moved { reader: 0, at: shape.high - shape.low + 1 });
    model.settle();
    let at = shape.high - shape.low + 1;
    assert_eq!(model.held().last().map(|run| run.end), Some(at + shape.high));
}

#[test]
fn a_reader_stops_fetching_at_its_track_end() {
    let mut model = Model::new();
    model.step(Event::Ceiling { reader: 0, at: 0, end: 10 });
    model.settle();
    assert_eq!(model.held(), vec![0..10]);
}

#[test]
fn a_reader_past_its_track_end_gets_one_window() {
    let mut model = Model::new();
    model.step(Event::Ceiling { reader: 0, at: 20, end: 20 });
    model.settle();
    assert_eq!(model.held(), vec![20..20 + WINDOW]);
}

#[test]
fn the_most_behind_reader_is_fetched_first() {
    let mut model = Model::new();
    model.step(Event::Moved { reader: 1, at: 100 });
    let actions = model.step(Event::Moved { reader: 0, at: 50 });
    // Reader 1's fetch is already running, and one demand runs at a time.
    assert!(actions.is_empty(), "{actions:?}");
    let run = model.outstanding[0].chunks.clone();
    let actions = model.step(Event::FetchLanded { run, data: () });
    assert!(
        actions.contains(&Action::Fetch(FetchRun { chunks: 50..54, kind: FetchKind::Demand })),
        "{actions:?}"
    );
}

#[test]
fn a_hint_fetches_beside_the_demand_and_is_kept_until_a_reader_reaches_it() {
    let mut model = Model::new();
    model.step(Event::Moved { reader: 0, at: 0 });
    let actions = model.step(Event::Hint { chunks: 90..95 });
    assert_eq!(actions, vec![Action::Fetch(FetchRun { chunks: 90..95, kind: FetchKind::Hint })]);
    model.settle();
    assert!(model.held().contains(&(90..95)), "the hinted run is kept: {:?}", model.held());

    // A read there leaves the run in the reader's window and releases the hint.
    model.step(Event::Read { reader: 0, chunks: 90..91, at: 91 });
    model.settle();
    assert!(model.held().iter().any(|run| run.start <= 90 && run.end >= 95));
    assert_eq!(model.policy.hinted_len(), 0);
}

#[test]
fn a_failed_hint_is_forgotten_and_the_reader_fetches_it() {
    let mut model = Model::new();
    model.step(Event::Hint { chunks: 90..94 });
    let run = model.outstanding[0].chunks.clone();
    model.step(Event::FetchFailed { run });
    assert_eq!(model.policy.hinted_len(), 0);

    let actions = model.step(Event::Moved { reader: 0, at: 90 });
    assert_eq!(actions, vec![Action::Fetch(FetchRun { chunks: 90..94, kind: FetchKind::Demand })]);
}

#[test]
fn the_pinned_end_is_kept_while_readers_play_elsewhere() {
    let mut model = Model::new();
    model.step(Event::PinEnd { chunks: TOTAL_CHUNKS - 4..TOTAL_CHUNKS });
    model.step(Event::Moved { reader: 0, at: 100 });
    model.settle();
    model.step(Event::Moved { reader: 0, at: 10 });
    model.settle();
    assert!(model.held().iter().any(|run| run.end == TOTAL_CHUNKS), "{:?}", model.held());
}

#[test]
fn a_fetch_that_lands_outside_the_keep_set_is_not_kept() {
    let mut model = Model::new();
    model.step(Event::Moved { reader: 0, at: 100 });
    let run = model.outstanding[0].chunks.clone();
    // The reader jumps away while the fetch runs.
    model.step(Event::Moved { reader: 0, at: 150 });
    let actions = model.step(Event::FetchLanded { run, data: () });
    assert!(!actions.iter().any(|action| matches!(action, Action::Store { .. })), "{actions:?}");
    assert!(!model.held().iter().any(|run| run.start == 100));
}

#[test]
fn lost_chunks_are_fetched_again() {
    let mut model = Model::new();
    model.step(Event::Moved { reader: 0, at: 0 });
    model.settle();
    model.step(Event::Lost);
    assert_eq!(model.held(), Vec::<Range<u64>>::new());
    assert_eq!(model.outstanding.len(), 1, "the reader's window is fetched again");
}

#[test]
fn an_interrupted_source_leaves_what_landed_and_the_next_fetches_what_is_missing() {
    let mut model = Model::new();
    model.step(Event::Moved { reader: 0, at: 0 });
    model.settle();
    let held = model.held();
    model.step(Event::Hint { chunks: 90..94 });
    model.step(Event::Moved { reader: 0, at: 100 });
    // The reader moves on before another source comes.
    model.step(Event::Moved { reader: 0, at: 150 });

    let actions = model.step(Event::Interrupted);
    assert_eq!(
        actions,
        vec![
            Action::Fetch(FetchRun { chunks: 90..94, kind: FetchKind::Hint }),
            Action::Fetch(FetchRun { chunks: 150..154, kind: FetchKind::Demand }),
        ]
    );
    assert_eq!(model.held(), held, "the interruption drops no chunk");
}

/// A model whose reader 0 plays at `at` with its track end set and has
/// settled, then a seek begins and reader 0 closes.
fn closed_during_a_seek(at: u64) -> Model {
    let mut model = Model::new();
    model.step(Event::Ceiling { reader: 0, at, end: TOTAL_CHUNKS });
    model.settle();
    model.step(Event::Seek);
    model
}

#[test]
fn a_reader_closed_by_a_seek_leaves_its_chunks_until_the_new_decoder_sets_its_track_end() {
    let mut model = closed_during_a_seek(100);
    let held = model.held();
    let actions = model.step(Event::Closed { reader: 0 });
    assert!(!actions.iter().any(|action| matches!(action, Action::Drop(_))), "{actions:?}");
    assert_eq!(model.held(), held);

    // The new decoder reads the header, then jumps into what was held.
    model.step(Event::Moved { reader: 1, at: 0 });
    model.settle();
    let actions = model.step(Event::Moved { reader: 1, at: 120 });
    assert!(!actions.iter().any(|action| matches!(action, Action::Fetch(_))), "{actions:?}");
    assert!(!actions.iter().any(|action| matches!(action, Action::Drop(_))), "{actions:?}");
    assert!(model.policy.retained_len() > 0);

    // Once its decoder has landed, the reader's own window replaces them.
    // The new decoder landed and is ready to play: the seek is done.
    model.step(Event::Ceiling { reader: 1, at: 120, end: TOTAL_CHUNKS });
    assert!(model.policy.retained_len() > 0, "a track end does not end the seek");
    model.step(Event::SeekDone);
    assert_eq!(model.policy.retained_len(), 0);
}

#[test]
fn a_seek_that_finished_before_the_old_reader_closed_needs_no_kept_chunks() {
    let mut model = closed_during_a_seek(100);
    model.step(Event::Moved { reader: 1, at: 0 });
    model.step(Event::Ceiling { reader: 1, at: 110, end: TOTAL_CHUNKS });
    model.step(Event::SeekDone);
    model.step(Event::Closed { reader: 0 });
    assert_eq!(model.policy.retained_len(), 0);
}

#[test]
fn two_seeks_keep_the_chunks_until_both_are_done() {
    let mut model = closed_during_a_seek(100);
    model.step(Event::Seek);
    model.step(Event::Closed { reader: 0 });
    model.step(Event::SeekDone);
    assert!(model.policy.retained_len() > 0);
    model.step(Event::SeekDone);
    assert_eq!(model.policy.retained_len(), 0);
}

#[test]
fn a_staged_readers_track_end_does_not_release_the_chunks_of_a_seek() {
    let mut model = Model::new();
    model.step(Event::Ceiling { reader: 2, at: 150, end: TOTAL_CHUNKS });
    model.step(Event::Ceiling { reader: 0, at: 100, end: TOTAL_CHUNKS });
    model.settle();
    model.step(Event::Seek);
    let actions = model.step(Event::Closed { reader: 0 });
    assert!(!actions.iter().any(|action| matches!(action, Action::Drop(_))), "{actions:?}");
    assert!(model.policy.retained_len() > 0);
}

#[test]
fn a_new_decoder_probing_the_files_end_keeps_what_the_closed_reader_held() {
    // The closed reader was near the end, so what it kept includes the file's last chunk.
    let near_end = TOTAL_CHUNKS - 10;
    let mut model = closed_during_a_seek(near_end);
    model.step(Event::Closed { reader: 0 });
    model.step(Event::Moved { reader: 1, at: 0 });
    model.step(Event::Moved { reader: 1, at: TOTAL_CHUNKS - 1 });
    model.settle();
    model.step(Event::Moved { reader: 1, at: 0 });
    model.settle();
    let actions = model.step(Event::Moved { reader: 1, at: near_end + 2 });
    assert!(!actions.iter().any(|action| matches!(action, Action::Fetch(_))), "{actions:?}");
    model.step(Event::SeekDone);
    assert_eq!(model.policy.retained_len(), 0);
}

#[test]
fn a_reader_that_closes_without_a_seek_leaves_nothing() {
    let mut model = Model::new();
    model.step(Event::Ceiling { reader: 0, at: 100, end: TOTAL_CHUNKS });
    model.step(Event::Moved { reader: 1, at: 0 });
    model.settle();
    model.step(Event::Closed { reader: 0 });
    assert_eq!(model.policy.retained_len(), 0);
    assert!(!model.held().iter().any(|run| run.start <= 100 && run.end > 100));
}

#[test]
fn the_next_close_without_a_seek_replaces_the_chunks_a_seek_kept() {
    let mut model = closed_during_a_seek(100);
    model.step(Event::Closed { reader: 0 });
    model.step(Event::Moved { reader: 1, at: 10 });
    assert!(model.policy.retained_len() > 0);
    model.settle();
    model.step(Event::Closed { reader: 1 });
    assert!(!model.held().iter().any(|run| run.start <= 100 && run.end > 100));
}
