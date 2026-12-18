import Foundation
import MacComponents
import Testing

/// A motion recorder for a window a test opens, with a temporary folder of
/// its own, which the test removes once the window has closed.
@MainActor
struct TemporaryRecorder {
    let recorder: MotionRecorder
    private let folder: URL

    init() throws {
        folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        recorder = try MotionRecorder(folder: folder)
    }

    func removeFolder() {
        do {
            try FileManager.default.removeItem(at: folder)
        }
        catch {
            Issue.record(error, "the recorder's folder was not removed")
        }
    }
}
