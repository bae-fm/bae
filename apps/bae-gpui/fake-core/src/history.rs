//! The plays History lists and the menu of whose plays, as a test gives them for
//! everyone's plays or one person's.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{BridgeError, BridgeHistoryPlay, BridgeListCountExtra};
use bae_gpui_bae_kit_services::{BesideRows, HistoryCountExtra, HistoryQueries, LibraryListCount};

use crate::list_reads::{live_list_reads, Changes};
use crate::OwedAnswers;

/// What core answers for one choice of whose plays.
#[derive(Clone)]
struct Answer {
    plays: Arc<[BridgeHistoryPlay]>,
    extra: BridgeListCountExtra,
}

#[derive(Default)]
pub struct FakeHistory {
    answers: Arc<Mutex<HashMap<Option<String>, Answer>>>,
    changes: Changes,
    failure: Arc<Mutex<Option<BridgeError>>>,
    count_failure: Arc<Mutex<Option<BridgeError>>>,
}

impl FakeHistory {
    /// Answer the reads of `member`'s plays, or of everyone's, with `plays` and
    /// the menu of `extra`, now and in the reads that are open.
    pub fn give(
        &self,
        member: Option<&str>,
        plays: Vec<BridgeHistoryPlay>,
        extra: BridgeListCountExtra,
    ) {
        let answer = Answer { plays: plays.into(), extra };
        self.answers.lock().unwrap().insert(member.map(str::to_owned), answer);
        self.changes.changed();
    }

    /// Fail the reads that answer from now on with `failure`, or answer them
    /// again with none. An open read answers again only on the next
    /// [`Self::give`].
    pub fn fail(&self, failure: Option<BridgeError>) {
        *self.failure.lock().unwrap() = failure;
    }

    /// Fail the reads of the count alone that answer from now on with `failure`,
    /// as [`Self::fail`] fails every read, or stop with none.
    pub fn fail_count(&self, failure: Option<BridgeError>) {
        *self.count_failure.lock().unwrap() = failure;
    }

    pub(super) fn list(&self, line: &OwedAnswers, member: Option<String>) -> HistoryQueries {
        let key = format!("history {member:?}");
        let asked = member.clone();
        let answer = {
            let answers = self.answers.clone();
            let failure = self.failure.clone();
            move || {
                if let Some(failure) = failure.lock().unwrap().clone() {
                    return Err(failure);
                }
                answers.lock().unwrap().get(&member).cloned().ok_or_else(|| {
                    BridgeError::internal(format!("The test supplied no history for {member:?}"))
                })
            }
        };
        let rows = answer.clone();
        let count_failure = self.count_failure.clone();
        live_list_reads(
            line,
            &self.changes,
            "history_list_view",
            key,
            move || rows().map(|answer| answer.plays),
            |_, _, _: &[()]| BesideRows::Nothing,
            move || {
                if let Some(failure) = count_failure.lock().unwrap().clone() {
                    return Err(failure);
                }
                let answer = answer()?;
                let extra = HistoryCountExtra::read_for(asked.as_deref(), answer.extra)
                    .ok_or_else(|| BridgeError::internal("The test gave another list's count"))?;
                Ok(LibraryListCount { rows: answer.plays.len(), items: answer.plays.len(), extra })
            },
            None,
            None,
            Some(PartialEq::eq),
        )
    }
}
