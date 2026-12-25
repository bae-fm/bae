import AppKit
import BaeKit
import BaeKitStore
import SwiftUI
import Testing

@testable import AlbumPage
@testable import Fixtures
@testable import MacServices
@testable import baeTestSupport

@MainActor
@Suite("The album head's release lines")
struct MacAlbumHeaderLinesTests {
    @Test("The album header draws artist connectors in the primary text color")
    func artistConnectorsUsePrimaryColor() async throws {
        let artists = BridgeCreditLine(names: [
            BridgeCreditedName(
                name: "Artist A",
                join: .unrecognized(text: " with "),
                link: .artist(id: "a")
            ),
            BridgeCreditedName(
                name: "Artist B",
                join: nil,
                link: .artist(id: "b")
            ),
        ])
        let host = NSHostingView(
            rootView: MacAlbumHeader(
                title: "Album",
                artists: artists,
                year: nil,
                onOpenArtist: { _ in },
                detail: PreviewData.boardAlbumDetail().detail,
                albumHeadDetail: .less,
                onSelectRelease: { _ in },
                onPlay: {},
                onShowDetails: {},
                rating: .hidden
            ) {}
            .environment(BugReports.recording())
        )
        host.frame = CGRect(x: 0, y: 0, width: 600, height: 300)
        try await SnapshotTestSupport.settle(host)
        let line = try #require(
            SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextView }
                .first { $0.string == artists.text }
        )
        let words = try #require(line.textStorage)
        let connector = (words.string as NSString).range(of: " with ")
        try #require(connector.location != NSNotFound)
        let color = try #require(
            words.attribute(
                .foregroundColor,
                at: connector.location,
                effectiveRange: nil
            ) as? NSColor
        )
        host.effectiveAppearance.performAsCurrentDrawingAppearance {
            let actual = color.usingColorSpace(.sRGB)
            let expected = NSColor(Theme.textPrimary).usingColorSpace(.sRGB)
            #expect(actual != nil)
            #expect(actual == expected)
        }
    }

    private var release: ReleaseDetail {
        PreviewData.boardAlbumDetail().detail.shownRelease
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
