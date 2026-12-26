import AlbumTracks
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Combine
import LibraryKit
import MacServices
import SwiftUI

/// One row in an album's track list: a `MacTrackRow` with its stars' slot
/// that follows the pointer, flashes when a jump arrives at its track, plays on a double click
/// and offers its context menu. Its column marks where a reveal's row stands
/// (`revealsAsTrackRow`), since the column hosts each row apart from its tree.
struct TrackRowView: View, @MainActor Equatable {
    @CountsBody(TrackRowView.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(AlbumDetailsReads.self)
    private var detailsReads
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.debounceClock)
    private var debounceClock
    let track: Track
    let artist: String?
    let positionWidth: CGFloat
    let onPlay: () -> Void
    let onTogglePlayPause: () -> Void
    let onAddNext: (String) -> Void
    let onAddToQueue: (String) -> Void
    let onExportTrack: (String) -> Void
    /// Rate the track with these stars, or clear its rating with none.
    let onRate: (BridgeStars?) -> Void
    /// Turn the person's heart on the track on or off, returning once the
    /// write does.
    let onSetHearted: (Bool) async -> Void
    /// The playlists the track's menu can add it to.
    var playlists = TrackPlaylistChoices.none
    /// What the menu does with several picked tracks, or `nil` where the
    /// person cannot pick tracks in this list. `UiStore` holds the page's
    /// picked tracks.
    var picking: TrackPicking?

    @State
    private var isShowingCredits = false
    @State
    private var isHovered = false
    /// The wait for the pointer to rest on the row, which fills it.
    @State
    private var hoverFill: Task<Void, Never>?
    /// The heart the person chose for the track, until its write returns.
    @State
    private var pendingHeart = PendingHeart()
    @Environment(Library.self)
    private var library: Library?

    var body: some View {
        // The body reads the pick once, and the tap handler gets the value
        // the row draws, so the handler never reads the picks it writes.
        let picked = isPicked
        let flashes = uiStore.trackFlashes
            .filter { [id = track.id] in $0 == id }
            .map { _ in }
            .eraseToAnyPublisher()
        MacTrackRow(
            track: track,
            artist: artist,
            positionWidth: positionWidth,
            hover: isHovered,
            picked: picked,
            flashes: flashes,
            rating: shownRating,
            onPlay: onPlay,
            onTogglePlayPause: onTogglePlayPause
        )
        // One gesture for the row's clicks, which reads each click's own
        // count: a gesture of its own for a double click would hold each
        // click of the lead's button until no second one can follow, and take
        // two quick clicks of it for a double click on the row.
        .onTapGesture { handleTap(rowPicked: picked) }
        .contentShape(Rectangle())
        .onHover { hovering in
            hoverFill?.cancel()
            if hovering {
                hoverFill = Task {
                    try? await debounceClock.sleep(for: .milliseconds(50))
                    // The pointer can leave after the sleep ends and before
                    // the task resumes.
                    guard !Task.isCancelled else { return }
                    isHovered = true
                }
            }
            else {
                isHovered = false
                hoverFill = nil
            }
        }
        .onDisappear { hoverFill?.cancel() }
        .macContextMenu {
            menu
        }
        .macPopover(isPresented: $isShowingCredits, arrowEdge: .bottom) {
            credits.equatable()
        }
        .draggable(
            TrackDragPayload.encode(
                picking == nil
                    ? [track.id]
                    : uiStore.pickedTracks.targets(for: track.id),
                from: .release
            )
        )
        .countsLayout(countsBody)
    }

    /// Whether the row shows what `other` shows. A row's actions act on its
    /// track through the album page's services, which stay while the page
    /// shows the release, so two rows of the same values act alike, and
    /// SwiftUI runs no body for a row whose values stay when the page runs
    /// its own.
    static func == (lhs: Self, rhs: Self) -> Bool {
        drawAlike(lhs.track, rhs.track) && lhs.artist == rhs.artist
            && lhs.positionWidth == rhs.positionWidth
            && lhs.playlists.offersTheSame(as: rhs.playlists)
            && (lhs.picking == nil) == (rhs.picking == nil)
    }

    /// Whether the two tracks draw alike: the Mac draws a track that loads
    /// as playing (`drawnOnMac`).
    private static func drawAlike(_ lhs: Track, _ rhs: Track) -> Bool {
        var lhs = lhs
        var rhs = rhs
        lhs.current = lhs.current.drawnOnMac
        rhs.current = rhs.current.drawnOnMac
        return lhs == rhs
    }

    /// The track's rating, with the heart the person just chose in place of
    /// the one the read holds until the write returns.
    private var shownRating: BridgeTrackRating {
        guard let choice = pendingHeart.choice, case .heart = track.rating
        else {
            return track.rating
        }
        return .heart(hearted: choice)
    }

    private var isPicked: Bool {
        picking != nil && uiStore.pickedTracks.contains(track.id)
    }

    /// A double click plays from the track. Where the person can pick tracks,
    /// each click also picks: Cmd picks or unpicks the row, shift picks the
    /// range from the last pick, and a plain click clears the picks.
    /// `rowPicked` is whether the row draws itself picked.
    private func handleTap(rowPicked: Bool) {
        guard
            let click = uiStore.click(
                tappingRowOf: track.id,
                reportingTo: bugReports
            )
        else { return }
        if click.clickCount == 2 { onPlay() }
        guard let picking else { return }
        let picked = uiStore.pickedTracks
        let modifiers = click.modifierFlags
        if modifiers.contains(.command) {
            picked.set(track.id, picked: !rowPicked)
        }
        else if modifiers.contains(.shift) {
            picking.onExtend(track.id)
        }
        else {
            picked.clear()
        }
    }

    /// The track's Credits. The popover is hosted in a window of its own, so
    /// the view gets what it reads and opens as values.
    private var credits: MacTrackCredits {
        let uiStore = uiStore
        return MacTrackCredits(
            reads: detailsReads,
            trackId: track.id,
            onOpen: { link in
                isShowingCredits = false
                uiStore.navigate(to: link)
            },
            onOpenWork: { workId in
                isShowingCredits = false
                uiStore.openWork(workId)
            },
            onClose: { isShowingCredits = false }
        )
    }

    /// The row's menu, acting on every picked track when the row is among
    /// several, else on the row alone.
    private var menu: TrackMenu {
        TrackMenu(
            trackId: track.id,
            targets: picking == nil
                ? [track.id] : uiStore.pickedTracks.targets(for: track.id),
            picking: picking?.actions,
            onPlay: onPlay,
            onAddNext: onAddNext,
            onAddToQueue: onAddToQueue,
            onExportTrack: onExportTrack,
            onShowCredits: { isShowingCredits = true },
            rating: shownRating,
            onRate: onRate,
            onSetHearted: {
                pendingHeart.choose(
                    $0,
                    counting: library?.unanswered,
                    write: onSetHearted
                )
            },
            playlists: playlists
        )
    }
}
