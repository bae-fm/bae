import AppKit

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

    /// The activation policy the process adopts as it launches: the
    /// installed app is a regular app. A test host keeps the background-only
    /// policy of its Info.plist while it launches, so that macOS does not
    /// activate it, and a preview adopts none.
    var activationPolicy: NSApplication.ActivationPolicy? {
        switch self {
        case .application: .regular
        case .testHost, .preview: nil
        }
    }

    /// The activation policy the process adopts once it has launched: a test
    /// host becomes an accessory app, with no Dock icon or menu bar, which a
    /// test can activate and whose windows can become key.
    var launchedActivationPolicy: NSApplication.ActivationPolicy? {
        self == .testHost ? .accessory : nil
    }

    /// Whether the app's launch prepares Vision's text reading. A UI test's
    /// launch does not, so that it reads only the pictures its test imports.
    static func preparesTextReading(environment: [String: String]) -> Bool {
        !isUITest(environment: environment)
    }

    private static func isPreview(environment: [String: String]) -> Bool {
        environment["XCODE_RUNNING_FOR_PREVIEWS"] == "1"
    }

    private static func isTestHost(environment: [String: String]) -> Bool {
        !isUITest(environment: environment)
            && environment["XCTestConfigurationFilePath"] != nil
    }

    /// Whether a UI test launched this process. A build without `DEBUG` treats
    /// no launch as a UI test's.
    private static func isUITest(environment: [String: String]) -> Bool {
        #if DEBUG
            environment["BAE_UI_TESTING"] == "1"
        #else
            false
        #endif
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

        /// Whether a UI test's launch leaves the primary window to the test:
        /// the app starts with its services and opens its library, and the
        /// test opens the windows it drives.
        static func opensNoWindowForUITesting(
            environment: [String: String]
        ) -> Bool {
            environment["BAE_UI_TESTING_NO_MAIN_WINDOW"] == "1"
        }

        /// The display a UI test's launch opens each window on, which the
        /// test names by its display number in `BAE_UI_TESTING_DISPLAY`:
        /// the display builds leased to the run. `nil` when the launch names
        /// no display. A launch that names a display `screens` does not list
        /// fails.
        static func screenForUITesting(
            environment: [String: String],
            screens: [NSScreen]
        ) -> NSScreen? {
            guard let named = environment["BAE_UI_TESTING_DISPLAY"] else {
                return nil
            }
            guard let id = UInt32(named),
                let screen = screens.first(where: { $0.displayNumber == id })
            else {
                preconditionFailure(
                    "AppKit lists no display \(named) for the UI test's windows"
                )
            }
            return screen
        }

        /// The JSON file naming the state a UI test opens the app on, which
        /// bae-app-base's `LibraryFixture` reads.
        static func libraryFixtureForUITesting(
            environment: [String: String]
        ) -> String? {
            environment["BAE_UI_TESTING_LIBRARY_FIXTURE"]
        }
    #endif
}
