import BaeKit
import Testing

@testable import bae

@MainActor
@Suite("The album head's release lines")
struct MacAlbumHeaderLinesTests {
    private var release: ReleaseDetail {
        AlbumDetail(bridge: PreviewData.boardAlbumDetail()).shownRelease
    }

    @Test("Less shows no release line")
    func lessShowsNone() {
        #expect(MacAlbumHeader.releaseLines(release, at: .less).isEmpty)
    }

    @Test("More shows the edition line, then the copy line")
    func moreShowsEditionThenCopy() {
        let release = release
        #expect(!release.editionLine.isEmpty)
        #expect(!release.copyLine.isEmpty)
        #expect(
            MacAlbumHeader.releaseLines(release, at: .more)
                == [release.editionLine, release.copyLine]
        )
    }

    @Test("More leaves out a line the release has nothing to say for")
    func moreLeavesOutAnEmptyLine() {
        var release = release
        release.editionLine = ""
        #expect(
            MacAlbumHeader.releaseLines(release, at: .more)
                == [release.copyLine]
        )
    }
}
