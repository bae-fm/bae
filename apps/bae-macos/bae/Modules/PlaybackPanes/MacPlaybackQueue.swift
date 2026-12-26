import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The context lane as the panel draws it: its length, the rows read so far,
/// and the list they are read from. The container builds this value from the
/// store, so the panel draws without the store.
struct QueueUpcoming {
    let total: Int
    /// `nil` for a row not yet read.
    let itemAt: (Int) -> BridgeQueueEntry?
    let list: QueueLaneList
    /// Tell the list how tall the panel is, which sizes the window it reads
    /// to the rows the panel fits.
    var fit: @MainActor (_ height: CGFloat) -> Void = { _ in }
    /// Tell the list the track of its own that the table can keep in place,
    /// and whether the table keeps that track where it is when tracks come or
    /// go above it.
    var keep: @MainActor (_ track: QueueTopTrack) -> Void = { _ in }
    /// Why the read failed, when it did.
    let failure: DisplayError?
    let onRetry: () -> Void
}

extension QueueUpcoming {
    /// The lane as the store holds it.
    @MainActor
    init(
        store: PlaybackStore,
        queue: Queue,
        counting commandCount: UnansweredCount?
    ) {
        self.init(
            total: store.upcomingStackCount,
            itemAt: { store.upcomingItem(at: $0) },
            list: QueueLaneList(
                epoch: store.upcomingEpoch,
                holdRow: { await store.holdUpcoming(at: $0) },
                topRowMovedBy: { store.upcomingTopRowMovedBy }
            ),
            fit: {
                store.fitUpcoming(height: $0, rowHeight: QueueRowMetrics.height)
            },
            keep: { top in
                switch top {
                case .onScreen(let place, let kept):
                    store.showUpcomingTopRow(place, kept: kept)
                case .offScreen(let place):
                    store.keepUpcomingOffScreenRow(place)
                }
            },
            failure: store.upcomingFailure,
            onRetry: {
                UnansweredCommand.task(counting: commandCount) {
                    await store.retryUpcoming(queue: queue)
                }
            }
        )
    }
}

/// The playing track as the panel's now-playing card draws it.
struct QueueNowPlaying {
    let title: String?
    let artist: String?
    let cover: ImageContent?
    /// The store whose track line the card's strip follows.
    let playbackStore: PlaybackStore
    /// The track the card's track menu acts on; `nil` once the library no
    /// longer holds the track.
    var track: BridgeListedTrack?
}

/// The side pane's Queue tab: the now-playing card when active, and the
/// manual "Up next" and context lanes as one table, drawn from the values it is given. `MacPlaybackQueueContainer`
/// reads the stores for it.
struct MacPlaybackQueue: View {
    @CountsBody(MacPlaybackQueue.self)
    private var countsBody

    /// The manual "Up next" lane, played first and always loaded in full.
    let manual: [BridgeQueueEntry]
    /// How many entries the "Up next" lane holds, as core counts them.
    let upNextCount: UInt32
    /// Whether nothing is to play after the playing track, as core says;
    /// `nil` until the app has read it.
    let isEmpty: Bool?
    /// Why the last read of core's queue status failed, which shows in place
    /// of what plays next until a read succeeds. A closure, so that the panel
    /// reads the store and its container doesn't.
    let statusReadFailure: () -> DisplayError?
    /// What's playing from, or `nil`; its tracks come from `upcoming`.
    let context: QueuePlaybackContext?
    /// Whether shuffle is on, which the context section's toggle shows.
    let shuffled: Bool
    let upcoming: QueueUpcoming
    /// The playing track, or `nil` while none plays.
    let nowPlaying: QueueNowPlaying?
    /// Opens the context's list in the lane's current order and waits for its
    /// length before the panel shows any of its rows.
    let onShowUpcoming: () async -> Void

    let isPlaying: Bool
    let onGoToNowPlaying: (() -> Void)?
    let onPlayPause: () -> Void
    let onClearUpNext: () -> Void
    let onClearPlayingFrom: () -> Void
    let onSkipTo: (String) -> Void
    /// Removes the entry `entryId` from the queue.
    let onRemove: @MainActor (String) async throws -> Void
    /// Move the entry `entryId` to `gap` among its lane's rows.
    let onReorder:
        @MainActor (
            _ entryId: String, _ gap: BridgeQueueGap
        ) async throws -> Void
    /// Shows why a removal or a reorder failed.
    let onWriteFailed: @MainActor (any Error) -> Void
    let onInsertTracks: ([String], Int) -> Void
    /// Shows that a drop's items failed to load.
    let onDropFailed: @MainActor (DisplayError) -> Void
    /// Sets the playing context's shuffle, from the context section's header.
    let onSetShuffle: (Bool) -> Void

    // periphery:ignore - a `.readTask(id:)` identity: compared, never read.
    /// The panel opens the context's list again when a context appears or
    /// shuffle changes.
    private struct UpcomingOpening: Hashable {
        let hasContext: Bool
        let shuffled: Bool
    }

    var body: some View {
        VStack(spacing: 0) {
            if let nowPlaying {
                nowPlayingCard(nowPlaying)
            }

            if let failure = statusReadFailure() {
                MacNotice(
                    title: String(localized: "Could not read your library"),
                    advice: nil,
                    error: failure,
                    look: .centered,
                    action: nil
                )
                .frame(maxHeight: .infinity)
            }
            else if let isEmpty {
                if isEmpty {
                    emptyQueue
                }
                else {
                    queueTable
                }
            }
            else {
                // Nothing shows under the card until the first status.
                Color.clear
            }
        }
        .readTask(
            id: UpcomingOpening(hasContext: context != nil, shuffled: shuffled)
        ) {
            await onShowUpcoming()
        }
        .countsLayout(countsBody)
    }

    /// The message of a queue with nothing to play next, which takes the
    /// tracks dropped on it.
    private var emptyQueue: some View {
        MacContentUnavailable(
            title: "Queue is empty",
            description: "Drag tracks here or play an album"
        )
        .frame(maxHeight: .infinity)
        .dropDestination(for: String.self) { dropped, _ in
            guard !dropped.isEmpty else {
                return false
            }
            onInsertTracks(dropped, 0)
            return true
        }
    }

    /// Up next and what's playing from.
    private var queueTable: some View {
        QueueTable(
            content: QueueTableContent(
                // The manual lane plays first, and only it accepts
                // external track drops.
                manual: QueueLane(
                    id: .manual,
                    // Labelled only when it has rows.
                    title: upNextCount == 0
                        ? nil : String(localized: "Up next"),
                    shuffled: false,
                    count: Int(upNextCount),
                    // Core's count and the rows are reads of their
                    // own, so the count can answer before a row does.
                    itemAt: {
                        manual.indices.contains($0) ? manual[$0] : nil
                    },
                    list: nil,
                    onClear: onClearUpNext,
                    onSetShuffle: nil
                ),
                // Partly read: `itemAt` returns `nil` for rows not
                // yet read.
                context: context.flatMap { context in
                    upcoming.total > 0
                        ? QueueLane(
                            id: .context,
                            title: context.heading,
                            shuffled: shuffled,
                            count: upcoming.total,
                            itemAt: upcoming.itemAt,
                            list: upcoming.list,
                            onClear: onClearPlayingFrom,
                            onSetShuffle: onSetShuffle
                        ) : nil
                },
                failure: upcoming.failure.map {
                    ($0, upcoming.onRetry)
                }
            ),
            actions: QueueTableActions(
                onSkipTo: onSkipTo,
                onRemove: onRemove,
                onReorder: onReorder,
                onWriteFailed: onWriteFailed,
                onInsertTracks: onInsertTracks,
                onDropFailed: onDropFailed
            ),
            // The upcoming list sizes its window from the rows the
            // table fits.
            fit: upcoming.fit,
            keep: upcoming.keep
        )
    }

    // MARK: - Now Playing

    /// The now-playing card: cover, title, artist, and a progress strip on an
    /// elevated surface.
    ///
    /// VoiceOver reads the words, then Play or Pause, then the strip. Left to
    /// sort by frame, it reads Pause between the title and the artist, since
    /// the button's top sits above the artist's line.
    private func nowPlayingCard(_ nowPlaying: QueueNowPlaying) -> some View {
        HStack(alignment: .top, spacing: ThemeSpace.group) {
            Artwork(
                content: nowPlaying.cover,
                pointSize: ThemeSize.barArtwork,
                cornerRadius: ThemeRadius.artwork,
                shadow: .bar
            )
            .equatable()
            .fixedSize()
            .allowsHitTesting(false)
            .accessibilitySortPriority(NowPlayingReadingOrder.cover)

            nowPlayingText(nowPlaying)
                .frame(maxWidth: .infinity, alignment: .leading)
                .allowsHitTesting(false)

            PlayPauseControl(
                isPlaying: isPlaying,
                glyphFont: ThemeIcon.medium.font,
                targetSize: ThemeSize.hitTarget,
                look: .card,
                onToggle: onPlayPause
            )
            .fixedSize()
            .accessibilitySortPriority(NowPlayingReadingOrder.playPause)
        }
        .accessibilityElement(children: .contain)
        .padding(ThemeSpace.group)
        .background {
            Button {
                onGoToNowPlaying?()
            } label: {
                Color.clear
                    .contentShape(
                        RoundedRectangle(cornerRadius: ThemeRadius.card)
                    )
            }
            .buttonStyle(.accentPlain)
            .disabled(onGoToNowPlaying == nil)
            .help("Go to now playing")
            .accessibilityLabel("Go to now playing")
        }
        .playingTrackMenu(nowPlaying.track)
        .card(elevated: true)
        .overlay {
            RoundedRectangle(cornerRadius: ThemeRadius.card)
                .strokeBorder(Theme.hairline, lineWidth: ThemeSpace.hairline)
        }
        .padding(.horizontal, ThemeSpace.group)
        .padding(.bottom, ThemeSpace.compact)
    }

    private func nowPlayingText(_ nowPlaying: QueueNowPlaying) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            // Not `MacEyebrow`: this label is accent, not secondary.
            Text("Now playing")
                .themeText(.eyebrow)
                .foregroundStyle(Theme.accent)
                .accessibilitySortPriority(NowPlayingReadingOrder.eyebrow)
            if let title = nowPlaying.title {
                Text(title)
                    .themeText(.rowTitle)
                    .lineLimit(1)
                    .accessibilitySortPriority(NowPlayingReadingOrder.title)
            }
            if let artist = nowPlaying.artist {
                Text(artist)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .lineLimit(1)
                    .accessibilitySortPriority(NowPlayingReadingOrder.artist)
            }
            NowPlayingStrip(playbackStore: nowPlaying.playbackStore)
                .frame(height: 10)
                .padding(.top, ThemeSpace.compact)
        }
    }
}

/// The card's strip, which reads the track's line here so that a new line
/// re-evaluates the strip alone.
private struct NowPlayingStrip: View {
    @CountsBody(NowPlayingStrip.self)
    private var countsBody

    let playbackStore: PlaybackStore

    var body: some View {
        ProgressStripRepresentable(line: playbackStore.trackLine)
            .countsLayout(countsBody)
    }
}

/// The now-playing card's VoiceOver order, highest first: the cover and the
/// words, then Play or Pause; the position strip keeps the default and comes
/// last.
private enum NowPlayingReadingOrder {
    static let cover: Double = 5
    static let eyebrow: Double = 4
    static let title: Double = 3
    static let artist: Double = 2
    static let playPause: Double = 1
}
