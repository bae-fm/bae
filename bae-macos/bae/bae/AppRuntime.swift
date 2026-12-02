import Foundation

/// What this process is running as: the installed app, an Xcode preview, or a
/// unit-test host, which starts none of the app's services.
enum AppRuntime: Equatable {
    case application
    case preview
    case testHost

    init(environment: [String: String]) {
        if Self.isPreview(environment: environment) {
            self = .preview
        }
        else if Self.isTestHost(environment: environment) {
            self = .testHost
        }
        else {
            self = .application
        }
    }

    var startsApplicationServices: Bool {
        self == .application
    }

    private static func isPreview(environment: [String: String]) -> Bool {
        environment["XCODE_RUNNING_FOR_PREVIEWS"] == "1"
    }

    private static func isTestHost(environment: [String: String]) -> Bool {
        #if DEBUG
            if environment["BAE_UI_TESTING"] == "1" {
                return false
            }
        #endif
        return environment["XCTestConfigurationFilePath"] != nil
    }

    #if BAE_TEST_KEYRING
        /// A UI test's launch, whose keys stay in an in-memory keychain.
        static func usesTestKeyring(environment: [String: String]) -> Bool {
            environment["BAE_UI_TESTING"] == "1"
        }
    #endif

    #if BAE_DEV_RESET
        /// The profile `--dev-reset <profile path>` names: the launch wipes
        /// this Mac's libraries and recreates one from it. `nil` without the
        /// argument.
        static func devResetProfilePath(arguments: [String]) -> String? {
            guard let flag = arguments.firstIndex(of: "--dev-reset") else {
                return nil
            }
            let value = arguments.index(after: flag)
            precondition(
                value < arguments.endIndex,
                "--dev-reset needs a profile path"
            )
            return arguments[value]
        }
    #endif

    #if DEBUG
        static func createsLibraryForUITesting(
            environment: [String: String]
        ) -> Bool {
            environment["BAE_UI_TESTING_CREATE_LIBRARY"] == "1"
        }

        /// The folder a UI test names to have the app record its main
        /// window while it runs: a picture of the window on every display
        /// frame that changes it, and the album grid's facts on every layout
        /// pass (`MotionRecorder`). `nil` records nothing.
        static func motionRecordingFolder(
            environment: [String: String]
        ) -> URL? {
            environment["BAE_UI_TESTING_MOTION_FOLDER"]
                .map { URL(fileURLWithPath: $0, isDirectory: true) }
        }

        /// The JSON file naming the state a UI test opens the app on, which
        /// bae-library's `LibraryFixture` reads.
        static func libraryFixtureForUITesting(
            environment: [String: String]
        ) -> String? {
            environment["BAE_UI_TESTING_LIBRARY_FIXTURE"]
        }
    #endif
}
