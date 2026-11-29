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
    var albumSort = BridgeSortField.dateAdded
    var albumsDescending = true
    var groupByArtist = false
    var artistSort = BridgeArtistSortField.name
    var artistsDescending = false
    var composerSort = BridgeComposerSortField.name
    var composersDescending = false

    var albumCriteria: [BridgeSortCriterion] {
        [BridgeSortCriterion(field: albumSort, direction: direction(albumsDescending))]
    }

    var artistCriteria: [BridgeArtistSortCriterion] {
        [BridgeArtistSortCriterion(field: artistSort, direction: direction(artistsDescending))]
    }

    var composerCriteria: [BridgeComposerSortCriterion] {
        [
            BridgeComposerSortCriterion(
                field: composerSort,
                direction: direction(composersDescending)
            )
        ]
    }

    private func direction(_ descending: Bool) -> BridgeSortDirection {
        descending ? .descending : .ascending
    }
}
