import BaeKit
import BaeKitViews
import LibraryKit
import MacComponents
import SwiftUI

/// The artist mode's detail pane: the selected artist's person page.
public struct MacLibraryArtistsDetail: View {

    public init() {}
    @CountsBody(MacLibraryArtistsDetail.self)
    private var countsBody

    @Environment(LibraryBrowseSession.self)
    private var session

    public var body: some View {
        Group {
            if let personId = session.selectedArtistId {
                MacPersonPage(personId: personId)
            }
            else {
                MacContentUnavailable(title: "Artists")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .countsLayout(countsBody)
    }
}
