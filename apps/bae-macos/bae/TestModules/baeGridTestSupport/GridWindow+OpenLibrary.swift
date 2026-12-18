import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport

/// A test that closes or replaces the app's open library: the bundle's other
/// tests, and the test's own next run, read the library the app had open.
extension GridWindow {
    /// Runs `body`, which closes or replaces the app's open library, then
    /// opens that library again and waits for the app to show it, whether
    /// `body` returned or threw. A failure to open it again records an issue
    /// of its own when `body` threw.
    func reopeningTheLibrary(
        _ body: @MainActor () async throws -> Void
    ) async throws {
        let first = try await GridHost.core().libraryId
        do {
            try await body()
        }
        catch {
            do { try await openAgain(first) }
            catch let reopening { Issue.record(reopening) }
            throw error
        }
        try await openAgain(first)
    }

    /// Opens `libraryId` again and waits for the app to show it. A failed
    /// step may leave the app closing or opening a library, so the app
    /// settles first. Opening a library closes the one it replaces.
    private func openAgain(_ libraryId: String) async throws {
        let delegate = AppHost.delegate
        try await settled("the app to end its library change", within: 30)
        if GridHost.libraryIsOpen && delegate.appService?.libraryId == libraryId
        {
            return
        }
        delegate.openLocalLibrary(id: libraryId)
        try await settled("the app to open its library again", within: 30) {
            GridHost.libraryIsOpen
                && delegate.appService?.libraryId == libraryId
        }
    }
}
