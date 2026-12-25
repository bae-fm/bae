#if BAE_DEV_RESET
    import AppKit
    import BaeKit
    import BaeKitStore
    import FakeCore
    import Foundation
    import Testing

    @testable import ShotsHarness
    @testable import bae
    @testable import baeAppHost
    @testable import baeAppTestSupport
    @testable import baeTestSupport

    /// A dev build's `--dev-reset` launch: the loading screen while core makes
    /// the profile's library, then that library, or the welcome screen saying
    /// why it failed.
    ///
    /// No work budget: the reset runs at launch, with no input.
    @MainActor
    @Suite("Dev reset", .serialized)
    struct DevResetTests {
        @Test("A dev reset launch opens the library it makes")
        func aDevResetLaunchOpensTheLibraryItMakes() async throws {
            let host = DevResetHost(libraries: [
                .fake(id: DevResetHost.made, name: "Made library")
            ])
            host.line.hold(call: "devReset")
            try await Self.launch(over: host) { app in
                try await Self.settle(app, over: host) {
                    try Self.words(of: app)
                        .contains("Setting up the library…")
                }
                #expect(host.openedHandle.value == nil)

                try #require(host.line.handOnHeld(call: "devReset"))
                try await Self.settle(app, over: host) { app.libraryIsOpen }
                #expect(
                    host.line.calls.all.filter { $0.name == "devReset" }
                        == [RecordedCall("devReset", "dev, Test Mac")]
                )
                #expect(
                    app.delegate.appService?.libraryId == DevResetHost.made
                )
            }
        }

        @Test("A failed dev reset says why on the welcome screen")
        func aFailedDevResetShowsWhyOnTheWelcome() async throws {
            let host = DevResetHost(libraries: [
                .fake(id: "kept", name: "Kept library")
            ])
            host.failure.change {
                $0 = .Diagnostic(
                    category: .config,
                    detail: "an open profile file"
                )
            }
            try await Self.launch(over: host) { app in
                try await Self.settle(app, over: host) {
                    try Self.words(of: app).contains("Kept library")
                }
                let words = try Self.words(of: app)
                #expect(words.contains("Dev reset failed"), "\(words)")
                #expect(
                    words.contains(
                        "Nothing after the failed step ran. Fix what the error names, then run scripts/reset-bae.py again."
                    ),
                    "\(words)"
                )
                #expect(!words.contains("Retry"), "\(words)")
                #expect(app.libraryIsOpen == false)
                #expect(host.openedHandle.value == nil)
            }
        }

        /// Launches the app over `host` as `--dev-reset` with a profile file
        /// does, and runs `body`.
        private static func launch(
            over host: DevResetHost,
            _ body: (FakeWelcomeApp) async throws -> Void
        ) async throws {
            let profile = FileManager.default.temporaryDirectory
                .appendingPathComponent("dev-reset-\(UUID().uuidString).toml")
            // Core refuses a profile that others can read, since it holds
            // credentials.
            try #require(
                FileManager.default.createFile(
                    atPath: profile.path,
                    contents: Data(Self.profile.utf8),
                    attributes: [.posixPermissions: 0o600]
                )
            )
            defer {
                #expect(throws: Never.self) {
                    try FileManager.default.removeItem(at: profile)
                }
            }
            let wiring = host.wiring()
            try await FakeWelcomeApp.with(
                host: host,
                wiring: wiring,
                scannerCamera: { _ in .unavailable },
                openLocalHandle: wiring.openHandle,
                launch: { $0.runDevReset(profilePath: profile.path) },
                body
            )
        }

        private static let profile = """
            library_name = "dev"
            creator_name = "Dev Creator"
            identify_automatically = false
            import_when_identified = false

            [s3]
            endpoint = "https://storage.example.test"
            region = "region-1"
            bucket = "bucket-name"
            access_key_id = "access-key-id"
            secret_access_key = "secret-access-key"

            [discogs]
            token = "discogs-token"
            """

        private static func settle(
            _ app: FakeWelcomeApp,
            over host: FakeBridgeHost,
            until condition: @MainActor () throws -> Bool
        ) async throws {
            try await Wait.untilSettled(
                window: app.window,
                fake: host.line,
                condition
            )
        }

        private static func words(of app: FakeWelcomeApp) throws -> [String] {
            try AccessibilityTree.read(
                of: app.window,
                subject: "the primary window"
            )
            .nodes
            .flatMap(\.namesAndValueWords)
        }
    }

    /// A host whose dev reset makes the library `made`, or fails with
    /// `failure`.
    private final class DevResetHost: FakeBridgeHost, @unchecked Sendable {
        static let made = "made"
        let failure = Recorded<BridgeError?>(nil)

        override func devReset(
            profile: BridgeDevResetProfile,
            deviceName: String,
            setup: BridgeLibrarySetup
        ) async throws -> String {
            try await line.call(
                "devReset",
                "\(profile.libraryName), \(deviceName)"
            ) { [failure] in
                if let error = failure.value { throw error }
                return Self.made
            }
        }
    }
#endif
