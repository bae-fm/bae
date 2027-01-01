import BaeKit
import Testing

@testable import StorageManager

/// What the Mac that keeps the library says of original files it cannot read.
@Suite("Words for a missing or changed original")
struct OriginalNoticeWordsTests {
    private func originals(
        _ problem: BridgeOriginalProblem,
        _ files: UInt32
    ) -> BridgeUnavailableOriginals {
        BridgeUnavailableOriginals(
            problem: problem,
            fileName: "01 Harbor Lights.flac",
            files: files
        )
    }

    @Test("one file is named")
    func oneFile() {
        #expect(
            originals(.missing, 1).noticeTitle
                == "01 Harbor Lights.flac is missing"
        )
        #expect(
            originals(.changed, 1).noticeTitle
                == "01 Harbor Lights.flac has changed"
        )
        for problem in [BridgeOriginalProblem.permissionDenied, .unreadable] {
            #expect(
                originals(problem, 1).noticeTitle
                    == "bae cannot open 01 Harbor Lights.flac"
            )
        }
    }

    @Test("several files are counted")
    func severalFiles() {
        #expect(originals(.missing, 3).noticeTitle == "3 files are missing")
        #expect(originals(.changed, 3).noticeTitle == "3 files have changed")
        #expect(
            originals(.unreadable, 3).noticeTitle == "bae cannot open 3 files"
        )
        #expect(
            originals(.missing, 3).noticeAdvice
                == "Put them back in their folder, or connect the drive they are on."
        )
    }
}
