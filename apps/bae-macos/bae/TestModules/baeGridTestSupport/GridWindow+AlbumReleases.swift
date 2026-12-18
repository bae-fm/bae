import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeTestSupport

/// The release picker of an open page whose album has several releases.
extension GridWindow {
    /// The picker's segments, left to right.
    func releaseSegments() throws -> [AccessibilityTree.Node] {
        try pageNodes()
            .filter { $0.role == Role.tab.rawValue }
            .sorted { $0.x < $1.x }
    }

    /// Picks the second release of the open page of `album`, whose tracks
    /// read "Other", as the test's setup.
    func showSecondRelease(of album: String) async throws {
        let segments = try releaseSegments()
        try #require(segments.count == 2, "the picker of \(album)")
        try click(centerOf: segments[1])
        try await settled("the second release of \(album) to show") {
            try pageWords().contains("\(album) Other 1")
        }
    }
}
