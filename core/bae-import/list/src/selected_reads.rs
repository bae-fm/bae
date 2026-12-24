//! A list's selection, which the surface keeps as the keys of the rows the
//! person selected: what those rows hold and offer, read as a live query of
//! its own whatever the list shows.

use super::list_items::Item;
use super::*;
use crate::selection::{SelectionSummary, SingleSelection};
use bae_import_base::triage::SelectionOffer;
use bae_import_base::CandidateAction;
use bae_import_base::CandidateKey;

// What the releases at `keys`, a JSON array of their keys in hex, hold and
// offer: how many rows the keys name, the one row when they name one, and a
// row for each command the selection offers, as its place in `commands`, a
// JSON array of the flags `ListedActions` names them by, with how many rows
// it runs over and whether it can run. A command runs row by row over the rows
// that offer it, so the selection offers it when any row does. Combine is one
// command over the whole selection: the selection offers it for two or more
// rows and enables it, counting every row, only when every row can join one
// release; otherwise it counts none. A selection offering nothing, such as one
// whose keys name no row, gives one row with no command.
coven::read!(
    Selection(keys: String, commands: String) {
        rows: i64, single_item: Option<String>, single_key: Option<bae_import_base::CandidateKey>,
        command: Option<i64>, offering: Option<i64>, enabled: Option<bool>
    },
    r#"
    WITH chosen(item, key, actions) AS (
        SELECT p.item, p.key,
            @crate::row_fragments::ListedActions(parent: p)
        FROM json_each(:keys) AS asked
        JOIN import_list_placement AS p ON p.key = unhex(asked.value) AND p.item <> 'group'
    ), total(rows, item, key) AS (
        SELECT count(*), MIN(chosen.item), MIN(chosen.key) FROM chosen
    ), held(flag, offering, every_row) AS (
        SELECT flag.key, SUM(flag.value), MIN(flag.value)
        FROM chosen, json_each(chosen.actions) AS flag
        GROUP BY flag.key
    ), offered(command, offering, enabled) AS (
        SELECT named.key,
            CASE WHEN held.flag <> 'can_Combine' THEN held.offering
                 WHEN held.every_row THEN total.rows ELSE 0 END,
            held.flag <> 'can_Combine' OR held.every_row
        FROM json_each(:commands) AS named
        JOIN held ON held.flag = named.value
        CROSS JOIN total
        WHERE CASE WHEN held.flag = 'can_Combine' THEN total.rows >= 2
                   ELSE held.offering > 0 END
    )
    SELECT total.rows, iif(total.rows = 1, total.item, NULL) AS single_item,
        iif(total.rows = 1, total.key, NULL) AS single_key,
        offered.command, offered.offering, offered.enabled
    FROM total
    LEFT JOIN offered ON 1
    ORDER BY offered.command
"#
);

/// What the rows at `keys` hold and offer, in one statement, whatever the
/// list shows: how many rows the keys name, the one row when they name one,
/// and the commands the selection offers, in the order of
/// [`CandidateAction::ALL`]. A key whose row the tables no longer hold names
/// no row. A row that Combine cannot merge shows the reason, and Combine
/// stays in the offers.
#[cfg(any(test, feature = "test-utils"))]
pub fn selection(
    sql: &impl bae_store::ReadStatements,
    keys: &[CandidateKey],
) -> Result<SelectionSummary, DbError> {
    selection_of(statement_rows(sql, &selection_params(keys))?)
}

/// What the selected rows hold and offer, as their read returns it.
pub(super) fn selection_of(rows: Vec<SelectionRow>) -> Result<SelectionSummary, DbError> {
    let mut summary = SelectionSummary::default();
    for row in rows {
        summary.count = to_u64(row.rows, "a selection's count")?;
        let item = row.single_item.as_deref().map(Item::of).transpose()?;
        summary.single = match (item, row.single_key) {
            (Some(Item::Candidate), Some(key)) => Some(SingleSelection::Candidate { key }),
            (Some(Item::Invalid), Some(key)) => Some(SingleSelection::InvalidCandidate { key }),
            _ => None,
        };
        if let (Some(command), Some(offering), Some(enabled)) =
            (row.command, row.offering, row.enabled)
        {
            let action = usize::try_from(command)
                .ok()
                .and_then(|command| CandidateAction::ALL.get(command).copied())
                .ok_or_else(|| DbError::unreadable("a selection's command", command))?;
            let count = to_u64(offering, "a selection's count")?;
            summary.offers.push(SelectionOffer::new(action, count, enabled));
        }
    }
    Ok(summary)
}

/// The statement reading what the rows at `keys` hold and offer.
pub(super) fn selection_params(keys: &[CandidateKey]) -> SelectionParams {
    let commands: Vec<String> = CandidateAction::ALL.into_iter().map(action_flag).collect();
    SelectionParams {
        keys: bae_import_tables::key_hex_list(keys.iter()),
        commands: serde_json::to_string(&commands).expect("a list of text serializes"),
    }
}

/// The flag `ListedActions` names `action` by.
pub fn action_flag(action: CandidateAction) -> String {
    format!("can_{action:?}")
}

#[cfg(test)]
#[path = "selected_reads_tests.rs"]
pub mod tests;
