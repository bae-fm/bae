use super::*;

fn row(release_id: &str, state: OutputPhase) -> OutputPhaseRow {
    OutputRow {
        op: OutputOp {
            release_id: release_id.to_string(),
            created_at: 0,
            file_count: 0,
            total_size: 0,
            request: OutputRequest { target_dir: "/exports".into(), kind: OutputKind::Export },
            state,
        },
        release: None,
    }
}

/// The active row takes its percent from the map; the others keep their
/// phase. A map without the active release's percent gives nothing.
#[test]
fn the_active_row_takes_its_percent_from_the_map() {
    let snapshot = OutputPhaseSnapshot {
        rows: vec![
            row("rel-a", OutputStep::Active { progress: () }),
            row("rel-b", OutputStep::Queued),
        ],
        total: ReleaseQueueProgress { queued: 1, active: 1, failed: 0 },
        paused: false,
    };
    let with =
        snapshot.clone().with_percents(&BTreeMap::from([("rel-a".to_string(), 42)])).unwrap();
    assert_eq!(with.rows[0].op.state, OutputStep::Active { progress: 42 });
    assert_eq!(with.rows[1].op.state, OutputStep::Queued);
    assert!(snapshot.with_percents(&BTreeMap::new()).is_none());
}
