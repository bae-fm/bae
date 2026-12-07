//! History's reads follow `history`'s indexes: no window sorts after reading,
//! from the top or from a key, with or without a person, and each finds a day's newest play by its day.

use super::*;
use bae_store::test_fixtures::query_plan::{unbound_plan, PlanOf};

#[tokio::test]
async fn the_window_reads_follow_their_indexes_without_a_sort() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await;
    let windows: &[(PlanOf, &str, &str)] = &[
        (HistoryWindow::SQL, "history_order", "history_day"),
        (HistoryTop::SQL, "history_order", "history_day"),
        (MemberHistoryWindow::SQL, "history_profile_order", "history_profile_day"),
        (MemberHistoryTop::SQL, "history_profile_order", "history_profile_day"),
    ];
    for &(plan_of, order_index, day_index) in windows {
        let plan = unbound_plan(&db, plan_of).await;
        for index in [order_index, day_index] {
            assert!(
                plan.iter().any(|step| step.split(' ').any(|word| word == index)),
                "the window reads along {index}: {plan:?}"
            );
        }
        assert!(
            !plan.iter().any(|step| step == "USE TEMP B-TREE FOR ORDER BY"),
            "the window sorts after reading: {plan:?}"
        );
    }
}
