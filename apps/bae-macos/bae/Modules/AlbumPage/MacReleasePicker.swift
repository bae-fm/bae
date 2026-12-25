import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The choice of an album's release in its header: one segment per release,
/// with a speaker on the release that holds the current track, as the
/// album's release read marks it.
struct MacReleasePicker: View {
    @CountsBody(MacReleasePicker.self)
    private var countsBody

    /// The album and its releases as its detail read returned them.
    let detail: AlbumDetail
    /// Show the release with this id.
    let onSelect: (String) -> Void

    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        // The segments and the binding read the same releases, so a clicked
        // segment's index names one of them.
        let releases = detail.releases
        MacSegmentedControl(
            selectedIndex: Binding(
                get: { detail.shownReleaseIndex },
                set: { newIndex in onSelect(releases[newIndex].id) },
            ),
            segments: releases.map { release in
                MacSegmentedControl.Segment(
                    label: release.displayName(reportingTo: bugReports),
                    systemImage: release.holdsCurrentTrack
                        ? "speaker.fill" : nil,
                    id: release.id,
                )
            },
        )
        .countsLayout(countsBody)
    }
}
