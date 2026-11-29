import BaeKit
import SwiftUI

/// A view of the library screen, which its large title names.
enum LibraryView: CaseIterable {
    case albums
    case artists
    case composers

    var title: Text {
        switch self {
        case .albums: Text("Albums")
        case .artists: Text("Artists")
        case .composers: Text("Composers")
        }
    }
}

/// The library screen's view and how each view sorts, for as long as the
/// library is open: Albums newest first, Artists and Composers by name.
@MainActor
@Observable
final class LibraryBrowse {
    var view = LibraryView.albums
    var albumSort = BridgeSortCriterion(field: .dateAdded, direction: .descending)
    var groupByArtist = false
    var artistSort = BridgeArtistSortCriterion(field: .name, direction: .ascending)
    var composerSort = BridgeComposerSortCriterion(field: .name, direction: .ascending)
}

extension BridgeSortDirection {
    /// The direction as the More menu's Descending switch sets it.
    var isDescending: Bool {
        get {
            if case .descending = self { return true }
            return false
        }
        set {
            self = newValue ? .descending : .ascending
        }
    }
}
