import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// One release track's editable metadata columns, the four after the source
/// cell; the row around it supplies the source and the actions, and
/// `TrackColumnsLayout` sets each cell's width.
struct ReleaseMetadataTrackRow: View {
    @CountsBody(ReleaseMetadataTrackRow.self)
    private var countsBody

    @Environment(\.commandCount)
    private var commandCount

    /// The track's title, which the title field shows.
    let title: String
    /// What the title field writes.
    let titleWrites: ReleaseText
    let artist: BridgeTrackArtistDisplay
    /// The length the track's audio measures, and the length its source lists
    /// when core found the two more than three seconds apart.
    let length: BridgeDurationClock
    let listedLength: BridgeDurationClock?
    let editingCommands: EditingCommitCommands
    /// How the track's place reads ("A1", "3"): core's, and never edited.
    let position: String
    /// Opens the live artist search the artist field reads while open.
    let artistSearch: ArtistSearchOpener
    /// Whether the artist field takes artists; it is off when not.
    let artistEditable: Bool
    let onChange: @MainActor (BridgeTrackChange) async -> CommitAnswer
    /// Starts the task of each of the row's changes.
    let changeTasks: ChangeTasks

    @ViewBuilder
    var body: some View {
        Group {
            Text(verbatim: position)
                .themeText(.body)
                .monospacedDigit()
                .frame(
                    width: ReleaseMetadataTrackColumns.track,
                    alignment: .leading
                )
            ReleaseTextField(
                writes: titleWrites,
                value: title,
                name: localizedCoreString("ui.import.mapping.column.title"),
                placeholder: localizedCoreString("ui.import.slots.untitled"),
                fitsValue: false,
                editingCommands: editingCommands,
                changeTasks: changeTasks,
                onCommit: { await onChange(.title(title: $0)) }
            )
            .frame(maxWidth: .infinity)
            artistField
            TrackLengthText(length: length, listedLength: listedLength)
                .frame(
                    width: ReleaseMetadataTrackColumns.length,
                    alignment: .trailing
                )
        }
        .countsLayout(countsBody)
    }

    private var artistField: some View {
        MacAlbumArtistField(
            artist: artist,
            placeholder: localizedCoreString("ui.import.mapping.column.artist"),
            width: .column,
            artistSearch: artistSearch,
            onChange: { edit in
                changeTasks.start(counting: commandCount) {
                    await onChange(.artists(edit: edit))
                }
            },
        )
        .disabled(!artistEditable)
        .frame(maxWidth: .infinity)
    }
}

/// Column widths shared by every release metadata table, as the board's grid
/// lays them out: Track and Length keep their widths, and Source, Title and
/// Artist share what is left in the ratio 1.2 : 1 : 1, none under its floor.
struct ReleaseMetadataTrackColumns {
    let source: CGFloat
    let title: CGFloat
    let artist: CGFloat

    static let track: CGFloat = 52
    static let length: CGFloat = 88
    static let spacing = ThemeSpace.related

    private static let floorSource: CGFloat = 160
    private static let floorTitle: CGFloat = 120
    private static let floorArtist: CGFloat = 100
    private static let shareSource: CGFloat = 1.2
    private static let shareTitle: CGFloat = 1
    private static let shareArtist: CGFloat = 1

    private static let chrome: CGFloat = spacing * 4
    private static let rigid: CGFloat = track + length

    static let minimumTableWidth: CGFloat =
        floorSource + floorTitle + floorArtist + rigid + chrome

    static func resolved(tableWidth: CGFloat) -> Self {
        let width = max(tableWidth, minimumTableWidth)
        // A column whose share falls under its floor keeps the floor, and
        // the others share the rest, as a grid's minmax() tracks do.
        let columns = [
            (share: shareSource, floor: floorSource),
            (share: shareTitle, floor: floorTitle),
            (share: shareArtist, floor: floorArtist),
        ]
        var widths = columns.map(\.floor)
        var settled = Set<Int>()
        var free = width - rigid - chrome
        while settled.count < columns.count {
            let open = columns.indices.filter { !settled.contains($0) }
            let shares = open.reduce(0) { $0 + columns[$1].share }
            let clamped = open.filter {
                free * columns[$0].share / shares < columns[$0].floor
            }
            if clamped.isEmpty {
                for index in open {
                    widths[index] = free * columns[index].share / shares
                }
                break
            }
            for index in clamped {
                settled.insert(index)
                free -= columns[index].floor
            }
        }
        return Self(source: widths[0], title: widths[1], artist: widths[2])
    }
}

/// Where a track a CUE sheet carves starts in its image ("10:22"), in the
/// source cell under the caption that names the image.
struct TrackStartText: View {
    @CountsBody(TrackStartText.self)
    private var countsBody

    let start: BridgeDurationClock

    var body: some View {
        Text(DurationClock.label(start))
            .themeText(.body)
            .monospacedDigit()
            .foregroundStyle(Theme.textSecondary)
            .countsLayout(countsBody)
    }
}

/// A track's length: the one its audio measures, then the one its source lists
/// in the warning colour when core found them more than three seconds apart.
struct TrackLengthText: View {
    @CountsBody(TrackLengthText.self)
    private var countsBody

    let length: BridgeDurationClock
    let listedLength: BridgeDurationClock?

    var body: some View {
        HStack(spacing: ThemeSpace.line) {
            Text(DurationClock.label(length))
            if let listedLength {
                Text(DurationClock.label(listedLength))
                    .foregroundStyle(Theme.warning)
                    .help(
                        localizedCoreString("ui.import.mapping.listed_length")
                    )
            }
        }
        .themeText(.body)
        .monospacedDigit()
        .countsLayout(countsBody)
    }
}

/// A row of the release metadata table's five columns, which the layout sets
/// from the width the row is given, in its own layout pass: a change of the
/// table's width, as in a live resize of the window or the pane, lays the
/// cells out again and runs no SwiftUI body. The row's children are, in
/// order, the Source, Track, Title, Artist and Length cells.
struct TrackColumnsLayout: Layout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        let width = max(
            proposal.width ?? ReleaseMetadataTrackColumns.minimumTableWidth,
            ReleaseMetadataTrackColumns.minimumTableWidth
        )
        let widths = Self.widths(in: width)
        let height = zip(subviews, widths)
            .map { subview, width in
                subview.sizeThatFits(
                    ProposedViewSize(width: width, height: nil)
                )
                .height
            }
            .max()
        return CGSize(width: width, height: height ?? 0)
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        var x = bounds.minX
        for (subview, width) in zip(subviews, Self.widths(in: bounds.width)) {
            subview.place(
                at: CGPoint(x: x, y: bounds.midY),
                anchor: .leading,
                proposal: ProposedViewSize(width: width, height: bounds.height)
            )
            x += width + ReleaseMetadataTrackColumns.spacing
        }
    }

    /// The width of each column, in the children's order.
    private static func widths(in tableWidth: CGFloat) -> [CGFloat] {
        let columns = ReleaseMetadataTrackColumns.resolved(
            tableWidth: tableWidth
        )
        return [
            columns.source,
            ReleaseMetadataTrackColumns.track,
            columns.title,
            columns.artist,
            ReleaseMetadataTrackColumns.length,
        ]
    }
}
