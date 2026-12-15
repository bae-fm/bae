import BaeKit
import BaeKitServices
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// The fake host and the progress objects it hands out in place of the
/// bridge's, which a real host makes.
@MainActor
@Suite("FakeBridgeHost")
struct FakeBridgeHostTests {
    @Test("a device with no library lists none, in the turn the test gives")
    func anEmptyDeviceListsNoLibraries() async throws {
        let host = FakeBridgeHost.emptyDevice()
        let listing = Task { try await host.listLibraries() }
        try await Wait.until { host.line.owed == 1 }

        host.line.handOnNext()
        let listed = try await listing.value

        #expect(listed.libraries.isEmpty)
        #expect(!listed.hasLibraries)
        #expect(host.line.calls.all == [RecordedCall("listLibraries")])
    }

    @Test("a device lists the libraries its test gives, as they change")
    func aDeviceListsItsLibraries() async throws {
        let host = FakeBridgeHost.deviceWithALibrary()
        host.libraries.append(.fake(id: "library-2", name: "Second"))
        let listing = Task { try await host.listLibraries() }
        try await Wait.until { host.line.owed == 1 }

        host.line.handOnNext()
        let listed = try await listing.value

        #expect(listed.libraries.map(\.id) == ["library-1", "library-2"])
        #expect(listed.hasLibraries)
    }

    @Test("the steps of an open, a close and a setup are made with no core")
    func progressObjectsNeedNoCore() throws {
        let host = FakeBridgeHost()

        let opening = host.openProgress()
        let closing = host.closingSteps()
        let setup = host.setupSteps()

        #expect(type(of: opening.opening) != BridgeLibraryOpening.self)
        #expect(type(of: closing.closing) != BridgeLibraryClosing.self)
        #expect(type(of: setup.setup) != BridgeLibrarySetup.self)
    }

    @Test(
        "an attempt over the fake host runs on setups and openings of the fake"
    )
    func aBootstrapRunsOnFakeSetups() async throws {
        final class Restoring: FakeBridgeHost, @unchecked Sendable {
            let setups = CallLog<ObjectIdentifier>()

            init() { super.init() }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("made by init()")
            }

            override func restoreFromCode(
                code: String,
                credentials _: BridgeS3Credentials?,
                deviceName _: String,
                setup: BridgeLibrarySetup,
                cancellation _: BridgeCancellation
            ) async throws -> BridgeBootstrapResult {
                setups.record(ObjectIdentifier(setup))
                throw CancellationError()
            }
        }
        let host = Restoring()
        let bootstrap = host.bootstrap(deviceName: "Test Mac")

        _ = try? await bootstrap.restore(code: "CODE", credentials: nil)

        #expect(host.setups.all.count == 1)
    }

    @Test("a call no test fakes stops, naming the host and the call")
    func anUnfakedCallStops() async throws {
        let result = await #expect(
            processExitsWith: .signal(SIGTRAP),
            observing: [\.standardErrorContent]
        ) {
            let host = FakeBridgeHost()
            let setup = await MainActor.run { host.setupSteps().setup }
            _ = try await host.restoreFromCode(
                code: "CODE",
                credentials: nil,
                deviceName: "Test Mac",
                setup: setup,
                cancellation: BridgeCancellation()
            )
        }
        let exit = try #require(result)
        let message = try #require(
            String(bytes: exit.standardErrorContent, encoding: .utf8)
        )
        #expect(
            message.contains(
                "a handle-less FakeBridgeHost reached core from restoreFromCode"
            )
        )
    }
}
