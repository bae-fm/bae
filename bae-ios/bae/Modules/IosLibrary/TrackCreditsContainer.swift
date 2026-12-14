import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A track's Credits sheet: the track `trackId` names, read live, titled with
/// its title and its number. A name or work the sheet opens closes
/// the sheet first, so its page shows over the album's.
struct TrackCreditsContainer: View {
    @CountsBody(TrackCreditsContainer.self)
    private var countsBody

    let trackId: String

    @Environment(AlbumDetailsReads.self)
    private var reads
    @Environment(\.openLibraryRoute)
    private var open
    @Environment(\.dismiss)
    private var dismiss

    var body: some View {
        DetailReadContainer(id: trackId, open: reads.trackCredits) { state, retry in
            switch state {
            case .reading, .missing:
                IosSheet(Text(verbatim: ""), end: .done) {}
            case .failed(let error):
                IosSheet(Text("Credits"), end: .done) {
                    DetailReadFailure(
                        title: Text("Could not load the credits"),
                        error: error,
                        retry: retry
                    )
                }
            case .read(let credits):
                IosTrackCredits(
                    title: credits.title,
                    position: credits.positionText,
                    sections: credits.sections.map(\.section)
                )
            }
        }
        .environment(
            \.openLibraryRoute,
            OpenLibraryRoute { route in
                dismiss()
                open(route)
            }
        )
        .countsLayout(countsBody)
    }
}
