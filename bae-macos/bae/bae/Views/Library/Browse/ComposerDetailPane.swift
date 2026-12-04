import BaeKit
import SwiftUI

/// The composer mode's detail pane: the picked composer's person page.
struct ComposerDetailPane: View {
    @Environment(LibraryBrowseSession.self)
    private var session

    var body: some View {
        if let personId = session.selectedComposerId {
            MacPersonPage(personId: personId)
        }
        else {
            // Nothing chosen: the placeholder fills the pane, centred.
            PlaceholderTitle("Composers")
        }
    }
}
