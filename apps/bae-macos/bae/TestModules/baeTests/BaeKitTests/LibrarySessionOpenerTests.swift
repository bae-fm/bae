import BaeKit
import BaeKitServices
import FakeCore
import Foundation
import Testing

@testable import baeTestSupport

/// Exercises the shared `LibrarySessionOpener` decision flow over a fake
/// `LibrarySessionHandle` that each test's open acquires and a `makeService`
/// factory that must not run on any of these paths. `LibrarySessionOpeningTests`
/// tests the `.opened` path, which makes an `AppService`; the keychain,
/// supersede, and teardown decisions that precede it are tested here.
@MainActor
@Suite("LibrarySessionOpener")
struct LibrarySessionOpenerTests {
    private typealias TestOpener = LibrarySessionOpener<FakeHandle, AppService>

    @Test("a keychain that refused is not a failure the user has to act on")
    func refusedKeychainIsItsOwnOutcome() async {
        let opener = TestOpener(
            makeService: { _, _, _ in
                Issue.record("makeService must not run for a refused keychain")
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            {
                throw BridgeOpenError.KeychainLocked(
                    error: .Diagnostic(
                        category: .keyringLocked,
                        detail: "the OS keychain refused the read"
                    )
                )
            },
            onOutcome: { waiter.record($0) }
        )
        let outcome = await waiter.value()

        guard case .keychainLocked = outcome else {
            Issue.record(
                "a refused keychain should yield .keychainLocked, got \(outcome)"
            )
            return
        }
    }

    @Test("every other open failure is still a failure")
    func otherOpenFailuresStillFail() async {
        let opener = TestOpener(
            makeService: { _, _, _ in
                Issue.record("makeService must not run for a failed open")
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            {
                throw BridgeOpenError.Failed(
                    error: .Diagnostic(
                        category: .keyring,
                        detail: "the keyring is broken"
                    )
                )
            },
            onOutcome: { waiter.record($0) }
        )
        let outcome = await waiter.value()

        guard case .failed = outcome else {
            Issue.record(
                "a broken keyring should yield .failed, got \(outcome)"
            )
            return
        }
    }

    @Test(
        "a superseding open cancels the first, which closes its library and reports .superseded"
    )
    func librarySessionSupersedesAnOpenAndClosesItsHandle() async {
        struct OpenError: Error {}
        // The first open waits until the second replaces it, so it can't land
        // before.
        let parked = FakeHandle(config: makeConfig())
        let opener = TestOpener(
            makeService: { _, _, _ in
                Issue.record("makeService must not run in the supersede test")
                fatalError("unreachable")
            }
        )

        let first = OutcomeWaiter()
        let second = OutcomeWaiter()
        opener.open(
            {
                await Self.untilReplaced()
                return (parked, nil)
            },
            onOutcome: { first.record($0) }
        )
        opener.open(
            { throw OpenError() },
            onOutcome: { second.record($0) }
        )

        let secondOutcome = await second.value()
        guard case .failed = secondOutcome else {
            Issue.record(
                "second open should yield .failed, got \(secondOutcome)"
            )
            return
        }

        // The first closes the library it opened and reports that it was
        // superseded.
        let firstOutcome = await first.value()
        guard case .superseded = firstOutcome else {
            Issue.record("first open should be superseded, got \(firstOutcome)")
            return
        }
        #expect(parked.didClose)
    }

    @Test("a replaced open that fails is superseded")
    func aReplacedOpenThatFailsIsSuperseded() async {
        struct OpenError: Error {}
        let outcome = await outcomeOfReplacedOpen(failingWith: OpenError())

        guard case .superseded = outcome else {
            Issue.record("the replaced open should be superseded: \(outcome)")
            return
        }
    }

    @Test("a replaced open that meets a locked keychain is superseded")
    func aReplacedOpenThatMeetsALockedKeychainIsSuperseded() async {
        let outcome = await outcomeOfReplacedOpen(
            failingWith: BridgeOpenError.KeychainLocked(
                error: .Diagnostic(
                    category: .keyringLocked,
                    detail: "the OS keychain refused the read"
                )
            )
        )

        guard case .superseded = outcome else {
            Issue.record("the replaced open should be superseded: \(outcome)")
            return
        }
    }

    @Test("a failed outbox seed closes the library and reports .failed")
    func outboxSeedFailureClosesTheLibrary() async {
        struct SeedError: Error {}
        let handle = FakeHandle(
            config: makeConfig(),
            outbox: .failure(SeedError())
        )
        let opener = TestOpener(
            makeService: { _, _, _ in
                Issue.record(
                    "makeService must not run when the outbox seed fails"
                )
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            { (handle, nil) },
            onOutcome: { waiter.record($0) }
        )
        let outcome = await waiter.value()

        guard case .failed(let error, cleanup: nil) = outcome else {
            Issue.record(
                "a failed outbox seed should yield .failed, got \(outcome)"
            )
            return
        }
        #expect(error is SeedError)
        #expect(handle.didClose)
    }

    @Test("a failed settings read and a failed close are both kept")
    func librarySessionFailsWithTheSettingsAndTheCloseFailures() async {
        let settings = BridgeError.Diagnostic(
            category: .config,
            detail: "the settings are broken"
        )
        let close = BridgeError.Diagnostic(
            category: .internal,
            detail: "the library stays open"
        )
        let handle = FakeHandle(
            config: makeConfig(),
            outbox: .failure(settings),
            closeFailure: close
        )
        let opener = TestOpener(
            makeService: { _, _, _ in
                Issue.record("makeService must not run when the read fails")
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            { (handle, nil) },
            onOutcome: { waiter.record($0) }
        )
        let outcome = await waiter.value()

        guard case .failed(let error, let cleanup) = outcome else {
            Issue.record("the open should fail, got \(outcome)")
            return
        }
        #expect(error as? BridgeError == settings)
        #expect(cleanup as? BridgeError == close)
        #expect(handle.didClose)
    }
}

// MARK: - Fixtures

extension LibrarySessionOpenerTests {
    private func makeConfig() -> BridgeConfig {
        .test()
    }

    /// Returns once another open replaces the one that waits here.
    private nonisolated static func untilReplaced() async {
        let (never, hold) = AsyncStream.makeStream(of: Never.self)
        for await _ in never {}
        withExtendedLifetime(hold) {}
    }

    /// Replaces an open that is still under way with a second open, then
    /// fails the first with `failure` and gives its outcome.
    private func outcomeOfReplacedOpen(
        failingWith failure: any Error
    ) async -> TestOpener.Outcome {
        struct SecondOpenError: Error {}
        let opener = TestOpener(
            makeService: { _, _, _ in
                Issue.record("makeService must not run when both opens fail")
                fatalError("unreachable")
            }
        )

        let first = OutcomeWaiter()
        let second = OutcomeWaiter()
        opener.open(
            {
                await Self.untilReplaced()
                throw failure
            },
            onOutcome: { first.record($0) }
        )
        opener.open(
            { throw SecondOpenError() },
            onOutcome: { second.record($0) }
        )

        _ = await second.value()
        return await first.value()
    }

    /// Collects the single outcome one `open` delivers and lets a test await it,
    /// whichever order the delivery and the await happen in. The outcome is not
    /// `Sendable` (it carries `any Error`), so it stays on the main actor: the
    /// continuation only signals arrival, and the value is read back here.
    @MainActor
    private final class OutcomeWaiter {
        private var stored: TestOpener.Outcome?
        private var arrival: CheckedContinuation<Void, Never>?

        func record(_ outcome: TestOpener.Outcome) {
            stored = outcome
            arrival?.resume()
            arrival = nil
        }

        func value() async -> TestOpener.Outcome {
            if stored == nil {
                await withCheckedContinuation { arrival = $0 }
            }
            guard let stored else {
                fatalError("outcome recorded before the arrival signal resumed")
            }
            return stored
        }
    }
}

/// A hand-built `LibrarySessionHandle` for the opener tests: it answers the
/// reads the opener makes off a real `AppHandle` and records whether its library
/// was closed, so a test can assert the seed-failure teardown ran.
private final class FakeHandle: LibrarySessionHandle, @unchecked Sendable {
    let config: BridgeConfig
    let outbox: Result<Bool, any Error>
    /// What `closeLibrary` fails with, none for a close that succeeds.
    let closeFailure: (any Error)?
    private let closeFlag = Flag()

    init(
        config: BridgeConfig,
        outbox: Result<Bool, any Error> = .success(false),
        closeFailure: (any Error)? = nil
    ) {
        self.config = config
        self.outbox = outbox
        self.closeFailure = closeFailure
    }

    var didClose: Bool { closeFlag.isSet }

    func settings() -> BridgeSettings { FakeSettings(config: config) }
    func getUploadsPaused() async throws -> Bool {
        try outbox.get()
    }
    func closeLibrary(closing _: BridgeLibraryClosing?) throws {
        closeFlag.set()
        if let closeFailure { throw closeFailure }
    }
}

/// The settings the opener reads off its fake handle.
private final class FakeSettings: BridgeSettings, @unchecked Sendable {
    private let config: BridgeConfig

    init(config: BridgeConfig) {
        self.config = config
        super.init(noHandle: BridgeSettings.NoHandle())
    }

    required init(unsafeFromHandle _: UInt64) {
        preconditionFailure("the opener fixture needs a config")
    }

    override func getConfig() async throws -> BridgeConfig { config }
    override func getSaving() async throws -> BridgeSaving {
        LibrarySessionSeed.fake.saving
    }
    override func getRecordedStorage() async throws -> BridgeRecordedStorage {
        .test()
    }
}

/// A one-way flag settable from any thread — the opener calls `closeLibrary()`
/// on the fake off the main actor, so the write and the test's later read cross
/// threads.
private final class Flag: @unchecked Sendable {
    private let lock = NSLock()
    private var value = false

    func set() {
        lock.lock()
        value = true
        lock.unlock()
    }

    var isSet: Bool {
        lock.lock()
        defer { lock.unlock() }
        return value
    }
}
