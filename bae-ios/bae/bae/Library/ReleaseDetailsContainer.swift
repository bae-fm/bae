import BaeKit
import SwiftUI

/// An album's Details page: the release `releaseId` names, read live, under
/// the bar with the back button named for the album's title as the read
/// gives it, and the mini player over the foot.
struct ReleaseDetailsContainer: View {
    let releaseId: String

    @Environment(AlbumDetailsReads.self)
    private var reads

    var body: some View {
        DetailReadContainer(id: releaseId, open: reads.releaseDetails) { state, retry in
            let title = state.title
            IosDetailScreen(
                back: title.map { Text(verbatim: $0) } ?? Text("Back"),
                backLabel: title.map { Text("Back to \($0)") }
            ) {
                EmptyView()
            } content: {
                switch state {
                case .reading, .missing:
                    EmptyView()
                case .failed(let error):
                    DetailReadFailure(
                        title: Text("Could not load the details"),
                        error: error,
                        retry: retry
                    )
                case .read(let details):
                    IosReleaseDetails(
                        title: details.title,
                        artist: details.artistLine.text,
                        sections: details.sections
                    )
                }
            } nowPlaying: {
                IosNowPlayingBarContainer()
            }
        }
    }
}

extension DetailReadState<BridgeReleaseDetails> {
    /// The album's title once the read has answered.
    fileprivate var title: String? {
        guard case .read(let details) = self else { return nil }
        return details.title
    }
}
