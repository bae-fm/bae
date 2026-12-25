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
                ForEach(Array(sides.enumerated()), id: \.offset) {
                    index,
                    side in
                    if !side.side.headingText.isEmpty {
                        sideHeader(side.side.headingText, index: index)
                    }
                    ForEach(Array(side.runs.enumerated()), id: \.offset) {
                        _,
                        run in
                        if case .sheet(let sheet, _) = run {
                            sheetCaption(sheet)
                        }
                        ForEach(run.rows, id: \.track.id, content: trackRow)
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

    private func sideHeader(_ text: String, index: Int) -> some View {
        MacEyebrow(verbatim: text)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, index == 0 ? ThemeSpace.line : ThemeSpace.edge)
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
