import Testing

@testable import MacServices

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
    @Test("a release build starts its updater, then checks")
    func releaseBuild() {
        let updater = RecordingUpdater()
        startSelfUpdates(of: updater, build: .release)
        #expect(updater.steps == [.start, .check])
    }

    @Test("a dev build starts no updater")
    func devBuild() {
        let updater = RecordingUpdater()
        startSelfUpdates(of: updater, build: .dev)
        #expect(updater.steps.isEmpty)
    }
}
