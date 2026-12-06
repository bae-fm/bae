import Testing

@testable import bae

private enum UpdaterStep {
    case start
    case check
}

@MainActor
private final class RecordingUpdater: LaunchUpdater {
    private(set) var steps: [UpdaterStep] = []

    func startUpdater() {
        steps.append(.start)
    }

    func checkForUpdatesInBackground() {
        steps.append(.check)
    }
}

@Suite("startSelfUpdates")
@MainActor
struct SelfUpdatesTests {
    @Test("a build marked as updating itself starts its updater, then checks")
    func markedBuild() {
        let updater = RecordingUpdater()
        startSelfUpdates(
            of: updater,
            infoDictionary: ["BaeSelfUpdates": true]
        )
        #expect(updater.steps == [.start, .check])
    }

    @Test(
        "any other build starts no updater",
        arguments: [["BaeSelfUpdates": false], [:]]
    )
    func unmarkedBuild(infoDictionary: [String: Bool]) {
        let updater = RecordingUpdater()
        startSelfUpdates(of: updater, infoDictionary: infoDictionary)
        #expect(updater.steps.isEmpty)
    }
}
