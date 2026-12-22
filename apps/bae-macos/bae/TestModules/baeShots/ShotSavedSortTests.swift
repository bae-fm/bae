import BaeKit
import Foundation
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

@MainActor
struct ShotSavedSortTests {
    /// A shot shows the sort its board draws, whatever another scene, test or
    /// app run saved on the Mac.
    @Test("the library window's grid takes no sort saved in the app's defaults")
    func libraryWindowIgnoresSavedSort() {
        let key = "librarySortCriteria"
        let saved = UserDefaults.standard.object(forKey: key)
        defer { UserDefaults.standard.set(saved, forKey: key) }
        UserDefaults.standard.setEncoded(
            [BridgeSortCriterion(field: .dateAdded, direction: .ascending)],
            forKey: key
        )

        let backing = ShotScene.boardLibraryBacking(uiStore: UiStore())

        #expect(
            backing.session.albums.sortCriteria == [
                BridgeSortCriterion(field: .dateAdded, direction: .descending)
            ]
        )
    }
}
