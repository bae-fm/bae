import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI

@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeTestSupport

/// The artist dropdown over a fake core, as the picker's tests open it.
@MainActor
enum MacPeoplePickerFixture {
    static let size = NSSize(width: 360, height: 480)

    static func person(_ number: Int) -> BridgeArtistSearchResult {
        BridgeArtistSearchResult(
            artist: BridgeExistingPerson(
                personId: "person-\(number)",
                name: "Person \(number)",
                sortName: nil,
                musicbrainzArtistId: nil,
                discogsArtistId: nil
            ),
            image: nil,
            matchedOtherName: nil,
            says: nil
        )
    }

    static func catalogPerson(_ number: Int) -> BridgeCatalogPerson {
        BridgeCatalogPerson(
            found: BridgeCatalogArtistMatch(
                recordId: "record-\(number)",
                name: "Catalog \(number)",
                says: .discogs(thumbnail: nil)
            ),
            credit: BridgeArtistCredit(
                name: "Catalog \(number)",
                sortName: nil,
                musicbrainzArtistId: nil,
                discogsArtistId: "record-\(number)",
                creditedAs: nil
            )
        )
    }

    /// The top of the row named `name` in the window, or nil while no row
    /// has that name.
    static func top(of name: String, in window: NSWindow) throws -> CGFloat? {
        try AccessibilityTree.read(of: window, subject: "the picker").nodes
            .first { $0.controlName == name }
            .map { $0.center(in: window).y }
    }

    /// The artist picker over `handle`, with "Person" typed.
    static func peoplePicker(
        over handle: FakeAppHandle,
        clock: ManualClock
    ) -> some View {
        let library = Library(
            handle: handle,
            unanswered: nil,
            bugReporter: BugReports(RecordingBugReporter())
        )
        return MacPeoplePicker(
            field: nil,
            artistSearch: library.artistSearch,
            query: "Person",
            onChange: { _ in },
            onClose: {}
        )
        .environment(\.debounceClock, DebounceClock(clock))
        .environment(PersonSources(handle: handle, unanswered: nil))
        .environment(ImageStore(fetchLibraryImageBytes: { _, _ in nil }))
        .frame(
            width: size.width,
            height: size.height,
            alignment: .top
        )
    }
}
