import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

@MainActor
enum TransferTestLibrary {
    static func show(_ library: FakeLibrary, for test: XCTestCase) async throws -> HostedScreen {
        try await HostedScreen.fakeLibrary(library, showing: "Twelve Discs", for: test)
    }

    static func pinningLine(paused: Bool = false) -> BridgeDownloadQueueActivity {
        BridgeDownloadQueueActivity(
            batch: BridgeTransferBatch(done: 1, total: 3),
            wait: paused ? .paused : nil,
            paused: paused
        )
    }

    static func showActivity(paused: Bool = false, in library: FakeLibrary) {
        library.handle.fakeSync.syncIndicator.values.owe(
            BridgeSyncIndicator(moving: !paused, held: paused, failure: nil)
        )
        library.handle.fakeSync.pinningLine.values.owe(pinningLine(paused: paused))
    }
}
