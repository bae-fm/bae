import BaeKit
import SwiftUI

/// The composer mode's detail pane: the picked composer's person page.
struct ComposerDetailPane: View {
    @CountsBody(ComposerDetailPane.self)
    private var countsBody

    @Environment(LibraryBrowseSession.self)
    private var session

    var body: some View {
        Group {
            if let personId = session.selectedComposerId {
                MacPersonPage(personId: personId)
            }
            else {
                // Nothing chosen: the placeholder fills the pane, centred.
                PlaceholderTitle("Composers")
            }
        }
        .countsLayout(countsBody)
    }
}
