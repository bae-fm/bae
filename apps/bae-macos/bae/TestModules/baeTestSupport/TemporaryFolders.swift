import Foundation
import Testing

/// Folders that last for one test's body.
public enum TemporaryFolders {
    /// Runs `body` with a new folder of each of `names`, and removes them
    /// after.
    @MainActor
    public static func with(
        _ names: [String],
        _ body: ([URL]) async throws -> Void
    ) async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString)
        let folders = names.map { root.appendingPathComponent($0) }
        for folder in folders {
            try FileManager.default.createDirectory(
                at: folder,
                withIntermediateDirectories: true
            )
        }
        defer {
            #expect(throws: Never.self) {
                try FileManager.default.removeItem(at: root)
            }
        }
        try await body(folders)
    }
}
