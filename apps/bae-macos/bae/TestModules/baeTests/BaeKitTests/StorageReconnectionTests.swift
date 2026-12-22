import BaeKit
import BaeKitServices
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness

/// Signing in to the library's storage again from the Sync page: the
/// setup's steps show while the sign-in runs, a failure shows once it ends,
/// and a cancelled sign-in shows nothing.
@Suite("Storage reconnection", .timeLimit(.minutes(1)))
@MainActor
struct StorageReconnectionTests {
    private static func sync() -> Sync {
        Sync(followStorageSetup: {
            StorageSetupFollowing(
                staging: BridgeStorageSetupProgress(
                    step: .connecting,
                    key: "core.library.storage_setup_step.connecting",
                    done: 0,
                    total: 1,
                    fraction: nil
                ),
                finishing: false
            )
        })
    }

    @Test("the steps show while the sign-in runs and go once it signs in")
    func stepsWhileRunning() async throws {
        let reconnection = StorageReconnection()
        let (signedIn, signIn) = AsyncStream.makeStream(of: Void.self)
        reconnection.run(sync: Self.sync(), counting: nil) { _ in
            for await _ in signedIn { break }
            return BridgeStorageSetup(
                location: .dropbox(
                    location: .appFolder,
                    accountLabel: nil,
                    folderLabel: nil
                ),
                restoreCode: "CVR1"
            )
        }
        #expect(reconnection.isRunning)
        #expect(reconnection.steps != nil)

        signIn.yield()
        try await Wait.until { !reconnection.isRunning }

        #expect(!reconnection.isRunning)
        #expect(reconnection.steps == nil)
        #expect(reconnection.error == nil)
    }

    @Test("a failed sign-in shows why once it ends")
    func failureShows() async throws {
        let reconnection = StorageReconnection()
        reconnection.run(sync: Self.sync(), counting: nil) { _ in
            throw BridgeError.Diagnostic(category: .network, detail: "offline")
        }
        try await Wait.until { !reconnection.isRunning }

        #expect(reconnection.steps == nil)
        #expect(reconnection.error?.line != nil)
    }

    @Test("a cancelled sign-in shows nothing")
    func cancelShowsNothing() async throws {
        let reconnection = StorageReconnection()
        // The sign-in waits on a stream that never yields, which a cancel
        // ends.
        let (never, _) = AsyncStream.makeStream(of: Void.self)
        reconnection.run(sync: Self.sync(), counting: nil) { _ in
            for await _ in never {}
            try Task.checkCancellation()
            preconditionFailure("the sign-in ends only by its cancel")
        }
        reconnection.cancel()
        try await Wait.until { !reconnection.isRunning }

        #expect(!reconnection.isRunning)
        #expect(reconnection.error == nil)
    }

    @Test("a sign-in counts from the press until it ends")
    func countsFromThePress() async throws {
        let line = OwedAnswers()
        let reconnection = StorageReconnection()
        reconnection.run(sync: Self.sync(), counting: line.unanswered) { _ in
            throw BridgeError.Diagnostic(category: .network, detail: "offline")
        }
        #expect(line.unanswered.commandsRunning == 1)

        try await Wait.until { line.unanswered.commandsRunning == 0 }
        #expect(!reconnection.isRunning)
    }

    @Test("a sign-in that waits for the person to come back counts from then")
    func countsOnceThePersonIsBack() async throws {
        let line = OwedAnswers()
        let back = Notification.Name("StorageReconnectionTests.\(UUID())")
        let reconnection = StorageReconnection()
        let (signedIn, signIn) = AsyncStream.makeStream(of: Void.self)
        reconnection.run(
            sync: Self.sync(),
            counting: line.unanswered,
            after: back
        ) { _ in
            for await _ in signedIn { break }
            throw CancellationError()
        }
        #expect(line.unanswered.commandsRunning == 0)

        // The run listens once its task starts, so the test posts until the
        // run hears one.
        while line.unanswered.commandsRunning == 0 {
            NotificationCenter.default.post(name: back, object: nil)
            await Task.yield()
        }
        signIn.yield()
        try await Wait.until { line.unanswered.commandsRunning == 0 }
        #expect(!reconnection.isRunning)
    }
}
