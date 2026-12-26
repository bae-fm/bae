import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// One row of the release editor's track table: what plays the track, its
/// place, and its title and artists, which edit in place.
struct MacImportTrackRow: View {
    @CountsBody(MacImportTrackRow.self)
    private var countsBody

    let row: BridgeTrackTableRow
    let editingCommands: EditingCommitCommands
    let actions: ReleaseTrackTableActions
    /// Opens the live artist search the track's artist field reads while
    /// open.
    let artistSearch: ArtistSearchOpener

    var body: some View {
        // The columns' widths come from the row's own width in the layout's
        // pass, so the cells land under the header's.
        TrackColumnsLayout {
            sourceCell
            ReleaseMetadataTrackRow(
                title: row.track.title,
                titleWrites: .trackTitle(
                    id: row.track.id,
                    file: row.track.file
                ),
                artist: row.artist,
                length: row.length,
                listedLength: row.listedLength,
                editingCommands: editingCommands,
                position: row.position,
                artistSearch: artistSearch,
                artistEditable: row.artistEditable,
                onChange: { await actions.editTrack(row.track, $0) },
                changeTasks: actions.changeTasks
            )
        }
        .padding(.vertical, ThemeSpace.compact)
        .frame(minHeight: 40)
        .padding(.top, ThemeSpace.hairline)
        .background(
            row.audition.fileAudition?.previewing == true
                ? Theme.accentSoft : .clear
        )
        .overlay(alignment: .top) { MacDivider() }
        .countsLayout(countsBody)
    }

    /// The file or CUE slice that supplies this track's audio.
    private var sourceCell: some View {
        TrackSourceCell(
            source: row.source,
            audition: row.audition,
            trackId: row.track.id,
            actions: actions.audition,
        )
        .frame(maxWidth: .infinity, alignment: .leading)
        // Double-clicking anywhere in the cell auditions a folder's row;
        // simultaneous so the play glyph's single click is not delayed.
        .contentShape(Rectangle())
        .simultaneousGesture(
            TapGesture(count: 2)
                .onEnded {
                    if let audition = row.audition.fileAudition {
                        actions.audition.preview(audition.target)
                    }
                }
        )
    }
}
