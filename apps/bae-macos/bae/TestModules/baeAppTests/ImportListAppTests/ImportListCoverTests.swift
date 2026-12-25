import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import ScratchDefaults
import Testing

@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport

/// The covers of the import list's rows: the table asks for those of the rows
/// near its view before they come into view.
@MainActor
@Suite("The import list's covers")
struct ImportListCoverTests {
    @Test(
        "a row in view asks for its cover as visible, and a row just below the view as a prefetch"
    )
    func aRowBelowTheViewAsksForItsCoverAhead() async throws {
        let list = try await Covers.loaded(covered: true)
        let gate = FetchGate()
        let asks = CoverAsks()
        let images = ImageStore(fetchPicture: { source, _, turn in
            asks.record(source, turn)
            await gate.pass()
            return Data()
        })

        try await list.hosting(images) { table in
            let below = Covers.rowBelowTheView(table)
            try await Wait.until("the covers to be asked") {
                asks.turn(of: 0) == .visible && asks.turn(of: below) != nil
            }
            #expect(asks.turn(of: below) == .prefetch)
            await gate.open()
        }
    }

    @Test(
        "a table drawn again asks for the covers of the rows just below its view"
    )
    func aTableDrawnAgainAsksForTheCoversOfItsRowsAhead() async throws {
        let list = try await Covers.loaded(covered: false)
        let gate = FetchGate()
        let asks = CoverAsks()
        let images = ImageStore(fetchPicture: { source, _, turn in
            asks.record(source, turn)
            await gate.pass()
            return Data()
        })
        try await list.hosting(images) { _ in }
        try await list.cover()

        try await list.hosting(images) { table in
            let below = Covers.rowBelowTheView(table)
            try await Wait.until("the covers to be asked") {
                asks.turn(of: below) != nil
            }
            #expect(asks.turn(of: below) == .prefetch)
            await gate.open()
        }
    }

    @Test("a cover that is decoded is not read again when its row arrives")
    func aCachedCoverIsNotAskedForAgain() async throws {
        let list = try await Covers.loaded(covered: false)
        let asks = CoverAsks()
        let png = try PngFixture.bytes(width: 8, height: 8)
        let images = ImageStore(fetchPicture: { source, _, turn in
            asks.record(source, turn)
            return png
        })

        try await list.hosting(images) { table in
            let below = Covers.rowBelowTheView(table)
            let scale = try #require(table.window).backingScaleFactor
            await images.warm(
                [ImageContent(bridge: Covers.cover(below))],
                slot: ImageSlot(
                    pointSize: MacImportRow.coverPointSize,
                    fit: .cover,
                    displayScale: scale
                )
            )

            try await list.cover()
            try await Wait.until("the covers below the view to be asked") {
                asks.count(of: below + 1) > 0
            }

            #expect(asks.count(of: below) == 1)
            #expect(asks.count(of: below + 1) == 1)
        }
    }
}

/// An import list of releases, whose rows can take the cover of their folder.
@MainActor
private struct Covers {
    let source: MutableImportList
    let store: ImportStore
    let uiStore: UiStore
    let slot: ImportListSlot

    private static let count = 200

    static func loaded(covered: Bool) async throws -> Covers {
        let source = MutableImportList(items: items(covered: covered))
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = ImportListSlot(
            importStore: store,
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: { source.handle }
        )
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }
        return Covers(
            source: source,
            store: store,
            uiStore: uiStore,
            slot: slot
        )
    }

    /// Give each row the cover of its folder, and wait until the list has it.
    func cover() async throws {
        await source.replaceItems(Self.items(covered: true))
        try await Wait.until("the rows' covers to arrive") {
            slot.list?.row(at: 0)?.triageRow?.cover != nil
        }
    }

    /// Host the list's table, drawing its covers from `images`.
    func hosting(
        _ images: ImageStore,
        _ body: (ImportCandidateTableView) async throws -> Void
    ) async throws {
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            imageStore: images,
            body
        )
    }

    /// The first row under the view's bottom edge.
    static func rowBelowTheView(_ table: NSTableView) -> Int {
        NSMaxRange(table.rows(in: table.visibleRect))
    }

    /// The picture in the folder of release `index`.
    static func cover(_ index: Int) -> BridgeCoverImageSource {
        .local(
            file: BridgeFileVersion(
                path: Data("/imports/release \(index)/cover.png".utf8),
                size: 1_000,
                modifiedAtNs: 1_000
            )
        )
    }

    private static func items(covered: Bool) -> [BridgeImportListItem] {
        (0..<count)
            .map { index in
                let folder = "Release \(index)"
                guard
                    case .candidate(let key, var row, let group) =
                        ImportListHosting.row(folder, album: folder)
                else {
                    preconditionFailure("the fixture's row is a candidate")
                }
                row.cover = covered ? cover(index) : nil
                return .candidate(stableKey: key, row: row, group: group)
            }
    }
}

/// The covers asked of core, each with the turn its load stands in.
private final class CoverAsks: Sendable {
    private let asked =
        Recorded<[(BridgeCoverImageSource, BridgePictureTurnSignal)]>([])

    func record(
        _ source: BridgeCoverImageSource,
        _ turn: BridgePictureTurnSignal
    ) {
        asked.change { $0.append((source, turn)) }
    }

    /// How many times the cover of release `index` was asked.
    @MainActor
    func count(of index: Int) -> Int {
        asked.value.filter { $0.0 == Covers.cover(index) }.count
    }

    /// The turn the cover of release `index` was last asked in.
    @MainActor
    func turn(of index: Int) -> BridgePictureTurn? {
        asked.value.last { $0.0 == Covers.cover(index) }?.1.turn()
    }
}
