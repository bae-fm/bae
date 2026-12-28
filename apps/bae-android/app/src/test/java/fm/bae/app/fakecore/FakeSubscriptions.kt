package fm.bae.app.fakecore

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.channels.Channel
import uniffi.bae_bridge.BridgeFastValue
import uniffi.bae_bridge.BridgeFastValueChange
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_playback.BridgeListedCastReceiver
import uniffi.bae_bridge_playback.BridgePlaybackTimeline
import uniffi.bae_bridge_playback.BridgePlaybackValues
import uniffi.bae_bridge_playback.BridgeTrackBufferedChange
import uniffi.bae_bridge_playback.CastPickerListsNothingSubscription
import uniffi.bae_bridge_playback.CastReceiversSubscription
import uniffi.bae_bridge_playback.PlaybackTimelineSubscription
import uniffi.bae_bridge_playback.PlaybackValuesSubscription
import uniffi.bae_bridge_playback.TrackBufferedStream
import uniffi.bae_bridge_playlists.BridgeCanCreatePlaylist
import uniffi.bae_bridge_playlists.BridgePlaylistCard
import uniffi.bae_bridge_playlists.BridgePlaylistListRow
import uniffi.bae_bridge_playlists.CanCreatePlaylistSubscription
import uniffi.bae_bridge_playlists.PlaylistAddTargetsSubscription
import uniffi.bae_bridge_playlists.PlaylistsEmptySubscription
import uniffi.bae_bridge_playlists.PlaylistsSubscription
import uniffi.bae_bridge_settings.AdminChangesSubscription
import uniffi.bae_bridge_settings.BeforeResetDeletionChange
import uniffi.bae_bridge_settings.BeforeResetDeletionStream
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeConfig
import uniffi.bae_bridge_settings.BridgeDeviceStorage
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteEntry
import uniffi.bae_bridge_settings.BridgeRecordedStorage
import uniffi.bae_bridge_settings.BridgeRefusedInvite
import uniffi.bae_bridge_settings.ConfigSubscription
import uniffi.bae_bridge_settings.DeviceStorageSubscription
import uniffi.bae_bridge_settings.InvitesSubscription
import uniffi.bae_bridge_settings.RecordedStorageSubscription
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.ShareChange
import uniffi.bae_bridge_shared.ShareStream
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeSyncStatusSnapshot
import uniffi.bae_bridge_sync.BridgeSyncing
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity
import uniffi.bae_bridge_sync.DownloadingMetadataLineSubscription
import uniffi.bae_bridge_sync.PinningLineSubscription
import uniffi.bae_bridge_sync.SyncIndicatorSubscription
import uniffi.bae_bridge_sync.SyncStatusSubscription
import uniffi.bae_bridge_sync.SyncingSubscription
import uniffi.bae_bridge_sync.UploadingLineSubscription
import uniffi.bae_bridge_transfers.BridgeTransfersFastValueChange
import uniffi.bae_bridge_transfers.TransfersFastValueStream
import uniffi.bae_bridge_playback.NoHandle as PlaybackNoHandle
import uniffi.bae_bridge_playlists.NoHandle as PlaylistsNoHandle
import uniffi.bae_bridge_settings.NoHandle as SettingsNoHandle
import uniffi.bae_bridge_shared.NoHandle as SharedNoHandle
import uniffi.bae_bridge_sync.NoHandle as SyncNoHandle
import uniffi.bae_bridge_transfers.NoHandle as TransfersNoHandle

/** A stream that holds what a test [deliver]s: each pull waits for the next change, or until it is cancelled. */
internal class FakeFastValueStream : FastValueStream(NoHandle) {
    private val pulls = PullChannel<List<BridgeFastValueChange>>()

    fun deliver(
        key: String,
        value: BridgeFastValue?,
    ) = pulls.deliver(listOf(BridgeFastValueChange(key.encodeToByteArray(), value)))

    override suspend fun next(): List<BridgeFastValueChange> = pulls.next()

    override fun cancel() = pulls.cancel()
}

/** A stream of a deletion's share that nothing feeds: each pull waits until it is cancelled. */
internal class FakeBeforeResetDeletionStream : BeforeResetDeletionStream(SettingsNoHandle) {
    private val cancelled = CompletableDeferred<Unit>()

    override suspend fun next(): List<BeforeResetDeletionChange> {
        cancelled.await()
        throw BridgeException.Cancelled()
    }

    override fun cancel() {
        cancelled.complete(Unit)
    }
}

/** A transfers stream nothing feeds, which holds nothing: each pull waits until it is cancelled. */
internal class FakeTransfersFastValueStream : TransfersFastValueStream(TransfersNoHandle) {
    private val cancelled = CompletableDeferred<Unit>()

    override suspend fun next(): List<BridgeTransfersFastValueChange> {
        cancelled.await()
        throw BridgeException.Cancelled()
    }

    override fun cancel() {
        cancelled.complete(Unit)
    }
}

/** A stream of the shares a test delivers to it: a pull waits until the test delivers or the stream is cancelled. */
internal class FakeShareStream : ShareStream(SharedNoHandle) {
    private val delivered = Channel<List<ShareChange>>(Channel.UNLIMITED)

    fun deliver(changes: List<ShareChange>) {
        delivered.trySend(changes)
    }

    override suspend fun next(): List<ShareChange> = delivered.receiveCatching().getOrNull() ?: throw BridgeException.Cancelled()

    override fun cancel() {
        delivered.close()
    }
}

/** The playing track's held bytes, which nothing writes: each pull waits until cancelled. */
internal class FakeTrackBufferedStream : TrackBufferedStream(PlaybackNoHandle) {
    private val cancelled = CompletableDeferred<Unit>()

    override suspend fun next(): List<BridgeTrackBufferedChange> {
        cancelled.await()
        throw BridgeException.Cancelled()
    }

    override fun cancel() {
        cancelled.complete(Unit)
    }
}

/** Whether the cast picker lists nothing, which nothing delivers: each pull waits until cancelled. */
internal class FakeCastPickerListsNothingSubscription(
    line: AnswerLine? = null,
) : CastPickerListsNothingSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<Boolean>(line)

    fun deliver(value: Boolean) = pulls.deliver(value)

    override suspend fun next(): Boolean = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The receivers the test supplies when discovery starts. */
internal class FakeCastReceiversSubscription(
    line: AnswerLine? = null,
) : CastReceiversSubscription(PlaybackNoHandle) {
    private val receivers = PullChannel<List<BridgeListedCastReceiver>>(line)

    fun deliver(list: List<BridgeListedCastReceiver>) = receivers.deliver(list)

    override suspend fun next() = receivers.next()

    override suspend fun cancel() = receivers.cancel()

    override fun close() = receivers.cancel()
}

/** A sync status a test hands the app a value at a time: each pull waits for the next. */
internal class FakeSyncStatusSubscription(
    line: AnswerLine? = null,
) : SyncStatusSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeSyncStatusSnapshot>(line)

    fun deliver(status: BridgeSyncStatusSnapshot) {
        values.deliver(status)
    }

    override suspend fun next(): BridgeSyncStatusSnapshot = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** What the activity indicator shows, which a test hands the app a value at a time: each pull waits for the next. */
internal class FakeSyncIndicatorSubscription(
    line: AnswerLine? = null,
) : SyncIndicatorSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeSyncIndicator>(line)

    fun deliver(value: BridgeSyncIndicator) {
        values.deliver(value)
    }

    override suspend fun next(): BridgeSyncIndicator = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** Whether sync is syncing, which a test hands the app a value at a time. */
internal class FakeSyncingSubscription(
    line: AnswerLine? = null,
) : SyncingSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeSyncing>(line)

    fun deliver(value: Boolean) {
        values.deliver(BridgeSyncing(syncing = value))
    }

    override suspend fun next(): BridgeSyncing = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** The Uploading line, which a test hands the app a value at a time. */
internal class FakeUploadingLineSubscription(
    line: AnswerLine? = null,
) : UploadingLineSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeUploadQueueActivity?>(line)

    fun deliver(value: BridgeUploadQueueActivity?) {
        values.deliver(value)
    }

    override suspend fun next(): BridgeUploadQueueActivity? = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** The Downloading metadata line, which a test hands the app a value at a time. */
internal class FakeDownloadingMetadataLineSubscription(
    line: AnswerLine? = null,
) : DownloadingMetadataLineSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeMetadataActivity?>(line)

    fun deliver(value: BridgeMetadataActivity?) {
        values.deliver(value)
    }

    override suspend fun next(): BridgeMetadataActivity? = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** The Pinning line, which a test hands the app a value at a time. */
internal class FakePinningLineSubscription(
    line: AnswerLine? = null,
) : PinningLineSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeDownloadQueueActivity?>(line)

    fun deliver(value: BridgeDownloadQueueActivity?) {
        values.deliver(value)
    }

    override suspend fun next(): BridgeDownloadQueueActivity? = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** Admin changes a test hands the app a list at a time: each pull waits for the next. */
internal class FakeAdminChangesSubscription(
    line: AnswerLine? = null,
) : AdminChangesSubscription(SettingsNoHandle) {
    private val values = PullChannel<BridgeAdminChanges>(line)

    fun deliver(changes: BridgeAdminChanges) {
        values.deliver(changes)
    }

    override suspend fun next(): BridgeAdminChanges = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** Open invites a test hands the app a list at a time: each pull waits for the next. */
internal class FakeInvitesSubscription(
    line: AnswerLine? = null,
) : InvitesSubscription(SettingsNoHandle) {
    private val values = PullChannel<List<BridgeInviteEntry>>(line)

    fun deliver(
        invites: List<BridgeInvite>,
        refused: List<BridgeRefusedInvite> = emptyList(),
    ) {
        values.deliver(invites.map { BridgeInviteEntry.Open(it) } + refused.map { BridgeInviteEntry.Refused(it) })
    }

    override suspend fun next(): List<BridgeInviteEntry> = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** A subscription whose writes apply to the last value the fixture published. */
private class WritableRead<T : Any>(
    line: AnswerLine?,
    private val name: String,
) : HoldsPulls {
    val pulls = PullChannel<T>(line)
    private var latest: T? = null

    @Synchronized
    fun deliver(value: T) {
        latest = value
        pulls.deliver(value)
    }

    /** Apply a write and return the value it replaced. */
    @Synchronized
    fun change(write: (T) -> T): T {
        val before = checkNotNull(latest) { "the fixture changed $name before delivering it" }
        val after = write(before)
        if (after != before) deliver(after)
        return before
    }
}

/** The settings: a pull waits until a test delivers or the app cancels. */
internal class FakeConfigSubscription(
    line: AnswerLine? = null,
) : ConfigSubscription(SettingsNoHandle) {
    private val read = WritableRead<BridgeConfig>(line, "the settings")

    val cancelled get() = read.pulls.cancelled

    fun deliver(config: BridgeConfig) = read.deliver(config)

    fun change(write: (BridgeConfig) -> BridgeConfig) {
        read.change(write)
    }

    override suspend fun next() = read.pulls.next()

    override suspend fun cancel() = read.pulls.cancel()

    override fun close() = read.pulls.cancel()
}

/** The recorded storage: a pull waits until a test delivers or the app cancels. */
internal class FakeRecordedStorageSubscription(
    line: AnswerLine? = null,
) : RecordedStorageSubscription(SettingsNoHandle) {
    private val read = WritableRead<BridgeRecordedStorage>(line, "the recorded storage")

    val cancelled get() = read.pulls.cancelled

    fun deliver(recordedStorage: BridgeRecordedStorage) = read.deliver(recordedStorage)

    fun change(write: (BridgeRecordedStorage) -> BridgeRecordedStorage) = read.change(write)

    override suspend fun next() = read.pulls.next()

    override suspend fun cancel() = read.pulls.cancel()

    override fun close() = read.pulls.cancel()
}

/** Playback values a test hands the app a value at a time: each pull waits for the next. */
internal class FakePlaybackValuesSubscription(
    line: AnswerLine? = null,
) : PlaybackValuesSubscription(PlaybackNoHandle) {
    private val values = PullChannel<BridgePlaybackValues>(line)

    fun deliver(playback: BridgePlaybackValues) {
        values.deliver(playback)
    }

    override suspend fun next(): BridgePlaybackValues = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** Timelines a test hands the app one at a time: each pull waits for the next, or answers a failure a test queued. */
internal class FakePlaybackTimelineSubscription(
    line: AnswerLine? = null,
) : PlaybackTimelineSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<BridgePlaybackTimeline>(line)

    fun deliver(timeline: BridgePlaybackTimeline) {
        pulls.deliver(timeline)
    }

    /** The next pull fails with [error]; the pull after it waits again. */
    fun fail(error: BridgeException) {
        pulls.fail(error)
    }

    override suspend fun next(): BridgePlaybackTimeline = pulls.next()

    override suspend fun cancel() {
        pulls.cancel()
    }

    override fun close() {
        pulls.cancel()
    }
}

/** What the phone keeps, a value or a failed read at a time a test hands the app: each pull waits for the next. */
internal class FakeDeviceStorageSubscription(
    line: AnswerLine? = null,
) : DeviceStorageSubscription(SettingsNoHandle) {
    private val pulls = PullChannel<BridgeDeviceStorage>(line)

    fun deliver(storage: BridgeDeviceStorage) {
        pulls.deliver(storage)
    }

    /** The next pull fails with [error]; the pull after it waits again. */
    fun fail(error: BridgeException) {
        pulls.fail(error)
    }

    override suspend fun next(): BridgeDeviceStorage = pulls.next()

    override suspend fun cancel() {
        pulls.cancel()
    }

    override fun close() {
        pulls.cancel()
    }
}

/** The list of playlists, which a test hands the app a value at a time: each pull waits for the next. */
internal class FakePlaylistsSubscription(
    line: AnswerLine? = null,
) : PlaylistsSubscription(PlaylistsNoHandle) {
    private val pulls = PullChannel<List<BridgePlaylistListRow>>(line)

    fun deliver(rows: List<BridgePlaylistListRow>) = pulls.deliver(rows)

    override suspend fun next(): List<BridgePlaylistListRow> = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The person's own playlists, which a test hands the app a list at a time: each pull waits for the next. */
internal class FakePlaylistAddTargetsSubscription(
    line: AnswerLine? = null,
) : PlaylistAddTargetsSubscription(PlaylistsNoHandle) {
    private val pulls = PullChannel<List<BridgePlaylistCard>>(line)

    fun deliver(cards: List<BridgePlaylistCard>) = pulls.deliver(cards)

    override suspend fun next(): List<BridgePlaylistCard> = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** Whether there is no playlist, which a test hands the app a value at a time: each pull waits for the next. */
internal class FakePlaylistsEmptySubscription(
    line: AnswerLine? = null,
) : PlaylistsEmptySubscription(PlaylistsNoHandle) {
    private val pulls = PullChannel<Boolean>(line)

    fun deliver(isEmpty: Boolean) = pulls.deliver(isEmpty)

    override suspend fun next(): Boolean = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** Whether the person can make a playlist, which a test hands the app a value at a time: each pull waits for the next. */
internal class FakeCanCreatePlaylistSubscription(
    line: AnswerLine? = null,
) : CanCreatePlaylistSubscription(PlaylistsNoHandle) {
    private val pulls = PullChannel<BridgeCanCreatePlaylist>(line)

    fun deliver(value: BridgeCanCreatePlaylist) = pulls.deliver(value)

    override suspend fun next(): BridgeCanCreatePlaylist = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
