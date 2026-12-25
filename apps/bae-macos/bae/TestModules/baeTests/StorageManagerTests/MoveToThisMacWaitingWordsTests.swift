import BaeKit
import Foundation
import ReleaseEditing
import StorageCells
import Testing

/// What the Mac says of a move to This Mac that is queued, counted or failed.
@Suite("Words for a move to This Mac that waits")
struct MoveToThisMacWaitingWordsTests {
    @Test("a queued, counted or failed move names This Mac")
    func desktopMoveWords() throws {
        #expect(BridgeImportDestination.thisDevice.title == "This Mac")
        #expect(
            BridgeDownloadKind.moveToThisDevice.queuedLabel
                == "Queued to move to This Mac"
        )
        #expect(
            BridgeDownloadKind.moveToThisDevice.failedLabel
                == "Could not move to This Mac"
        )

        func line(_ key: String, _ count: UInt64) -> String {
            BridgeCountLabel(key: key, count: count).localizedLine
        }
        #expect(
            line("core.queue.moving_to_this_device", 1)
                == "1 moving to This Mac"
        )
        #expect(
            line("core.queue.queued_to_move_to_this_device", 3)
                == "3 queued to move to This Mac"
        )
        #expect(line("core.queue.queued_behind_move", 3) == "3 queued")
        #expect(line("core.queue.pinning", 3) == "3 pinning")

        // The app shows the Mac's language, so the test reads Polish from the
        // strings the app ships.
        let polish = try #require(
            Bundle.baeKit.path(forResource: "pl", ofType: "lproj")
                .flatMap(Bundle.init(path:))
        )
        let format = polish.localizedString(
            forKey: "core.queue.queued_to_move_to_this_device",
            value: nil,
            table: "Core"
        )
        #expect(
            String(format: format, locale: Locale(identifier: "pl"), 3)
                == "w kolejce do przeniesienia na ten Mac: 3"
        )
    }
}
