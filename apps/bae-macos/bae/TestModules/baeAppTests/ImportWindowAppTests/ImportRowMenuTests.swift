import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport

/// What a row's menu does for the row it opens on.
@MainActor
@Suite("The import row's menu")
struct ImportRowMenuTests {
    @Test(
        "an imported release's menu shows it in the library and runs core's offers"
    )
    func aRowsMenuOpensTheReleaseAndRunsCoresOffers() async throws {
        let skip = ImportCandidateActionOffer(
            BridgeSelectionOffer(
                action: .skip,
                count: 1,
                enabled: true,
                group: .placement
            ),
            rowKey: Data("key".utf8)
        )
        let asked = AskedOfTheRow()
        let row = PreviewData.candidateItem(PreviewData.triageRowDoneImported)

        try await Self.open(
            row,
            asked: asked,
            menu: CandidateActionMenu(offers: [skip], isSelection: false)
        ) { run in
            try await run.withKeyFocus {
                try await Self.openMenu(on: "Album Title Sixteen", in: run)
                #expect(OpenMenu.titles() == ["Show in library", "Skip"])
                try await Self.choose("Show in library", in: run)
                #expect(asked.all == [.showInLibrary("preview-release")])

                try await Self.openMenu(on: "Album Title Sixteen", in: run)
                try await Self.choose("Skip", in: run)
                #expect(
                    asked.all == [
                        .showInLibrary("preview-release"), .perform(.skip),
                    ]
                )
            }
        }
    }

    @Test(
        "a folder that cannot be read says its name and reason once, and its menu shows it and keeps it as separate releases"
    )
    func aBrokenFolderShowsAndSeparates() async throws {
        var folder = ImportListFixture.invalidCandidate(
            "Broken",
            separable: true
        )
        folder.reason = .damagedAudio(count: 2)
        let asked = AskedOfTheRow()
        let row = BridgeImportListItem.invalid(
            stableKey: "Broken",
            invalidCandidate: folder
        )

        try await Self.open(row, asked: asked) { run in
            let words = try run.texts().map(\.text)
            #expect(words.filter { $0 == "Broken" }.count == 1)
            #expect(
                words.filter { $0 == "2 audio files are damaged" }.count == 1
            )
            try await run.withKeyFocus {
                try await Self.openMenu(on: "Broken", in: run)
                #expect(
                    OpenMenu.titles() == [
                        "Reveal in Finder", "Keep as separate releases",
                    ]
                )
                try await Self.choose("Reveal in Finder", in: run)
                #expect(asked.all == [.reveal(folder.folderPath)])

                try await Self.openMenu(on: "Broken", in: run)
                try await Self.choose("Keep as separate releases", in: run)
                #expect(
                    asked.all == [
                        .reveal(folder.folderPath),
                        .separate(folder.candidateKey),
                    ]
                )
            }
        }
    }

    /// The row of `item` as a table cell hosts it, whose actions add what
    /// they are asked to `asked` and whose menu offers `menu`.
    private static func open(
        _ item: BridgeImportListItem,
        asked: AskedOfTheRow,
        menu: CandidateActionMenu = .empty,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        let entry = ImportListEntry(
            item: item,
            coverContent: nil,
            actions: ImportListEntryActions(
                onSetGroupExpanded: { _, _ in },
                onCombineFolder: { _ in },
                onSeparate: { asked.add(.separate($0)) },
                onRevealFolder: { asked.add(.reveal($0)) },
                onShowInLibrary: { asked.add(.showInLibrary($0.releaseId)) },
                onPerform: { asked.add(.perform($0.action)) },
                menuOffers: { _ in menu }
            ),
            environment: ImportListRowEnvironment(
                imageStore: ImageStore(),
                importer: nil,
                importPercents: nil,
                outboxStore: OutboxStore(uploadsPaused: false),
                appearance: HostedAppearance(tone: .standard, accent: .standard)
            )
        )
        try await HarnessWindow.open(
            handle: ImportListFixture.handle()
        ) {
            ImportListEntryView(entry: entry)
                .frame(width: 420, height: 70)
        } _: { run in
            try await body(run)
        }
    }

    private static func openMenu(
        on words: String,
        in run: HarnessWindow
    ) async throws {
        try run.rightClick(at: try run.textFrame(words).center)
        try await run.settled("the row's menu to open") {
            OpenMenu.lines() != nil
        }
    }

    private static func choose(
        _ line: String,
        in run: HarnessWindow
    ) async throws {
        try OpenMenu.press(line)
        try await run.settled("the row's menu to close") {
            OpenMenu.lines() == nil
        }
    }
}

/// What a row asked of the window around the list, in order.
@MainActor
private final class AskedOfTheRow {
    enum Request: Equatable {
        case showInLibrary(String)
        case perform(BridgeCandidateAction)
        case reveal(Data)
        case separate(Data)
    }

    private(set) var all: [Request] = []

    func add(_ request: Request) {
        all.append(request)
    }
}
