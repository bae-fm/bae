import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What a row's menu does for the row it opens on.
@MainActor
@Suite("The import row's menu")
struct ImportRowMenuTests {
    @Test(
        "an imported release's menu shows it in the library and runs core's offers"
    )
    func aRowsMenuOpensTheReleaseAndRunsCoresOffers() async throws {
        // The row draws with no cover, so the fake core needs no picture.
        var row = PreviewData.triageRowDoneImported
        row.cover = nil
        let title = "Album Title Sixteen"
        let track = "\(title) Track 1"
        let folder = Data("/imports/\(title)".utf8)
        let handle = Self.imported(
            row,
            folder: folder,
            album: Self.importedAlbum(title: title, track: track)
        )

        try await GridWindow.openFake(
            .landscape,
            handle: handle,
            minimumCardRows: 0
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try run.press("Imported, 1", as: .tab)
            try await run.settled("the imported row to load")
            let show = "Show in library"
            let reveal = "Reveal in Finder"
            // The row's menu takes the Mac's key focus for its life.
            try await run.withKeyFocus {
                try await Self.choose(
                    reveal,
                    of: [show, reveal],
                    as: .revealImportedRow,
                    until: { !run.panels.revealed.isEmpty },
                    in: run
                )
                try await Self.choose(
                    show,
                    of: [show, reveal],
                    as: .showRowInLibrary,
                    until: { try run.lists(track) },
                    in: run
                )
            }
            #expect(run.target.uiStore.activeSection == .library)
            #expect(run.panels.revealed == [folder])
            #expect(
                run.calls("import.candidateSourceFolders") == [
                    row.candidateKey.base64EncodedString()
                ]
            )
        }
    }

    @Test(
        "a folder that cannot be read says its name and reason once, and its menu shows it and keeps it as separate releases"
    )
    func aBrokenFolderShowsAndSeparates() async throws {
        let combined = "Combined folder"
        var folder = ImportListFixture.invalidCandidate(
            combined,
            separable: true
        )
        folder.reason = .damagedAudio(count: 2)
        let current = Recorded(
            ImportListActionTests.answer(
                rows: [PreviewData.invalidItem(folder)],
                pending: 0,
                skipped: 1
            )
        )
        let fixture = ImportListActionTests.fixture(
            for: .skipped,
            current: current
        )
        let key = folder.candidateKey
        let prepare = { (fake: FakeImport) in
            Self.answerSeparating(key, on: fake, current: current)
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            try run.press("Skipped, 1", as: .tab)
            try await run.settled("the skipped row to load")
            let words = try run.texts().map(\.text)
            #expect(words.filter { $0 == combined }.count == 1)
            #expect(
                words.filter { $0 == "2 audio files are damaged" }.count == 1
            )
            let reveal = "Reveal in Finder"
            let separate = "Keep as separate releases"
            // The row's menu takes the Mac's key focus for its life.
            try await run.withKeyFocus {
                try await Self.choose(
                    reveal,
                    of: [reveal, separate],
                    as: .revealBrokenRow,
                    until: { !run.panels.revealed.isEmpty },
                    in: run
                )
                try await Self.choose(
                    separate,
                    of: [reveal, separate],
                    as: .separateRow,
                    until: { OpenMenu.lines() == nil },
                    in: run
                )
            }
            #expect(run.panels.revealed == [folder.folderPath])
            #expect(try !run.lists(combined))
            #expect(try run.lists("Folder 01"))
            #expect(try run.lists("Folder 02"))
            #expect(try run.element(named: "Skipped, 2", as: .tab) != nil)
            #expect(
                run.calls("import.separateCandidate") == [
                    key.base64EncodedString()
                ]
            )
        }
    }

    /// Opens the first row's menu, which offers `lines`, chooses `line`, and
    /// expects the work of `interaction` to stay in its budget.
    private static func choose(
        _ line: String,
        of lines: [String],
        as interaction: ImportListInteraction,
        until shows: @MainActor () throws -> Bool,
        in run: HarnessWindow
    ) async throws {
        try await ImportListActionTests.openFirstRowMenu(
            containing: line,
            in: run
        )
        #expect(OpenMenu.titles() == lines)
        let over = try await run.overBudget(
            .importList(interaction),
            settling: "\(line) to take effect",
            until: shows
        ) {
            try OpenMenu.press(line)
        }
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    /// A fake core whose import list holds the imported `row`, read from
    /// `folder`, and whose library holds `album`, its release.
    private static func imported(
        _ row: BridgeTriageRow,
        folder: Data,
        album: FakeAlbumPage
    ) -> FakeAppHandle {
        let current = Recorded(
            ImportListActionTests.answer(
                rows: [PreviewData.candidateItem(row)],
                pending: 0,
                done: 1,
                skipped: 0
            )
        )
        return ImportListFixture.handle(
            answers: ImportListActionTests.fixture(
                for: .done,
                current: current
            ),
            albumPages: [album]
        ) { fake in
            fake.sourceFolders.change { $0 = [row.candidateKey: [folder]] }
        }
    }

    /// Core's answer to keeping the folders of the release at `key` separate:
    /// the Skipped tab's one row becomes one row for each folder.
    private static func answerSeparating(
        _ key: Data,
        on fake: FakeImport,
        current: Recorded<FakeImportList.Answer>
    ) {
        let separated = ImportListActionTests.answer(
            rows: ["Folder 01", "Folder 02"]
                .map {
                    PreviewData.invalidItem(
                        ImportListFixture.invalidCandidate($0)
                    )
                },
            pending: 0,
            skipped: 2
        )
        let list = fake.list
        fake.separate.change {
            $0 = { requested in
                guard requested == key,
                    let request = list.countRequests.all.last,
                    request.view.tab == .skipped
                else {
                    throw ImportListActionTests.unexpectedAction
                }
                current.change { $0 = separated }
                list.publish(separated, for: request)
            }
        }
    }

    /// The album of the release `triageRowDoneImported` imported, with one
    /// track.
    private static func importedAlbum(
        title: String,
        track: String
    ) -> FakeAlbumPage {
        let album = makeBridgeAlbum(
            id: "preview-album",
            title: title,
            artistNames: "Artist Name",
            primaryReleaseId: "preview-release",
            cover: nil
        )
        let tracks = [
            FakeAlbumPage.track(
                id: "preview-track",
                title: track,
                position: "1"
            )
        ]
        return FakeAlbumPage(
            album: album,
            release: makeBridgeRelease(
                id: "preview-release",
                albumId: album.id,
                cover: nil
            ),
            trackGroups: [
                BridgeTrackGroup(
                    heading: nil,
                    tracks: tracks,
                    totalDuration: nil,
                    secondColumnStart: PreviewData.secondColumnStart(tracks)
                )
            ]
        )
    }
}
