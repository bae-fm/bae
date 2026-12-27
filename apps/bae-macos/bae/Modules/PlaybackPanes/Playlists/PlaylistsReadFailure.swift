import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// What the Playlists tab shows in the place of what a failed read would have
/// shown: the list, or a playlist page's head or entries.
struct PlaylistsReadFailure: View {
    @CountsBody(PlaylistsReadFailure.self)
    private var countsBody

    let error: DisplayError

    var body: some View {
        MacNotice(
            title: String(localized: "Could not read your library"),
            advice: nil,
            error: error,
            look: .centered,
            action: nil
        )
        .countsLayout(countsBody)
    }
}
