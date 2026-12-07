//! A release's Details as tests read them.

use crate::album_detail::{CoveredTracks, ReleaseDetails};

/// The Details of the release `release`, as its read first answers them.
pub(crate) async fn read_details(db: &bae_store::Store, release: &str) -> ReleaseDetails {
    crate::LibraryViews::new(db.clone())
        .subscribe_release_details(Some(release.to_string()))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .expect("the library holds the release")
}

/// The first and last position text of each run of a row's tracks.
pub(crate) type Runs = Vec<(String, String)>;

/// The runs of the tracks a row covers, one track a run of its own.
pub(crate) fn runs_in(tracks: &CoveredTracks) -> Runs {
    match tracks {
        CoveredTracks::One(position) => vec![(position.clone(), position.clone())],
        CoveredTracks::Runs(runs) => {
            runs.iter().map(|run| (run.first.clone(), run.last.clone())).collect()
        }
    }
}
