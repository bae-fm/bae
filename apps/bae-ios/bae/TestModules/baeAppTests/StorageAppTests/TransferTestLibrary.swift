import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

@MainActor
enum TransferTestLibrary {
    static func show(_ library: FakeLibrary, for test: HostedTestCase) async throws -> HostedScreen
    {
        try await HostedScreen.fakeLibrary(library, showing: "Twelve Discs", for: test)
    }

    static func pinningLine(paused: Bool = false) -> BridgeDownloadQueueActivity {
        BridgeDownloadQueueActivity(
            batch: BridgeTransferBatch(done: 1, total: 3),
            wait: paused ? .transfer(wait: .paused) : nil,
            paused: paused
        )
    }

    static func showActivity(paused: Bool = false, in library: FakeLibrary) {
        library.handle.fakeSync.syncIndicator.values.owe(
            BridgeSyncIndicator(
                ring: paused ? nil : .fills(line: .pinning),
                held: paused,
                metadataWaiting: false,
                failure: nil,
                fullDisk: nil
            )
        )
        library.handle.fakeSync.pinningLine.values.owe(pinningLine(paused: paused))
    }
}

extension FakeLibrary {
    /// Checks the calls to one bridge method since the interaction started.
    func expectCall(
        _ name: String,
        _ arguments: String = "",
        since start: Int = 0,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        XCTAssertEqual(
            self.line.calls.all.dropFirst(start).filter { $0.name == name }.map(\.arguments),
            [arguments],
            file: file,
            line: line
        )
    }
}
