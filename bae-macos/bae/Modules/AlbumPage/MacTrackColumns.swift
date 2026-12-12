import AlbumTracks
import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// The track list under an album's detail card. Each side or disc lays out in
/// two column slots (core says where a side splits across both), so every row
/// gets one column's width and ends its duration at the same x.
struct MacTrackColumns: View {
    @CountsBody(MacTrackColumns.self)
    private var countsBody

    /// The shown release's tracks by side, in playing order.
    let groups: [TrackGroup]
    let isCompilation: Bool
    let currentTrackId: String?
    let isPlaying: Bool
    let onPlayFromTrack: (String) -> Void
    let onTogglePlayPause: () -> Void
    let onAddNext: (String) -> Void
    let onAddToQueue: (String) -> Void
    let onExportTrack: (String) -> Void
    /// Rate a track with these stars, or clear its rating with none; `nil` for
    /// a person who can't rate.
    let onRateTrack: (String, BridgeStars?) -> Void
    /// Turn the person's heart on a track on or off, returning once the write
    /// does.
    let onSetTrackHearted: (String, Bool) async -> Void
    var playlists = TrackPlaylistChoices.none
    var picking: TrackPicking?

    @ScaledMetric(relativeTo: .body)
    private var rowHeight: CGFloat = 40
    @ScaledMetric(relativeTo: .body)
    private var rowHeightCompilation: CGFloat = 52
    /// The widest of the release's position labels, so every row's number
    /// column is as wide.
    private var widestPosition: CGFloat {
        MacTrackLead.widestNumber(
            of: groups.flatMap(\.tracks).map(\.positionText)
        )
    }

    var body: some View {
        let positionWidth = widestPosition
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(groups.enumerated()), id: \.offset) {
                groupIndex,
                group in
                if !group.side.headingText.isEmpty {
                    MacEyebrow(verbatim: group.side.headingText)
                        .padding(.top, groupIndex == 0 ? 0 : ThemeSpace.edge)
                        .padding(.bottom, ThemeSpace.compact)
                }
                HStack(alignment: .top, spacing: ThemeSpace.page) {
                    if let start = group.secondColumnStart {
                        trackColumn(
                            tracks: Array(group.tracks.prefix(start)),
                            positionWidth: positionWidth
                        )
                        trackColumn(
                            tracks: Array(group.tracks.dropFirst(start)),
                            positionWidth: positionWidth
                        )
                    }
                    else {
                        trackColumn(
                            tracks: group.tracks,
                            positionWidth: positionWidth
                        )
                        // Not a `Spacer`: its default minimum length would
                        // claim its own width rather than take the share a
                        // sibling column takes. No height of its own, so it
                        // never stretches the list when it is given more
                        // height than the rows need.
                        Color.clear.frame(maxWidth: .infinity, maxHeight: 0)
                    }
                }
                // The album's play time sits in the header; only a multi-side
                // release needs each side's named here.
                if group.showsTime, !group.totalDurationText.isEmpty {
                    Text(group.totalDurationText)
                        .themeText(.fine)
                        .foregroundStyle(Theme.textTertiary)
                        .padding(.top, ThemeSpace.related)
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func trackColumn(
        tracks: [Track],
        positionWidth: CGFloat
    ) -> some View {
        TrackColumnLayout(
            rowHeight: isCompilation ? rowHeightCompilation : rowHeight
        ) {
            ForEach(tracks, id: \.id) { track in
                TrackRowView(
                    track: track,
                    // Core sets this only for a compilation.
                    artist: track.displayArtist?.text,
                    positionWidth: positionWidth,
                    isCurrent: currentTrackId == track.id,
                    isPlaying: isPlaying,
                    onPlay: { onPlayFromTrack(track.id) },
                    onTogglePlayPause: onTogglePlayPause,
                    onAddNext: onAddNext,
                    onAddToQueue: onAddToQueue,
                    onExportTrack: onExportTrack,
                    onRate: { onRateTrack(track.id, $0) },
                    onSetHearted: { await onSetTrackHearted(track.id, $0) },
                    playlists: playlists,
                    picking: picking
                )
                .equatable()
            }
        }
        // VoiceOver reads each column in track order before moving to the next.
        .accessibilityElement(children: .contain)
    }
}

/// A column of track rows, each `rowHeight` tall and as wide as the column,
/// one under another. The column's height and each row's place follow from
/// the number of rows, so the layout asks no row its size.
private struct TrackColumnLayout: Layout {
    let rowHeight: CGFloat

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: rowHeight * CGFloat(subviews.count)
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        let row = ProposedViewSize(width: bounds.width, height: rowHeight)
        for (index, subview) in subviews.enumerated() {
            subview.place(
                at: CGPoint(
                    x: bounds.minX,
                    y: bounds.minY + rowHeight * CGFloat(index)
                ),
                proposal: row
            )
        }
    }

    /// The column gives no guide of its own, so its parent asks no row
    /// where its guides are.
    func explicitAlignment(
        of guide: HorizontalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGFloat? {
        nil
    }

    func explicitAlignment(
        of guide: VerticalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGFloat? {
        nil
    }
}
