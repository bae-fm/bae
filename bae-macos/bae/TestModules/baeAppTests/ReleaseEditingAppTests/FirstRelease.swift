import BaeKit
import Foundation

@testable import LibraryKit
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

extension AppHostedWindow {
    /// The id of the library's first album's primary release, once the
    /// album list has its first row.
    static func firstReleaseId() async throws -> String {
        let albums = try await store(LibraryBrowseSession.self).albums
        try await Wait.until("the album list to load its first row") {
            albums.list?.row(at: 0) != nil
        }
        guard let row = albums.list?.row(at: 0) else {
            preconditionFailure("the first row arrived")
        }
        return row.album.primaryReleaseId
    }
}
