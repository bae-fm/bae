import BaeKit
import Foundation

// The fast streams of a library's opening, setup and closing, and of the
// playing track's held bytes.

extension LatestStream where Value == BridgeOpenProgress {
    /// How far an open of a library has come, while it runs a step; a
    /// preview's holds `value` and nothing feeds it.
    public static func openProgress(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) in
            if case .openProgress(let progress) = value {
                progress
            }
            else {
                nil
            }
        }
    }

    /// Fill with the steps of the open `opening` is handed to.
    public func feed(
        from opening: BridgeLibraryOpening,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a library open's steps"
        ) { opening.feedOpenSteps() }
    }
}

extension LatestStream where Value == SetupLine {
    /// How far a setup call has come, while it runs a step of its own or one
    /// coven runs setting storage up; a shot's holds `value` and nothing
    /// feeds it.
    public static func setupLines(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) -> SetupLine? in
            switch value {
            case .setupProgress(let progress):
                .step(progress)
            case .storageSetupProgress(let progress):
                .storage(progress)
            default:
                nil
            }
        }
    }

    /// Fill with the steps of the call `setup` is handed to.
    public func feed(
        from setup: BridgeLibrarySetup,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a setup call's steps"
        ) { setup.feedSetupSteps() }
    }
}

extension LatestStream where Value == BridgeBootstrapStep {
    /// The counted step a restore, join or reset runs, while it runs one; a
    /// preview's holds `value` and nothing feeds it.
    public static func bootstrapSteps(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) in
            if case .bootstrapStep(let step) = value {
                step
            }
            else {
                nil
            }
        }
    }

    /// Fill with the counted steps of the restore, join or reset `setup` is
    /// handed to.
    public func feed(
        from setup: BridgeLibrarySetup,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a setup's counted steps"
        ) { setup.feedSetupSteps() }
    }
}

extension LatestStream where Value == BridgeStorageSetupProgress {
    /// How far a storage setup has come, while it runs a step; a shot's
    /// holds `value` and nothing feeds it.
    public static func storageSetupProgress(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeStorageSetupProgress) in value
        }
    }

    /// Fill with the steps of the storage setup `setup` is handed to.
    public func feed(
        from setup: BridgeStorageSetupRun,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a storage setup's steps"
        ) { setup.feedSetupSteps() }
    }
}

extension LatestStream where Value == BridgeClosingProgress {
    /// The step a library's close runs, while it runs one; a shot's holds
    /// `value` and nothing feeds it.
    public static func closingSteps(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) in
            if case .closingStep(let progress) = value {
                progress
            }
            else {
                nil
            }
        }
    }

    /// Fill with the steps of the close `closing` is handed to.
    public func feed(
        from closing: BridgeLibraryClosing,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a library close's steps"
        ) { closing.feedClosingSteps() }
    }
}

extension LatestStream where Value == BridgeTrackBuffered {
    /// The parts of the playing track whose bytes this device holds, under
    /// its track id; a shot's holds `values` and nothing feeds it.
    public static func trackBuffered(holding values: [String: Value] = [:])
        -> LatestStream
    {
        LatestStream(holding: keyed(values)) {
            (value: BridgeTrackBuffered) in value
        }
    }

    /// Fill from core.
    public func feed(
        from appHandle: AppHandle,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read the playing track's held bytes"
        ) {
            appHandle.playback().feedTrackBuffered()
        }
    }
}
