//! What a run publishes, in the shape a stored verdict has: while its
//! lookups are out, the ledger as it stands and what the answers so far
//! combine to; once it has answered, the verdict it reached. A run's rows
//! hold it, and every surface draws a run in flight from them, beside the
//! text it judges its rows against.

use super::{run_view, CellCards, CoverFailure, IdentifyRunView, IdentifyStateView, VerdictCards};
use crate::combine::{combine_results, Findings, LookupAnswers};
use crate::release_group::ReleaseGroup;
use crate::state::{IdentifyState, PressingLookup};
use crate::TerminalVerdict;

/// How a run stands, as its rows hold it.
#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome<C: CellCards = Vec<ReleaseGroup>> {
    /// Lookups in flight.
    Running {
        /// The ledger as it stands, each release in its cells as the
        /// answers so far return it, which is the copy `findings` holds.
        ledger: IdentifyRunView<C>,
        /// What the answers so far combine to, the way the settle combines
        /// them.
        findings: Findings,
        /// How many tracks the folder plays.
        track_count: u32,
    },
    /// The answer the run reached.
    Answered(TerminalVerdict<C>),
}

impl RunOutcome {
    /// How `state` stands; `None` for `Idle`, which is no run.
    pub fn of(state: &IdentifyState) -> Option<Self> {
        match state {
            IdentifyState::Idle => None,
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context } => {
                let answers = LookupAnswers {
                    disc_id: discid.answers(),
                    barcode: barcode.results(),
                    catalog: catalog.results(),
                    isrc: isrc.results(),
                    search: search.results(),
                    pressing: context.pressings.iter().flat_map(PressingLookup::results).collect(),
                };
                let ledger =
                    run_view(discid, barcode, catalog, isrc, search, context).read_as(&answers);
                Some(Self::Running {
                    ledger,
                    findings: combine_results(answers, &context.text, context.folder_audio()),
                    track_count: context.audio.track_count,
                })
            }
            settled => Some(Self::Answered(
                TerminalVerdict::try_from(settled.clone())
                    .expect("every state but idle and triangulating is a verdict"),
            )),
        }
    }
}

impl<C: CellCards> RunOutcome<C> {
    /// Whether the run has reached its answer.
    pub fn is_answered(&self) -> bool {
        matches!(self, Self::Answered(_))
    }

    /// The ledger the run shows: as it stands, or as it recorded it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn ledger(&self) -> Option<&IdentifyRunView<C>> {
        match self {
            Self::Running { ledger, .. } => Some(ledger),
            Self::Answered(verdict) => verdict.ledger(),
        }
    }
}

/// What a run published: how it stands and the cards its rows stored.
#[derive(Debug, Clone, PartialEq)]
pub struct PublishedRun {
    pub outcome: RunOutcome,
    pub cards: VerdictCards,
}

impl PublishedRun {
    /// The run as every surface draws it.
    pub fn view(&self) -> IdentifyStateView {
        IdentifyStateView::of(self.outcome.clone(), self.cards.clone())
    }
}

impl<C: CellCards> IdentifyStateView<C> {
    /// `outcome` as a surface renders it, its cards as its rows stored them.
    pub fn of(outcome: RunOutcome<C>, cards: VerdictCards) -> Self {
        match outcome {
            RunOutcome::Running { ledger, findings: _, track_count: _ } => {
                IdentifyStateView::Triangulating {
                    run: ledger,
                    cards: C::state_cards(cards.cards),
                    narrowed_out_count: cards.narrowed_out_count,
                }
            }
            RunOutcome::Answered(TerminalVerdict::Found { findings: _, track_count, ledger }) => {
                IdentifyStateView::Found {
                    run: ledger,
                    cards: C::state_cards(cards.cards),
                    track_count,
                    narrowed_out_count: cards.narrowed_out_count,
                    decision: cards.decision.expect(
                        "a found verdict's row holds its decision, which the verdict's \
                         write stores for every found verdict",
                    ),
                    offers_shared_album: cards.offers_shared_album,
                    cover_failure: None,
                }
            }
            RunOutcome::Answered(TerminalVerdict::NotFoundAnywhere { ledger }) => {
                IdentifyStateView::NotFoundAnywhere { run: ledger }
            }
            RunOutcome::Answered(TerminalVerdict::ManualOnly { track_count, ledger }) => {
                IdentifyStateView::ManualOnly { track_count, run: ledger }
            }
            RunOutcome::Answered(TerminalVerdict::Error { failure }) => {
                IdentifyStateView::Error { failure }
            }
            RunOutcome::Answered(TerminalVerdict::Failed {
                failures: _,
                findings: _,
                track_count: _,
                ledger,
            }) => IdentifyStateView::Failed {
                run: ledger,
                failure_lines: cards.failure_lines,
                cards: C::state_cards(cards.cards),
                narrowed_out_count: cards.narrowed_out_count,
                offers_shared_album: cards.offers_shared_album,
            },
        }
    }
}

impl<C: CellCards> IdentifyStateView<C> {
    /// This view of a candidate's stored verdict, saying why the cover of the
    /// pressing it picked could not be fetched. A verdict that is no match
    /// picked none.
    pub fn with_cover_failure(mut self, failure: Option<CoverFailure>) -> Self {
        if let Self::Found { cover_failure, .. } = &mut self {
            *cover_failure = failure;
        }
        self
    }
}

#[cfg(test)]
#[path = "outcome_tests.rs"]
mod tests;
