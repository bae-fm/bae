import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The release editor's track table, in the import pane and in the Edit
/// release sheet alike: a heading for each side or disc, then its runs,
/// each a track row or a CUE sheet's caption over the rows it carves.
struct MacImportTable: View {
    @CountsBody(MacImportTable.self)
    private var countsBody

    let sides: [BridgeTrackTableSide]
    let actions: ReleaseTrackTableActions
    let editingCommands: EditingCommitCommands

    @Environment(Library.self)
    private var library
    var body: some View {
        ScrollView(.horizontal) {
            VStack(spacing: 0) {
                trackHeaderRow
                ForEach(lines) { line in
                    switch line.content {
                    case .heading(let words, let first):
                        sideHeader(words, first: first)
                    case .caption(let sheet):
                        sheetCaption(sheet)
                    case .track(let row):
                        trackRow(row)
                    }
                }
            }
            // The width the pane leaves the table, or the table's own minimum,
            // whichever is wider. The columns read it in their layout pass.
            .containerRelativeFrame(.horizontal, alignment: .leading) {
                width,
                _ in
                max(width, ReleaseMetadataTrackColumns.minimumTableWidth)
            }
        }
        .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
        .countsLayout(countsBody)
    }

    /// The lines under the column names, from the top. They are one list, so
    /// that a track keeps its view, with the text typed in it and the focus,
    /// when a line above it goes.
    private var lines: [TableLine] {
        var lines: [TableLine] = []
        var captions: [String: Int] = [:]
        for (place, side) in sides.enumerated() {
            if !side.side.headingText.isEmpty {
                lines.append(
                    TableLine(
                        id: .heading(side: place),
                        content: .heading(
                            side.side.headingText,
                            first: place == 0
                        )
                    )
                )
            }
            for run in side.runs {
                if case .sheet(let sheet, _) = run {
                    let nth = captions[sheet.sheetId, default: 0]
                    captions[sheet.sheetId] = nth + 1
                    lines.append(
                        TableLine(
                            id: .caption(sheet: sheet.sheetId, nth: nth),
                            content: .caption(sheet)
                        )
                    )
                }
                lines += run.rows.map { row in
                    TableLine(
                        id: .track(row.track.id, audio: row.track.file),
                        content: .track(row)
                    )
                }
            }
        }
        return lines
    }

    private func sideHeader(_ text: String, first: Bool) -> some View {
        MacEyebrow(verbatim: text)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, first ? ThemeSpace.line : ThemeSpace.edge)
            .padding(.bottom, ThemeSpace.compact)
    }

    private func sheetCaption(_ sheet: BridgeSheetGroup) -> some View {
        MacImportSheetCaption(sheet: sheet, actions: actions.sheetCaption)
    }

    private func trackRow(_ row: BridgeTrackTableRow) -> some View {
        MacImportTrackRow(
            row: row,
            editingCommands: editingCommands,
            actions: actions,
            artistSearch: library.artistSearch,
        )
    }

    // The leading cell names the section.
    private var trackHeaderRow: some View {
        TrackColumnsLayout {
            MacEyebrow("Source")
                .frame(maxWidth: .infinity, alignment: .leading)
            MacEyebrow("Track")
                .frame(maxWidth: .infinity, alignment: .leading)
            eyebrow("ui.import.mapping.column.title")
                .frame(maxWidth: .infinity, alignment: .leading)
            eyebrow("ui.import.mapping.column.artist")
                .frame(maxWidth: .infinity, alignment: .leading)
            eyebrow("ui.import.slots.column.length")
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.bottom, ThemeSpace.compact)
    }

    private func eyebrow(_ key: String) -> some View {
        MacEyebrow(verbatim: localizedCoreString(key))
    }
}

/// One line of the track table, under the identity that its view keeps from
/// one answer to the next.
private struct TableLine: Identifiable {
    enum Identity: Hashable {
        /// A side's heading, by the side's place in the table.
        case heading(side: Int)
        /// A sheet's caption. A sheet split across sides heads its tracks
        /// again on the next one, so `nth` counts its captions from the top.
        case caption(sheet: String, nth: Int)
        /// A track, by its id and its audio together, as core finds it: an id
        /// that now plays other audio names another row.
        case track(String, audio: BridgeAudioFile?)
    }

    enum Content {
        case heading(String, first: Bool)
        case caption(BridgeSheetGroup)
        case track(BridgeTrackTableRow)
    }

    let id: Identity
    let content: Content
}

/// What the track table's controls do, as its host runs them.
struct ReleaseTrackTableActions {
    let sheetCaption: SheetCaptionActions
    let audition: TrackAuditionActions
    /// Make a change to the track of a row, given the track as the row showed
    /// it, and answer whether the change is stored.
    let editTrack:
        @MainActor (BridgeRawTrackEdit, BridgeTrackChange) async -> CommitAnswer
    /// Starts the task of each change the person makes to a row's track.
    let changeTasks: ChangeTasks
}

/// What a row's Play button does, as its host runs it: a folder's row plays
/// a window of its file through the preview player, and a library release's
/// row plays the release from its track.
struct TrackAuditionActions {
    /// Play the exact source window a folder's row carries.
    let preview: (BridgePreviewTarget) -> Void
    /// Stop whatever the preview player plays.
    let stopPreview: () -> Void
    /// Play the library release from the track this id names; `nil` where
    /// the host plays no library track.
    let playTrack: ((String) -> Void)?

    func action(for audition: BridgeFileAudition) -> SourceAudition {
        audition.previewing
            ? .stop(stopPreview)
            : .play { preview(audition.target) }
    }
}

extension BridgeMappingFileRow {
    var rowId: String {
        switch self {
        case .file(let file): "file:\(file.fileId)"
        case .sheet(let sheet): "sheet:\(sheet.sheetId)"
        }
    }
}
