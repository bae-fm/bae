import BaeKit
import BaeKitViews
import LibraryKit
import SwiftUI

/// The artist mode's detail pane: the selected artist's person page.
public struct ArtistDetailPane: View {

    public init() {}
    @CountsBody(ArtistDetailPane.self)
    private var countsBody

    @Environment(LibraryBrowseSession.self)
    private var session

    public var body: some View {
        Group {
            if let personId = session.selectedArtistId {
                MacPersonPage(personId: personId)
            }
            else {
                // Nothing chosen: the placeholder fills the pane, centred.
                PlaceholderTitle("Artists")
            }
        }
        .countsLayout(countsBody)
    }
}
