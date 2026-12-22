import BaeKit
import BaeKitViews
import LibraryKit
import MacComponents
import SwiftUI

/// The composer mode's detail pane: the picked composer's person page.
public struct MacLibraryComposersDetail: View {

    public init() {}
    @CountsBody(MacLibraryComposersDetail.self)
    private var countsBody

    @Environment(LibraryBrowseSession.self)
    private var session

    public var body: some View {
        Group {
            if let personId = session.selectedComposerId {
                MacPersonPage(personId: personId)
            }
            else {
                MacContentUnavailable(title: "Composers")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .countsLayout(countsBody)
    }
}
