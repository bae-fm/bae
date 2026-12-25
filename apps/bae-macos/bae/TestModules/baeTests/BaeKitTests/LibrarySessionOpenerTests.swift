import BaeKit
import BaeKitServices
import FakeCore
import Foundation
import Testing

@testable import baeTestSupport

/// Exercises the shared `LibrarySessionOpener` decision flow through its two
/// injected seams — a fake `LibrarySessionHandle` (standing in for the global
/// `initApp` the opener can't otherwise run in a test) and a `makeService`
/// factory that must not run on any of these paths. `LibrarySessionOpeningTests`
/// tests the `.opened` path, which makes an `AppService`; the keychain,
/// supersede, and teardown decisions that precede it are tested here.
@MainActor
@Suite("LibrarySessionOpener")
struct LibrarySessionOpenerTests {
    private let host = FakeBridgeHost()

    private typealias TestOpener = LibrarySessionOpener<FakeHandle, AppService>

    @Test("a keychain that refused is not a failure the user has to act on")
    func refusedKeychainIsItsOwnOutcome() async {
        let opener = TestOpener(
            makeHandle: { _, _ in
                throw BridgeOpenError.KeychainLocked(
                    error: .Diagnostic(
                        category: .keyringLocked,
                        detail: "the OS keychain refused the read"
                    )
                )
            },
            makeService: { _, _, _ in
                Issue.record("makeService must not run for a refused keychain")
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            libraryId: "lib-1",
            progress: host.openProgress()
        ) { waiter.record($0) }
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
            makeHandle: { _, _ in
                throw BridgeOpenError.Failed(
                    error: .Diagnostic(
                        category: .keyring,
                        detail: "the keyring is broken"
                    )
                )
            },
            makeService: { _, _, _ in
                Issue.record("makeService must not run for a failed open")
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            libraryId: "lib-1",
            progress: host.openProgress()
        ) { waiter.record($0) }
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
        // The first open parks in its injected `initApp` until released, so the
        // second open reliably supersedes it before it can land.
        let gate = DispatchSemaphore(value: 0)
        let parked = FakeHandle(config: makeConfig())
        let opener = TestOpener(
            makeHandle: { libraryId, _ in
                guard libraryId == "parked" else { throw OpenError() }
                gate.wait()
                return parked
            },
            makeService: { _, _, _ in
                Issue.record("makeService must not run in the supersede test")
                fatalError("unreachable")
            }
        )

        let first = OutcomeWaiter()
        let second = OutcomeWaiter()
        opener.open(
            libraryId: "parked",
            progress: host.openProgress()
        ) { first.record($0) }
        opener.open(
            libraryId: "failing",
            progress: host.openProgress()
        ) { second.record($0) }

        // The second open runs to completion while the first is parked.
        let secondOutcome = await second.value()
        guard case .failed = secondOutcome else {
            Issue.record(
                "second open should yield .failed, got \(secondOutcome)"
            )
            return
        }

        // Release the first; it resumes past its cancellation check, closes the
        // library it opened and reports that it was superseded.
        gate.signal()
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
            makeHandle: { _, _ in handle },
            makeService: { _, _, _ in
                Issue.record(
                    "makeService must not run when the outbox seed fails"
                )
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            libraryId: "lib-3",
            progress: host.openProgress()
        ) { waiter.record($0) }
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
            makeHandle: { _, _ in handle },
            makeService: { _, _, _ in
                Issue.record("makeService must not run when the read fails")
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            libraryId: "lib-4",
            progress: host.openProgress()
        ) { waiter.record($0) }
        let outcome = await waiter.value()

        guard case .failed(let error, let cleanup) = outcome else {
            Issue.record("the open should fail, got \(outcome)")
            return
        }
        #expect(error as? BridgeError == settings)
        #expect(cleanup as? BridgeError == close)
        #expect(handle.didClose)
    }

    @Test("a bootstrapped store opens its own handle, not one by id")
    func retainedHandleSkipsTheFactory() async {
        struct SeedError: Error {}
        let retained = FakeHandle(
            config: makeConfig(),
            outbox: .failure(SeedError())
        )
        let opener = TestOpener(
            makeHandle: { _, _ in
                Issue.record("a bootstrapped store must not reopen by id")
                fatalError("unreachable")
            },
            makeService: { _, _, _ in
                Issue.record("makeService must not run when the seed fails")
                fatalError("unreachable")
            }
        )

        let waiter = OutcomeWaiter()
        opener.open(
            makeHandle: { retained },
            onOutcome: { waiter.record($0) }
        )
        guard case .failed = await waiter.value() else {
            Issue.record("the retained handle's failed seed should fail")
            return
        }
        #expect(retained.didClose)
    }
}

// MARK: - Fixtures

extension LibrarySessionOpenerTests {
    private func makeConfig() -> BridgeConfig {
        .test()
    }

    /// Replaces an open whose handle is still opening with a second open, then
    /// fails the first one's handle with `failure` and gives its outcome.
    private func outcomeOfReplacedOpen(
        failingWith failure: any Error
    ) async -> TestOpener.Outcome {
        struct SecondOpenError: Error {}
        let gate = DispatchSemaphore(value: 0)
        let opener = TestOpener(
            makeHandle: { libraryId, _ in
                guard libraryId == "parked" else { throw SecondOpenError() }
                gate.wait()
                throw failure
            },
            makeService: { _, _, _ in
                Issue.record("makeService must not run when both opens fail")
                fatalError("unreachable")
            }
        )

        let first = OutcomeWaiter()
        let second = OutcomeWaiter()
        opener.open(
            libraryId: "parked",
            progress: host.openProgress()
        ) { first.record($0) }
        opener.open(
            libraryId: "replacing",
            progress: host.openProgress()
        ) { second.record($0) }

        _ = await second.value()
        gate.signal()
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
