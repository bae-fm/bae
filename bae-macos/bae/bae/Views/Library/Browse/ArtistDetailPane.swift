import BaeKit
import SwiftUI

/// The artist mode's detail pane: the selected artist's person page.
struct ArtistDetailPane: View {
    @Environment(LibraryBrowseSession.self)
    private var session

    var body: some View {
        if let personId = session.selectedArtistId {
            MacPersonPage(personId: personId)
        }
        else {
            // Nothing chosen: the placeholder fills the pane, centred.
            PlaceholderTitle("Artists")
        }
    }
}
