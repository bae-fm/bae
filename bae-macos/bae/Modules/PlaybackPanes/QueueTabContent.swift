import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The context lane as the panel draws it: its length, the rows read so far,
/// and how to hold a row's place in its list. The container builds this
/// value from the store, so the panel draws without the store.
struct QueueUpcoming {
    let total: Int
    /// `nil` for a row not yet read.
    let itemAt: (Int) -> BridgeQueueEntry?
    /// Names the list the store reads the rows from; `nil` while none is
    /// open.
    let epoch: LoadEpoch?
    let holdRow: @MainActor (_ index: Int) async -> Void
    /// Tell the list how tall the panel is, which sizes the window it reads
    /// to the rows the panel fits.
    var fit: @MainActor (_ height: CGFloat) -> Void = { _ in }
    /// Why the read failed, when it did.
    let failure: DisplayError?
    let onRetry: () -> Void
}

extension QueueUpcoming {
    /// The lane as the store holds it.
    @MainActor
    init(store: PlaybackStore, queue: Queue) {
        self.init(
            total: store.upcomingTotal,
            itemAt: { store.upcomingItem(at: $0) },
            epoch: store.upcomingEpoch,
            holdRow: { await store.holdUpcoming(at: $0) },
            fit: {
                store.fitUpcoming(height: $0, rowHeight: QueueSection.rowHeight)
            },
            failure: store.upcomingFailure,
            onRetry: {
                Task { await store.retryUpcoming(queue: queue) }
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
/// manual "Up next" and context lanes as `QueueSection`s sharing one drag
/// coordinator, drawn from the values it is given. `MacQueuePanelContainer`
/// reads the stores for it.
struct QueueTabContent: View {
    @CountsBody(QueueTabContent.self)
    private var countsBody

    let rowHover: QueueRowHover
    /// The manual "Up next" lane, played first and always loaded in full.
    let manual: [BridgeQueueEntry]
    /// How many entries the "Up next" lane holds, as core counts them.
    let upNextCount: UInt32
    /// Whether nothing is to play after the playing track, as core says.
    let isEmpty: Bool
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
    let onRemove: (String) -> Void
    /// Move the entry `entryId` to `position` among its lane's rows. Answers
    /// whether it moved: `false` when the queue changed first and nothing
    /// moved.
    let onReorder:
        @MainActor (
            _ entryId: String, _ lane: BridgeQueueLane, _ position: UInt64
        ) async throws -> Bool
    /// Shows why a reorder failed.
    let onReorderFailed: @MainActor (any Error) -> Void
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

    // Shared because a context row can be dragged into the manual lane.
    @State
    private var dragCoordinator = QueueDragCoordinator()

    var body: some View {
        VStack(spacing: 0) {
            if let nowPlaying {
                nowPlayingCard(nowPlaying)
            }

            if isEmpty {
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
            else {
                // No scroller: it only flashed as the pane animated in.
                ScrollView {
                    // Not lazy: `zIndex` has no effect in a lazy stack, and the
                    // drag-source section must draw above the other.
                    VStack(spacing: 0) {
                        // The manual lane plays first, and only it accepts
                        // external track drops.
                        QueueSection(
                            // Labelled only when it has rows.
                            title: upNextCount == 0
                                ? nil : String(localized: "Up next"),
                            shuffled: false,
                            count: Int(upNextCount),
                            itemAt: { manual[$0] },
                            loadEpoch: nil,
                            holdRow: nil,
                            acceptsExternalDrops: true,
                            laneId: .manual,
                            rowHover: rowHover,
                            coordinator: dragCoordinator,
                            onClear: onClearUpNext,
                            onSkipTo: onSkipTo,
                            onRemove: onRemove,
                            onReorder: onReorder,
                            onReorderFailed: onReorderFailed,
                            onInsertTracks: onInsertTracks,
                            onDropFailed: onDropFailed,
                            onSetShuffle: nil,
                        )
                        .zIndex(dragCoordinator.isDragSource(.manual) ? 1 : 0)

                        if let context, upcoming.total > 0 {
                            // Partly read: `itemAt` returns `nil` for rows
                            // not yet read.
                            QueueSection(
                                title: Self.contextSectionTitle(context),
                                shuffled: shuffled,
                                count: upcoming.total,
                                itemAt: upcoming.itemAt,
                                loadEpoch: upcoming.epoch,
                                holdRow: upcoming.holdRow,
                                acceptsExternalDrops: false,
                                laneId: .context,
                                rowHover: rowHover,
                                coordinator: dragCoordinator,
                                onClear: onClearPlayingFrom,
                                onSkipTo: onSkipTo,
                                onRemove: onRemove,
                                onReorder: onReorder,
                                onReorderFailed: onReorderFailed,
                                onInsertTracks: onInsertTracks,
                                onDropFailed: onDropFailed,
                                onSetShuffle: onSetShuffle,
                            )
                            .zIndex(
                                dragCoordinator.isDragSource(.context) ? 1 : 0
                            )
                            if let failure = upcoming.failure {
                                UpcomingFailureRow(
                                    failure: failure,
                                    onRetry: upcoming.onRetry
                                )
                            }
                        }
                    }
                }
                .coordinateSpace(name: "queuePane")
                .scrollIndicators(.never)
                // The upcoming list sizes its window from the rows the panel
                // fits.
                .onGeometryChange(for: CGFloat.self) { geometry in
                    geometry.size.height
                } action: { height in
                    upcoming.fit(height)
                }
                .onChange(of: upNextCount, initial: true) {
                    // The context section's cross-lane math needs core's
                    // count of the manual lane.
                    dragCoordinator.manualGapCount = Int(upNextCount)
                }
            }
        }
        .readTask(
            id: UpcomingOpening(hasContext: context != nil, shuffled: shuffled)
        ) {
            await onShowUpcoming()
        }
        .countsLayout(countsBody)
    }

    /// The context section's title: "Playing from", plus the album title when
    /// known, for a release; "These tracks" for a list of tracks; "Your
    /// Library" for the library.
    private static func contextSectionTitle(_ context: QueuePlaybackContext)
        -> String
    {
        switch context.kind {
        case .release:
            guard let sourceTitle = context.sourceTitle else {
                return String(localized: "Playing from")
            }
            return String(localized: "Playing from · \(sourceTitle)")
        case .tracks:
            return String(localized: "These tracks")
        case .library:
            return String(localized: "Your library")
        }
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
            .allowsHitTesting(false)
            .accessibilitySortPriority(NowPlayingReadingOrder.cover)

            nowPlayingText(nowPlaying)
                .frame(maxWidth: .infinity, alignment: .leading)
                .allowsHitTesting(false)

            PlayPauseControl(
                isPlaying: isPlaying,
                glyphFont: ThemeIcon.medium.font,
                targetSize: ThemeSize.hitTarget,
                onToggle: onPlayPause
            )
            .foregroundStyle(Theme.textSecondary)
            .background(
                Theme.hover,
                in: RoundedRectangle(cornerRadius: ThemeRadius.control)
            )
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
