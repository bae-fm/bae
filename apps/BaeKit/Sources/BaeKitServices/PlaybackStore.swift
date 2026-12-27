import BaeKit
import BaeKitStore
import Combine
import SwiftUI
import os.log

private let logger = Logger.bae("PlaybackStore")

/// The output level after the first playback value. A view that needs
/// readiness can observe the reference without observing slider changes.
@Observable
public final class PlaybackLevel {
    public fileprivate(set) var volume: Float
    fileprivate var isMuted: Bool

    fileprivate init(volume: Float, isMuted: Bool) {
        self.volume = volume
        self.isMuted = isMuted
    }
}

/// Queue status can arrive before the first playback value.
@Observable
public final class PlaybackRepeat {
    public fileprivate(set) var mode: BridgeRepeatMode

    fileprivate init(_ mode: BridgeRepeatMode) {
        self.mode = mode
    }
}

/// Both subscriptions have answered. Each control observes its own value.
public struct PlaybackControls {
    public let level: PlaybackLevel
    public let repeating: PlaybackRepeat
}

/// Mirror of core's playback state, written by the playback, timeline, queue
/// status and Up Next subscriptions. Views read it and act through
/// `appHandle`.
///
/// Not `@MainActor` as a whole; only the upcoming-read methods are, since
/// the read they open hands its values to `self` on the main actor.
@Observable
public class PlaybackStore {
    /// What playback is doing to which track, as core's latest value says.
    public private(set) var nowPlaying: BridgePlaybackValueState = .stopped
    /// Why the last read of playback's values failed, until a read returns
    /// them again: what plays is not known meanwhile.
    public private(set) var valuesReadFailure: DisplayError?
    /// Why the last read of the queue's status failed, until a read returns it again.
    public private(set) var queueStatusReadFailure: DisplayError?
    /// The id of the side-pause prompt the person dismissed, which stays
    /// hidden while core's values keep naming it.
    private var dismissedSidePausePromptId: String?

    /// The volume and mute, as core's latest playback value says them; `nil`
    /// until the first one.
    private var level: PlaybackLevel?
    /// The repeat mode, as core's latest queue status says it; `nil` until
    /// the first one.
    private var repeating: PlaybackRepeat?

    public var controls: PlaybackControls? {
        guard let level, let repeating else { return nil }
        return PlaybackControls(level: level, repeating: repeating)
    }

    /// The volume, mute and repeat mode; `nil` until core's first playback
    /// value and first queue status have said them.
    public var settings: PlaybackSettings? {
        guard let controls else { return nil }
        return PlaybackSettings(
            volume: controls.level.volume,
            isMuted: controls.level.isMuted,
            repeatMode: controls.repeating.mode
        )
    }
    /// Why playback last failed, which the failure alert shows; `nil` once
    /// playback plays again or the person dismisses the alert.
    public internal(set) var failure: BridgePlaybackErrorReason?
    /// The manual lane ("Up next") — explicitly enqueued tracks, drained first.
    public private(set) var manualQueue: [BridgeQueueEntry] = []
    /// How many entries Up next has, which core gives with the entries.
    public private(set) var upNextCount: UInt32 = 0
    /// Whether nothing is to play after the playing track, as core's queue
    /// status says; `nil` until the first one.
    public private(set) var queueIsEmpty: Bool?
    /// What's playing from, or `nil`. Its tracks are the `upcoming` list.
    public var queueContext: QueuePlaybackContext?
    /// Whether shuffle is on, which holds with nothing playing: the next play
    /// starts shuffled.
    public private(set) var shuffled = false
    /// The context's tracks after the playing one, with the order they read
    /// in and why a later read failed; `nil` until `showUpcoming` has opened
    /// them, and again once no context plays.
    private var upcoming: OpenUpcoming?
    /// Which `showUpcoming` call is the latest, so one a later call has
    /// replaced does not open a list.
    @ObservationIgnored
    private var upcomingOpening = 0
    /// The side pane's height and its rows' height, which size the
    /// upcoming list's window; nil until the panel measures its height.
    @ObservationIgnored
    @MainActor
    private var upcomingScreen: (height: CGFloat, rowHeight: CGFloat)?
    /// The list `showUpcoming` opened last, which the side pane's height
    /// reaches while it reads its first rows, before it is `upcoming`.
    @ObservationIgnored
    private weak var openingUpcomingList: PaginatedList<BridgeQueueEntry>?

    /// Whether the queue keeps its top upcoming track where it is when
    /// tracks come or go above it, which the upcoming list is told.
    @ObservationIgnored
    @MainActor
    private var upcomingKeepsTopRow = false

    /// The line the playing track follows, as core's latest timeline says
    /// it: `nil` until the track reports a position, and once nothing plays.
    public private(set) var trackLine: PlaybackLine?
    /// The line the preview clip follows, as core's latest timeline says it.
    public private(set) var previewLine: PlaybackLine?

    /// The parts of the playing track whose bytes this device holds, under
    /// its track id, which the stream hands the seek bar.
    public let trackBuffered: LatestStream<BridgeTrackBuffered>

    /// The count of tracks each add puts in the queue; drives the queue
    /// button's "+N" badge.
    @ObservationIgnored
    private let queueItemsAddedSubject: PassthroughSubject<Int, Never>

    /// The badge's events, one publisher for the store's life: a view that
    /// takes it gets the same value on each of its parent's body runs, so
    /// SwiftUI does not run the view's body again for it.
    @ObservationIgnored
    public let queueItemsAddedPublisher: AnyPublisher<Int, Never>

    /// A store whose held parts the subscription fills, or, for a shot,
    /// fixed ones.
    public init(
        trackBuffered: LatestStream<BridgeTrackBuffered> = .trackBuffered()
    ) {
        let added = PassthroughSubject<Int, Never>()
        queueItemsAddedSubject = added
        queueItemsAddedPublisher = added.eraseToAnyPublisher()
        self.trackBuffered = trackBuffered
    }

    /// Take the lines core's latest timeline says.
    public func applyTimeline(_ timeline: BridgePlaybackTimeline) {
        trackLine = timeline.library.map { PlaybackLine($0) }
        previewLine = timeline.preview.map { PlaybackLine($0) }
    }

    /// The parts of `trackId` whose bytes this device holds, for the seek
    /// bar drawing them; `nil` while no track plays.
    public func trackBuffered(forTrack trackId: String?)
        -> LatestSource<BridgeTrackBuffered>?
    {
        trackId.map { trackBuffered.source(for: $0) }
    }

    public var presentedSidePausePrompt: BridgeSidePausePrompt? {
        guard let prompt = nowPlaying.sidePausePrompt,
            prompt.id != dismissedSidePausePromptId
        else {
            return nil
        }
        return prompt
    }

    public func dismissSidePausePrompt(_ prompt: BridgeSidePausePrompt) {
        dismissedSidePausePromptId = prompt.id
    }

    /// Take the state core's latest value says. A value with no side-pause
    /// prompt ends the pause the person dismissed a prompt in, so the store
    /// forgets that prompt's id, and a later pause at the same boundary,
    /// which carries the same id, shows its prompt again. A value with a
    /// different prompt shows it, since its id is not the dismissed one.
    public func apply(_ state: BridgePlaybackValueState) {
        nowPlaying = state
        valuesReadFailure = nil
        if state.sidePausePrompt == nil {
            dismissedSidePausePromptId = nil
        }
    }

    /// Take the volume and mute core's latest playback value says.
    public func applyLevel(volume: Float, isMuted: Bool) {
        if let level {
            level.volume = volume
            level.isMuted = isMuted
        }
        else {
            level = PlaybackLevel(volume: volume, isMuted: isMuted)
        }
    }

    /// A read of playback's values failed with `error`.
    public func failValuesRead(_ error: any Error) {
        valuesReadFailure = DisplayError(error)
    }

    /// Tracks went into Up Next: the queue button's badge shows how many.
    /// When no tracks went in, the store sends nothing.
    public func publishQueueItemsAdded(_ count: Int) {
        guard count > 0 else {
            return
        }
        queueItemsAddedSubject.send(count)
    }
}

extension PlaybackStore {
    /// Take core's queue status. A status without a context ends the
    /// upcoming list: there is no tail to read.
    @MainActor
    public func applyQueueStatus(_ status: BridgeQueueStatus) {
        queueStatusReadFailure = nil
        queueIsEmpty = status.isEmpty
        queueContext = status.context.map(QueuePlaybackContext.init(bridge:))
        shuffled = status.shuffled
        if let repeating {
            repeating.mode = status.repeatMode
        }
        else {
            repeating = PlaybackRepeat(status.repeatMode)
        }
        if queueContext == nil {
            closeUpcoming()
        }
    }

    @MainActor
    func failQueueStatusRead(_ error: any Error) {
        queueStatusReadFailure = DisplayError(error)
    }

    /// Take core's Up Next entries and their count.
    @MainActor
    public func applyUpNext(_ upNext: BridgeUpNext) {
        manualQueue = upNext.entries
        upNextCount = upNext.count
    }

    /// How many positions a queue that keeps its top row lays out for the
    /// context's tail: the upcoming list's count, or as far as its rows reach
    /// while they are ahead of it (`PaginatedList.stackPositionCount`); 0
    /// until the list is open and has answered.
    @MainActor
    public var upcomingStackCount: Int {
        upcoming?.list.stackPositionCount ?? 0
    }

    /// Advances when the open upcoming list's rows or count change
    /// (`PaginatedList.contentRevision`).
    @MainActor
    public var upcomingRevision: UInt64 {
        upcoming?.list.contentRevision ?? 0
    }

    /// The upcoming item at `index`, or `nil` when it is not read or past
    /// the end.
    @MainActor
    public func upcomingItem(at index: Int) -> BridgeQueueEntry? {
        upcoming?.list.row(at: index)
    }

    /// The rows the upcoming list has read, with their place in the tail; `nil`
    /// until its view delivers.
    @MainActor
    public var upcomingWindow: ListViewDelivery<BridgeQueueEntry>? {
        upcoming?.list.delivered
    }

    /// The play that filled the rows of `upcomingWindow`, which a new play of
    /// what's playing from changes; `nil` until the list's view delivers.
    @MainActor
    public var upcomingPlay: Int64? {
        upcoming?.list.delivered?.play
    }

    /// Names the open upcoming list, which changes when a new one replaces it
    /// and so restarts the rows' holds; `nil` while none is open.
    @MainActor
    public var upcomingEpoch: LoadEpoch? {
        upcoming?.list.loadEpoch
    }

    /// Hold the upcoming item at `index` for as long as the call runs, so the
    /// list reads the window around it.
    @MainActor
    public func holdUpcoming(at index: Int) async {
        await upcoming?.list.holdPage(containing: index)
    }

    /// Why the store could not read the upcoming list: its first read failed,
    /// or a later one did.
    @MainActor
    public var upcomingFailure: DisplayError? {
        upcoming?.readFailure ?? upcoming?.list.initialLoadError
    }

    /// Open the upcoming list in the lane's current order, shuffled or not,
    /// while a context plays, and wait for its first rows; its count arrives
    /// after them. The lane keeps showing the list in the other order until
    /// the new list's first read returns, so turning shuffle on or off does
    /// not empty the lane.
    @MainActor
    public func showUpcoming(queue: Queue) async {
        guard upcoming?.shuffled != shuffled else { return }
        await openUpcoming(queue: queue)
    }

    @MainActor
    private func openUpcoming(queue: Queue) async {
        guard !Task.isCancelled, queueContext != nil else { return }
        upcomingOpening += 1
        let opening = upcomingOpening
        let order = shuffled
        weak var openingList: OpenUpcoming?
        let list = PaginatedList(
            queries: queue.upcomingQueries(order),
            onError: { error in
                logger.warning(
                    "upcoming queue read failed: \(String(reflecting: error))"
                )
                openingList?.readFailure = DisplayError(error)
            }
        )
        let opened = OpenUpcoming(list: list, shuffled: order)
        openingList = opened
        openingUpcomingList = list
        if let upcomingScreen {
            list.fit(
                height: upcomingScreen.height,
                rowHeight: upcomingScreen.rowHeight
            )
        }
        list.keepsTopRow = upcomingKeepsTopRow
        await list.loadInitial()
        guard !Task.isCancelled, upcomingOpening == opening,
            queueContext != nil, shuffled == order
        else {
            list.cancel()
            return
        }
        upcoming?.list.cancel()
        upcoming = opened
    }

    /// The side pane is `height` tall, its rows `rowHeight` tall: size the
    /// upcoming list's window to the rows it fits.
    @MainActor
    public func fitUpcoming(height: CGFloat, rowHeight: CGFloat) {
        upcomingScreen = (height, rowHeight)
        upcoming?.list.fit(height: height, rowHeight: rowHeight)
        openingUpcomingList?.fit(height: height, rowHeight: rowHeight)
    }

    /// The open upcoming list's `topRowMovedBy`, 0 while none is open.
    @MainActor
    public var upcomingTopRowMovedBy: Int {
        upcoming?.list.topRowMovedBy ?? 0
    }

    /// The queue shows the upcoming track at `top`, as the queue drew it, as
    /// the first one that it can keep in place, or none when `top` is nil. It
    /// keeps that track where it is when tracks come or go above it, or not, as
    /// `kept` says.
    @MainActor
    public func showUpcomingTopRow(_ top: DrawnListPlace?, kept: Bool) {
        upcomingKeepsTopRow = kept
        guard let list = upcoming?.list else { return }
        list.showTopRow(
            top.map { list.position(of: $0) },
            kept: kept
        )
    }

    /// The queue keeps the upcoming track at `top`, as the queue drew it, where
    /// it is, though it has scrolled it off and shows other tracks.
    @MainActor
    public func keepUpcomingOffScreenRow(_ top: DrawnListPlace) {
        upcomingKeepsTopRow = true
        guard let list = upcoming?.list else { return }
        list.keepOffScreenRow(list.position(of: top))
    }

    /// Open the upcoming list again after a failure.
    @MainActor
    public func retryUpcoming(queue: Queue) async {
        await openUpcoming(queue: queue)
    }

    /// Stop the upcoming list and forget it.
    @MainActor
    private func closeUpcoming() {
        upcomingOpening += 1
        upcoming?.list.cancel()
        upcoming = nil
    }
}

/// The upcoming list `showUpcoming` opened: the context's tracks after the
/// playing one, read through one view with a count of its own.
@Observable
private final class OpenUpcoming {
    let list: PaginatedList<BridgeQueueEntry>
    /// Whether `list` reads the tracks shuffled.
    let shuffled: Bool
    /// Why a later read of `list` failed. The list shows what it has, and
    /// the queue says it couldn't read the rest.
    var readFailure: DisplayError?

    init(list: PaginatedList<BridgeQueueEntry>, shuffled: Bool) {
        self.list = list
        self.shuffled = shuffled
    }
}

// ── NowPlaying ─────────────────────────────────────────────────────────

extension BridgePlaybackPauseReason {
    public var sidePausePrompt: BridgeSidePausePrompt? {
        guard case .sideEnded(prompt: let prompt) = self else {
            return nil
        }
        return prompt
    }
}

extension BridgeSidePausePrompt {
    /// "Side A ended", from the heading of the side or disc that ended.
    public func title() -> String {
        String(
            format: localizedCoreString(bridgeSidePauseTitleKey(ended: ended)),
            ended.text
        )
    }

    /// The checkbox that keeps pausing at boundaries like the one that ended.
    public func keepPausingLabel() -> String {
        localizedCoreString(bridgeSidePauseKeepPausingKey(ended: ended))
    }
}

extension BridgeNowPlayingDisplay {
    /// The track as the library lists it, with the person's rating of it;
    /// `nil` once the library no longer holds it.
    public var listed: BridgeListedTrack? {
        switch self {
        case .library(let track): track
        case .removed: nil
        }
    }

    /// The library's display of the track; `nil` once the library no longer
    /// holds it.
    public var library: BridgeTrackDisplay? { listed?.display }

    /// The title the now-playing bar, the mini player and the system media
    /// controls show: the track's, or the line saying the library no longer
    /// holds it.
    public var title: String {
        switch self {
        case .library(let track): track.display.title
        case .removed: localizedCoreString("core.playback.removed_track")
        }
    }
}

extension BridgeLoadingTrack {
    /// The track being loaded. Until core prepares it, its length is not
    /// known, so its `durationMs` is `nil`.
    public var nowPlayingTrack: BridgeNowPlayingTrack {
        switch self {
        case .unprepared(let trackId, let display):
            BridgeNowPlayingTrack(
                track: BridgePlayingTrack(trackId: trackId, durationMs: nil),
                display: display
            )
        case .prepared(let track): track
        }
    }
}

extension BridgePlaybackValueState {
    public var isActive: Bool {
        if case .stopped = self {
            return false
        }
        return true
    }

    /// The track the state names: the one loading, playing or paused.
    public var nowPlayingTrack: BridgeNowPlayingTrack? {
        switch self {
        case .playing(let track), .paused(let track, _): track
        case .loading(let loading, _): loading.nowPlayingTrack
        case .stopped: nil
        }
    }

    /// The id of the track the state names.
    public var trackId: String? { nowPlayingTrack?.track.trackId }

    /// What the library shows of the track the state names.
    public var display: BridgeNowPlayingDisplay? { nowPlayingTrack?.display }

    public var secondaryLine: String? {
        if case .paused(_, let reason) = self,
            let prompt = reason.sidePausePrompt
        {
            return prompt.title()
        }
        return display?.library?.artistLine?.text
    }

    /// Whether a load waits on a download, for the arc around Play.
    public var waitsOnStorage: Bool {
        switch self {
        case .loading(_, let waitsOnStorage): waitsOnStorage
        case .playing, .paused, .stopped: false
        }
    }

    /// What playback does with the track the state names, as the row of
    /// that track draws it; `nil` while stopped.
    public var currentTrackState: BridgeCurrentTrackState? {
        switch self {
        case .loading: .loading
        case .playing: .playing
        case .paused: .paused
        case .stopped: nil
        }
    }

    /// Loading counts as playing, so the transport keeps the pause glyph
    /// through a track change instead of flickering.
    public var isPlaying: Bool {
        switch self {
        case .playing, .loading: true
        case .paused, .stopped: false
        }
    }

    fileprivate var sidePausePrompt: BridgeSidePausePrompt? {
        guard case .paused(_, let reason) = self else {
            return nil
        }
        return reason.sidePausePrompt
    }
}
