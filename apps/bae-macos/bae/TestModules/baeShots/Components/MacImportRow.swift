import BaeKit
import BaeKitServices
import BaeKitStore
import Combine
import SwiftUI

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static var macImportRowScenes: [ShotScene] {
        [
            component(
                "mac.component.import-row.default",
                width: 420,
                height: 260,
                images: PreviewData.artImageStore()
            ) {
                importStores(try importRows())
                    .frame(width: 420, alignment: .leading)
            },
            importRowScene("mac.component.import-row.unidentified") {
                importRow(
                    try listRow(.untitled07, live: PreviewData.triageLive([]))
                )
            },
            importRowScene("mac.component.import-row.from-a-record") {
                importRow(try lowTideRow(live: PreviewData.triageLive([])))
            },
            importRowScene("mac.component.import-row.not-from-a-record") {
                importRow(
                    try listRow(
                        .lowTideHours,
                        title: "Low Tide Hours",
                        artist: "Mara Quill",
                        live: PreviewData.triageLive([])
                    )
                )
            },
            importRowScene(
                "mac.component.import-row.importing",
                percentFolder: .lowTideHours
            ) {
                importRow(
                    try lowTideRow(
                        live: PreviewData.triageLive(
                            [],
                            status: .line(
                                line: .importing(
                                    step: .running(phase: .measuringLoudness)
                                )
                            )
                        )
                    )
                )
            },
            importRowScene("mac.component.import-row.badge-tone-danger") {
                importRow(
                    try lowTideRow(
                        live: PreviewData.triageLive(
                            [.skip, .revealFolder],
                            badge: BridgeRowBadge(
                                says: .needsYou(reason: .matches(count: 3)),
                                tone: .failure
                            )
                        )
                    )
                )
            },
            importRowScene("mac.component.import-row.grouped") {
                let row = try lowTideRow(live: PreviewData.triageLive([]))
                MacImportRow(
                    row: row,
                    coverContent: row.cover
                        .map(
                            ImageContent.init(bridge:)
                        ),
                    isGroupMember: true
                )
            },
            importRowScene("mac.component.import-row.selected") {
                try selectedImportRow()
            },
            importRowScene("mac.component.import-row.identifying") {
                importRow(
                    try lowTideRow(
                        live: PreviewData.triageLive(
                            [.skip, .revealFolder],
                            identifying: .running
                        )
                    )
                )
            },
            importRowScene("mac.component.import-row.musicbrainz-busy") {
                importRow(
                    try lowTideRow(
                        live: PreviewData.triageLive(
                            [.skip, .revealFolder],
                            identifying: .running,
                            status: .line(line: .musicBrainzBusy)
                        )
                    )
                )
            },
            importRowScene("mac.component.import-row.import-queued") {
                importRow(
                    try lowTideRow(
                        live: PreviewData.triageLive(
                            [],
                            status: .queuedToImport
                        )
                    )
                )
            },
            importRowScene("mac.component.import-row.uploading") {
                importRow(try uploadingRow())
                    .environment(
                        uploadingOutbox(
                            PreviewData.boardImported(.lowTideHours).releaseId,
                            fraction: 0.3
                        )
                    )
            },
        ]
    }

    /// A Found row of the import list, as the boards draw it.
    private static func listRow(
        _ folder: PreviewData.BoardFolder,
        title: String? = nil,
        artist: String? = nil,
        record: String? = nil,
        live: BridgeTriageListLiveState
    ) throws -> BridgeTriageRow {
        PreviewData.boardRow(
            folder,
            summary: title.map { title in
                if let artist {
                    return .titleAndPeople(
                        title: title,
                        artistLine: .named(artist)
                    )
                }
                return .titleAlone(title: title)
            },
            record: record,
            cover: try title.map {
                .local(file: try BoardArtwork.scannedFile(named: $0))
            },
            live: live
        )
    }

    private static func lowTideRow(
        live: BridgeTriageListLiveState = PreviewData.needsYou(
            .matches(count: 3)
        )
    ) throws -> BridgeTriageRow {
        try listRow(
            .lowTideHours,
            title: "Low Tide Hours",
            artist: "Mara Quill",
            record: "component-low-tide-hours",
            live: live
        )
    }

    /// Low Tide Hours after its import, while its files upload.
    private static func uploadingRow() throws -> BridgeTriageRow {
        PreviewData.boardRow(
            .lowTideHours,
            summary: BridgeAlbumLine.titleAndPeople(
                title: "Low Tide Hours",
                artistLine: .named("Mara Quill")
            ),
            record: "component-low-tide-hours",
            cover: .local(file: try PreviewData.lowTideHoursCover().file),
            placement: .done,
            live: PreviewData.triageLive(
                [.revealFolder],
                status: .line(
                    line: .uploading(
                        releaseId: PreviewData.boardImported(.lowTideHours)
                            .releaseId
                    )
                )
            ),
            importStatus: .complete(
                release: PreviewData.boardImported(.lowTideHours)
            )
        )
    }

    private static func northboundRow() throws -> BridgeTriageRow {
        let standing = PreviewData.NorthboundStanding.importing
        return try listRow(
            .northbound,
            title: "Northbound",
            artist: "Mara Quill",
            live: standing.live
        )
    }

    /// One row of the import list in the preview's 420pt column.
    private static func importRowScene(
        _ id: String,
        percentFolder: PreviewData.BoardFolder = .northbound,
        @ViewBuilder row: @escaping @MainActor () throws -> some View
    ) -> ShotScene {
        component(
            id,
            width: 420,
            height: 70,
            images: PreviewData.artImageStore()
        ) {
            importStores(
                try row()
                    .environment(\.importPercents, rowPercents(percentFolder))
                    .frame(width: 420, alignment: .leading)
            )
        }
    }

    private static func importRow(_ row: BridgeTriageRow) -> some View {
        MacImportRow(
            row: row,
            coverContent: row.cover.map(ImageContent.init(bridge:)),
            isGroupMember: false
        )
    }

    @MainActor
    private static func selectedImportRow() throws -> some View {
        let row = try lowTideRow(live: PreviewData.triageLive([]))
        let importStore = ImportStore()
        let selection = ImportSelection()
        selection.select([row.candidateKey])
        let slot = ImportListSlot.preview(
            importStore: importStore,
            uiStore: UiStore(),
            items: [PreviewData.candidateItem(row)],
            selection: selection
        )
        guard let list = slot.list else {
            preconditionFailure("the selected import row needs its seeded list")
        }
        return ImportCandidateTable(
            list: list,
            importStore: importStore,
            listSlot: slot,
            actions: ImportListEntryActions(
                onSetGroupExpanded: { _, _ in },
                onCombineFolder: { _ in },
                onSeparate: { _ in },
                onRevealFolder: { _ in },
                onShowInLibrary: { _ in },
                onPerform: { _ in },
                onShowError: { _ in },
                menuOffers: { _ in
                    CandidateActionMenu(offers: [], isSelection: false)
                }
            ),
            reveals: Empty().eraseToAnyPublisher(),
            revealInProgress: .constant(false),
            onPersonActed: {}
        )
        .frame(height: ImportCandidateTableLayout.height(for: row))
    }

    /// The import percents the importing row's bar follows: `folder`'s, at 60.
    private static func rowPercents(
        _ folder: PreviewData.BoardFolder = .northbound
    ) -> LatestStream<UInt32> {
        .importPercents(holding: [folder.key: 60])
    }

    private static func importRows() throws -> some View {
        let rows = [
            try lowTideRow(),
            try listRow(
                .untitled07,
                live: PreviewData.needsYou(.nothingToLookUp)
            ),
            try northboundRow(),
            try listRow(
                .smallHours,
                title: "Small Hours",
                artist: "Tomas Brell",
                live: PreviewData.triageLive(
                    [.skip, .revealFolder],
                    identifying: .queued
                )
            ),
        ]
        return VStack(alignment: .leading, spacing: 0) {
            ForEach(rows.indices, id: \.self) { index in
                importRow(rows[index])
            }
        }
        .environment(\.importPercents, rowPercents())
    }
}
