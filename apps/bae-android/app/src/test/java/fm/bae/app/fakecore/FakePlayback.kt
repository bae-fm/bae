package fm.bae.app.fakecore

import uniffi.bae_bridge_playback.AirPlayCodePromptCallback
import uniffi.bae_bridge_playback.BridgeBrowsingFor
import uniffi.bae_bridge_playback.BridgeLocalTimeZone
import uniffi.bae_bridge_playback.BridgePlayback
import uniffi.bae_bridge_playback.BridgeQueueGap
import uniffi.bae_bridge_playback.BridgeRepeatMode
import uniffi.bae_bridge_playback.CastPickerListsNothingSubscription
import uniffi.bae_bridge_playback.PlaybackTimelineSubscription
import uniffi.bae_bridge_playback.PlaybackValuesSubscription
import uniffi.bae_bridge_playback.TrackBufferedStream
import uniffi.bae_bridge_playback.UpcomingCountSubscription
import uniffi.bae_bridge_playback.UpcomingViewSubscription
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgePreviewTarget
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeTrackList
import uniffi.bae_bridge_playback.NoHandle as PlaybackNoHandle

/** A queue write the app made to the fake core, with its arguments. */
internal sealed interface QueueCall {
    data class AddReleaseNext(
        val releaseId: String,
    ) : QueueCall

    data class AddReleaseToQueue(
        val releaseId: String,
    ) : QueueCall

    data class AddNext(
        val trackIds: List<String>,
    ) : QueueCall

    data class AddToQueue(
        val trackIds: List<String>,
    ) : QueueCall
}

/** The bridge handle's playback calls: what the tests record, the reads they deliver to, and no other call. */
internal open class FakePlayback(
    private val line: AnswerLine? = null,
) : BridgePlayback(PlaybackNoHandle) {
    var pauseCount = 0
    var resumeCount = 0
    var playbackFailureDismissals = 0

    val playReleaseCalls = mutableListOf<Triple<String, String?, Boolean>>()

    private val recordedQueueCalls = mutableListOf<QueueCall>()

    /** The queue writes the app made, in the order they reached the fake. */
    val queueCalls: List<QueueCall> get() = synchronized(recordedQueueCalls) { recordedQueueCalls.toList() }

    /** How many tracks the release [releaseId] has, which the queue writes of a whole release answer with. */
    var tracksInRelease: (releaseId: String) -> UInt = { unfaked("tracksInRelease") }

    private fun queued(call: QueueCall) {
        synchronized(recordedQueueCalls) { recordedQueueCalls += call }
    }

    val playTracksCalls = mutableListOf<Pair<List<String>, UInt>>()

    /** The playback values the player answers, which a test delivers to. */
    val playbackValues = FakePlaybackValuesSubscription(line)

    private val currentTrackReaders = mutableListOf<(FakeCurrentTrack?) -> Unit>()

    /** The track the player names now, which the fake's track-list reads mark; this fake names none. */
    var currentTrack: FakeCurrentTrack? = null
        private set

    /** Call [reader] each time the current track or its state changes. */
    fun watchCurrentTrack(reader: (FakeCurrentTrack?) -> Unit) {
        synchronized(currentTrackReaders) { currentTrackReaders += reader }
    }

    /** Name [track] as the current track and tell each reader when that changes it. */
    protected fun nameCurrentTrack(track: FakeCurrentTrack?) {
        if (track == currentTrack) return
        currentTrack = track
        synchronized(currentTrackReaders) { currentTrackReaders.toList() }.forEach { it(track) }
    }

    override fun subscribePlaybackValues(): PlaybackValuesSubscription = playbackValues

    /** The playback timeline the player answers, which a test delivers to. */
    val playbackTimeline = FakePlaybackTimelineSubscription(line)

    override fun subscribePlaybackTimeline(): PlaybackTimelineSubscription = playbackTimeline

    override fun pause() {
        pauseCount++
    }

    override fun resume() {
        resumeCount++
    }

    override suspend fun savePlaybackState() {}

    override fun feedTrackBuffered(): TrackBufferedStream = FakeTrackBufferedStream()

    override fun subscribeCastPickerListsNothing(): CastPickerListsNothingSubscription = FakeCastPickerListsNothingSubscription(line)

    override fun subscribeCastReceivers() = FakeCastReceiversSubscription()

    override fun subscribeQueueStatus() = FakeQueueStatusSubscription(line)

    override fun subscribeMediaControl() = FakeMediaControlSubscription(line)

    override fun subscribePreview() = FakePreviewSubscription(line)

    override fun subscribeUpNext() = FakeUpNextSubscription(line)

    override fun subscribeSessionUpNext(limit: UInt) = FakeSessionUpNextSubscription(line)

    override suspend fun playRelease(
        releaseId: String,
        startTrackId: String?,
        shuffle: Boolean,
    ): BridgePlayOutcome {
        playReleaseCalls.add(Triple(releaseId, startTrackId, shuffle))
        return BridgePlayOutcome.Playing
    }

    override suspend fun playTracks(
        trackIds: List<String>,
        startIndex: UInt,
    ): BridgePlayOutcome {
        playTracksCalls.add(trackIds to startIndex)
        return BridgePlayOutcome.Playing
    }

    override suspend fun addNext(trackIds: List<String>): UInt {
        queued(QueueCall.AddNext(trackIds))
        return trackIds.size.toUInt()
    }

    override suspend fun addPickedNext(
        list: BridgeTrackList,
        trackIds: List<String>,
    ): UInt {
        unfaked("addPickedNext")
    }

    override suspend fun addPickedToQueue(
        list: BridgeTrackList,
        trackIds: List<String>,
    ): UInt {
        unfaked("addPickedToQueue")
    }

    override suspend fun addReleaseNext(releaseId: String): UInt {
        queued(QueueCall.AddReleaseNext(releaseId))
        return tracksInRelease(releaseId)
    }

    override suspend fun addReleaseToQueue(releaseId: String): UInt {
        queued(QueueCall.AddReleaseToQueue(releaseId))
        return tracksInRelease(releaseId)
    }

    override suspend fun addToQueue(trackIds: List<String>): UInt {
        queued(QueueCall.AddToQueue(trackIds))
        return trackIds.size.toUInt()
    }

    override fun cancelSidePauseCountdown() {
        unfaked("cancelSidePauseCountdown")
    }

    override suspend fun dismissPlaybackFailure() {
        playbackFailureDismissals++
    }

    override suspend fun clearPlayingFrom() {
        unfaked("clearPlayingFrom")
    }

    override suspend fun clearUpNext() {
        unfaked("clearUpNext")
    }

    override suspend fun insertInQueue(
        trackIds: List<String>,
        index: UInt,
    ): UInt {
        unfaked("insertInQueue")
    }

    override fun nextTrack() {
        unfaked("nextTrack")
    }

    /** How many times the app asked to play the library shuffled. */
    var libraryShuffledCount = 0
        private set

    override suspend fun playLibraryShuffled(): BridgePlayOutcome {
        libraryShuffledCount++
        return BridgePlayOutcome.Playing
    }

    override suspend fun playReleases(releaseIds: List<String>): BridgePlayOutcome = unfaked("playReleases")

    override fun previewPlay(target: BridgePreviewTarget) {
        unfaked("previewPlay")
    }

    override fun previewSeekByRatio(ratio: Double) {
        unfaked("previewSeekByRatio")
    }

    override fun previewSetPaused(paused: Boolean) {
        unfaked("previewSetPaused")
    }

    override fun previewStop() {
        unfaked("previewStop")
    }

    override fun previousTrack() {
        unfaked("previousTrack")
    }

    override suspend fun removeEntry(entryId: String) {
        unfaked("removeEntry")
    }

    override suspend fun reorderEntry(
        entryId: String,
        gap: BridgeQueueGap,
    ): ULong? = unfaked("reorderEntry")

    override suspend fun playPickedTracks(
        list: BridgeTrackList,
        trackIds: List<String>,
    ): BridgePlayOutcome = unfaked("playPickedTracks")

    override fun seekByRatio(ratio: Double) {
        unfaked("seekByRatio")
    }

    override fun setLocalTimeZone(zone: BridgeLocalTimeZone) {
        // The session tells every handle its time zone as it wires up, and no test reads it.
    }

    override fun cancelVolumeDrag() {
        unfaked("cancelVolumeDrag")
    }

    override suspend fun setMuted(muted: Boolean) {
        unfaked("setMuted")
    }

    override suspend fun setRepeatMode(mode: BridgeRepeatMode) {
        unfaked("setRepeatMode")
    }

    override suspend fun setShuffle(on: Boolean) {
        unfaked("setShuffle")
    }

    override suspend fun setVolume(volume: Float) {
        unfaked("setVolume")
    }

    override fun setVolumeLive(volume: Float) {
        unfaked("setVolumeLive")
    }

    override suspend fun skipToEntry(entryId: String) {
        unfaked("skipToEntry")
    }

    override fun stop() {
        unfaked("stop")
    }

    override suspend fun castTo(
        deviceId: String,
        prompt: AirPlayCodePromptCallback,
    ) {
        unfaked("castTo")
    }

    override suspend fun setCastEnabled(enabled: Boolean) {
        unfaked("setCastEnabled")
    }

    override suspend fun setCastTranscodeFormat(format: BridgeCastTranscodeFormat) {
        unfaked("setCastTranscodeFormat")
    }

    override fun startCastDiscovery(asker: BridgeBrowsingFor) {
        unfaked("startCastDiscovery")
    }

    override fun stopCastDiscovery(asker: BridgeBrowsingFor) {
        unfaked("stopCastDiscovery")
    }

    override fun stopCasting() {
        unfaked("stopCasting")
    }

    override fun subscribeUpcomingView(
        shuffled: Boolean,
        rows: BridgeRowsOnScreen,
    ): UpcomingViewSubscription = unfaked("subscribeUpcomingView")

    override fun subscribeUpcomingCount(shuffled: Boolean): UpcomingCountSubscription = unfaked("subscribeUpcomingCount")
}
