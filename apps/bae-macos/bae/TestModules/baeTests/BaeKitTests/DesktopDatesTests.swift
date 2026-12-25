import BaeKit
import Foundation
import Testing

@Suite("Desktop dates")
struct DesktopDatesTests {
    @Test("a sync under a second old reads as one second old")
    func desktopDatesSubsecondSyncReadsAsElapsed() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        #expect(
            (now - 0.25).agoLine(now: now, locale: Locale(identifier: "en_US"))
                == "1 second ago"
        )
    }
}
