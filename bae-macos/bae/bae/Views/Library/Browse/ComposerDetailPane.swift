import BaeKit
import SwiftUI

/// The composer mode's detail pane: the picked composer's person page.
struct ComposerDetailPane: View {
    @Environment(LibraryBrowseSession.self)
    private var session

    var body: some View {
        if let artistId = session.selectedComposerId {
            MacPersonPage(artistId: artistId)
        }
        else {
            // Nothing chosen: the placeholder fills the pane, centred.
            PlaceholderTitle("Composers")
        }
    }
}
