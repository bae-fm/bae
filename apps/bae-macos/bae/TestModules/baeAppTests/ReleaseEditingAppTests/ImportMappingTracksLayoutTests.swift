import AppKit
import BaeKit
import BaeKitStore
import Observation
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A table width with room for every column beyond its floor.
private let wideTableWidth: CGFloat = 840

/// The board centers the 10-point audition glyph at the leading edge.
private let auditionClickX: CGFloat = 5

@Suite("Import mapping Tracks layout")
struct ImportMappingTracksLayoutTests {
    @MainActor
    @Test(
        "title editor fills its column and starts at the leading edge",
        arguments: [
            ReleaseMetadataTrackColumns.minimumTableWidth,
            wideTableWidth,
        ] as [CGFloat]
    )
    func titleEditorFillsColumn(tableWidth: CGFloat) async throws {
        let columns = ReleaseMetadataTrackColumns.resolved(
            tableWidth: tableWidth
        )
        let size = NSSize(width: tableWidth, height: 40)
        try await AppHostedWindow.with(
            MacImportTrackRow(
                row: pairedMapping,
                editingCommands: EditingCommitCommands(),
                actions: actions(recording: MappingTrackActionRecorder())
                    .trackTable,
                artistSearch: { _ in .fixed([], answers: UnansweredCount()) }
            )
            .frame(width: tableWidth, height: size.height, alignment: .leading),
            in: .mainWindow,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .first { $0.stringValue == "Track Title" }
            )
            let frame = field.convert(
                field.alignmentRect(forFrame: field.bounds),
                to: host
            )
            let cell = try #require(field.cell as? any InsetCell)
            let leading =
                columns.source
                + ReleaseMetadataTrackColumns.track + 2
                * ReleaseMetadataTrackColumns.spacing
            #expect(abs(frame.minX + cell.insets.width - leading) < 1)
            #expect(abs(frame.maxX - (leading + columns.title)) < 1)
        }
    }

    @MainActor
    @Test(
        "the Play button works at the leading edge of the source",
        arguments: [
            ReleaseMetadataTrackColumns.minimumTableWidth,
            wideTableWidth,
            1200,
        ] as [CGFloat]
    )
    func playableSourceLeadsTheRow(tableWidth: CGFloat) async throws {
        let columns = ReleaseMetadataTrackColumns.resolved(
            tableWidth: tableWidth
        )
        let recorder = MappingTrackActionRecorder()
        let size = NSSize(width: tableWidth, height: 40)
        try await AppHostedWindow.with(
            MacImportTrackRow(
                row: pairedMapping,
                editingCommands: EditingCommitCommands(),
                actions: actions(recording: recorder).trackTable,
                artistSearch: { _ in .fixed([], answers: UnansweredCount()) }
            )
            .frame(width: tableWidth, height: size.height, alignment: .leading),
            in: .mainWindow,
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)

            try HostedInput.click(
                at: NSPoint(
                    x: auditionClickX,
                    y: size.height / 2
                ),
                in: window
            )
            try await Wait.until { !recorder.previewed.isEmpty }

            #expect(recorder.previewed == [previewTarget])
        }
    }

    @MainActor
    @Test("preview state keeps the playable row geometry stable")
    func previewStateKeepsRowGeometryStable() async throws {
        let tableWidth = wideTableWidth
        let stopped = try await hostedTrack(
            tableWidth: tableWidth,
            previewing: false
        )
        let playing = try await hostedTrack(
            tableWidth: tableWidth,
            previewing: true
        )

        #expect(stopped.height == playing.height)
        #expect(stopped.recorder.previewed == [previewTarget])
        #expect(playing.recorder.stops == 1)
    }
}

extension ImportMappingTracksLayoutTests {
    @Test("track-sheet source is partitioned from playable rows")
    func trackSheetSourceIsPartitionedFromPlayableRows() {
        let table = PreviewMappingTable(
            images: [],
            trackSides: [
                BridgeTrackTableSide(
                    side: .flat,
                    runs: [
                        .sheet(
                            sheet: sheet(associated: true),
                            rows: [sheetEntryMapping(number: 1)]
                        )
                    ]
                )
            ],
            files: [],
            untitledTrackCount: 0
        )

        guard
            case .sheet(let sheet, let rows) = table.trackSides?[0].runs[0]
        else {
            Issue.record("expected a sheet group")
            return
        }
        #expect(sheet.sheetId == "descriptor.cue")
        #expect(rows.map(\.track.id) == ["sheet-track-1"])
    }

    fileprivate var audioPath: Data { Data("/tmp/source/track.flac".utf8) }
    fileprivate var previewTarget: BridgePreviewTarget {
        BridgePreviewTarget(
            path: audioPath,
            name: "track.flac",
            startSample: 0,
            endSample: nil
        )
    }
    /// The row's own audio, which the preview player holds when
    /// `previewing`.
    fileprivate func audition(previewing: Bool) -> BridgeTrackAudition {
        .preview(
            audition: BridgeFileAudition(
                target: previewTarget,
                previewing: previewing
            )
        )
    }

    private func row(_ row: BridgeTrackTableRow, previewing: Bool)
        -> BridgeTrackTableRow
    {
        var row = row
        row.audition = audition(previewing: previewing)
        return row
    }

    fileprivate var longAudioName: String {
        "A very long source filename that must remain inside its column.flac"
    }

    /// A track's own artist as the pane's read answers the field: a credit
    /// the library has no artist for.
    private var trackArtists: BridgeArtistField {
        BridgeArtistField(
            standing: .new,
            credits: [
                BridgeStandingCredit(
                    credited: MappingFixtures.artistCredit("Artist Name"),
                    standing: .new(suggested: nil)
                )
            ]
        )
    }

    private var pairedMapping: BridgeTrackTableRow {
        BridgeTrackTableRow(
            track: BridgeRawTrackEdit(
                id: "track-1",
                title: "Track Title",
                personAssignments: .explicit(
                    assignments: trackArtists.credits.map(\.credited)
                ),
                file: .standalone(fileId: "track.flac")
            ),
            source: .file(name: "track.flac"),
            audition: audition(previewing: false),
            position: "1",
            length: BridgeDurationClock.length(ms: 180_000),
            listedLength: nil,
            artist: .own(field: trackArtists),
            artistEditable: true
        )
    }

    private func sheet(associated: Bool) -> BridgeSheetGroup {
        let reference = BridgeSheetReferenceOptions(
            fileReference: longAudioName,
            bound: associated
                ? BridgeMappingContainer(
                    fileId: longAudioName,
                    name: longAudioName
                ) : nil,
            options: [
                BridgeSheetBindingOption(
                    fileId: longAudioName,
                    name: longAudioName,
                    offer: .offered
                )
            ]
        )
        return BridgeSheetGroup(
            sheetId: "descriptor.cue",
            name:
                "A long descriptor filename that must remain inside Source.cue",
            bound: associated
                ? .describes(
                    container: BridgeMappingContainer(
                        fileId: longAudioName,
                        name: longAudioName
                    )
                )
                : .unresolved(requested: [longAudioName]),
            boundAudio: reference.bound == nil
                ? .none : .one(reference: reference),
            unboundReferences: reference.bound == nil
                ? .one(reference: reference) : .none,
            assigned: .disc(1),
            sideChoices: BridgeSheetSideChoice.discs(2)
        )
    }

    /// The sheet's entry `number`, which starts `number - 1` seconds into
    /// its audio.
    private func sheetEntryMapping(number: UInt32) -> BridgeTrackTableRow {
        BridgeTrackTableRow(
            track: BridgeRawTrackEdit(
                id: "sheet-track-\(number)",
                title: "Track Title",
                personAssignments: .explicit(
                    assignments: trackArtists.credits.map(\.credited)
                ),
                file: .sheetSlice(
                    fileId: longAudioName,
                    sheetId: "descriptor.cue",
                    index: number - 1
                )
            ),
            source: .sheetSlice(
                start: BridgeDurationClock.length(
                    ms: UInt64(number - 1) * 1_000
                )
            ),
            audition: .preview(
                audition: BridgeFileAudition(
                    target: BridgePreviewTarget(
                        path: audioPath,
                        name: "track.flac",
                        startSample: UInt64(number - 1) * 44_100,
                        endSample: UInt64(number) * 44_100
                    ),
                    previewing: false
                )
            ),
            position: String(number),
            length: BridgeDurationClock.length(ms: 180_000),
            listedLength: nil,
            artist: .own(field: trackArtists),
            artistEditable: true
        )
    }

    @MainActor
    private func hostedTrack(
        tableWidth: CGFloat,
        previewing: Bool
    ) async throws -> (height: CGFloat, recorder: MappingTrackActionRecorder) {
        let columns = ReleaseMetadataTrackColumns.resolved(
            tableWidth: tableWidth
        )
        let size = NSSize(width: tableWidth, height: 40)
        let recorder = MappingTrackActionRecorder()
        return try await AppHostedWindow.with(
            MacImportTrackRow(
                row: row(pairedMapping, previewing: previewing),
                editingCommands: EditingCommitCommands(),
                actions: actions(recording: recorder).trackTable,
                artistSearch: { _ in .fixed([], answers: UnansweredCount()) }
            )
            .frame(width: tableWidth, height: size.height, alignment: .leading),
            in: .mainWindow,
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try HostedInput.click(
                at: NSPoint(
                    x: auditionClickX,
                    y: size.height / 2
                ),
                in: window
            )
            try await Wait.until {
                !recorder.previewed.isEmpty || recorder.stops > 0
            }
            let result = (height: host.fittingSize.height, recorder: recorder)
            return result
        }
    }

    func actions(
        recording recorder: MappingTrackActionRecorder
    ) -> ImportMappingActions {
        ImportMappingActions(
            sheetCaption: SheetCaptionActions(
                open: { _, _ in },
                place: { _, _ in },
                bind: { _, _, _ in }
            ),
            openImages: { _ in },
            preview: { target in
                MainActor.assumeIsolated {
                    recorder.previewed.append(target)
                }
            },
            stopPreview: {
                MainActor.assumeIsolated { recorder.stops += 1 }
            },
            editTrack: { _, _ in .stored },
        )
    }
}

@MainActor
@Observable
final class MappingTrackActionRecorder {
    var previewed: [BridgePreviewTarget] = []
    var stops = 0
}
