package fm.bae.app.fakecore

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.channels.Channel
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
import uniffi.bae_bridge_playlists.PlaylistCountSubscription
import uniffi.bae_bridge_playlists.PlaylistsSubscription
import uniffi.bae_bridge_settings.AdminChangesSubscription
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
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeSyncStatusSnapshot
import uniffi.bae_bridge_sync.BridgeSyncing
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity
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
import uniffi.bae_bridge_sync.NoHandle as SyncNoHandle
import uniffi.bae_bridge_transfers.NoHandle as TransfersNoHandle

/** A stream nothing feeds, which holds nothing: each pull waits until it is cancelled. */
internal class FakeFastValueStream : FastValueStream(NoHandle) {
    private val cancelled = CompletableDeferred<Unit>()

    override suspend fun next(): List<BridgeFastValueChange> {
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
internal class FakeCastPickerListsNothingSubscription : CastPickerListsNothingSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<Boolean>()

    override suspend fun next(): Boolean = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** A cast receiver list nothing delivers: each pull waits until cancelled. */
internal class FakeCastReceiversSubscription : CastReceiversSubscription(PlaybackNoHandle) {
    private val receivers = Channel<List<BridgeListedCastReceiver>>(Channel.UNLIMITED)

    override suspend fun next(): List<BridgeListedCastReceiver> = receivers.receive()

    override suspend fun cancel() {
        receivers.close(BridgeException.Cancelled())
    }

    override fun close() {
        receivers.close(BridgeException.Cancelled())
    }
}

/** A sync status a test hands the app a value at a time: each pull waits for the next. */
internal class FakeSyncStatusSubscription : SyncStatusSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeSyncStatusSnapshot>()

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
internal class FakeSyncIndicatorSubscription : SyncIndicatorSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeSyncIndicator>()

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
internal class FakeSyncingSubscription : SyncingSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeSyncing>()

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
internal class FakeUploadingLineSubscription : UploadingLineSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeUploadQueueActivity?>()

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

/** The Pinning line, which a test hands the app a value at a time. */
internal class FakePinningLineSubscription : PinningLineSubscription(SyncNoHandle) {
    private val values = PullChannel<BridgeDownloadQueueActivity?>()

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
internal class FakeAdminChangesSubscription : AdminChangesSubscription(SettingsNoHandle) {
    private val values = PullChannel<BridgeAdminChanges>()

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
internal class FakeInvitesSubscription : InvitesSubscription(SettingsNoHandle) {
    private val values = PullChannel<List<BridgeInviteEntry>>()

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

/** The settings: a pull waits until a test delivers or the app cancels. */
internal class FakeConfigSubscription : ConfigSubscription(SettingsNoHandle) {
    private val values = PullChannel<BridgeConfig>()
    private var latest: BridgeConfig? = null

    fun deliver(config: BridgeConfig) {
        latest = config
        values.deliver(config)
    }

    /** Owe the settings as they stand with [write] applied, as core's live read does once a write changes them. */
    fun change(write: (BridgeConfig) -> BridgeConfig) {
        deliver(write(checkNotNull(latest) { "the settings were changed before they were first delivered" }))
    }

    override suspend fun next(): BridgeConfig = values.next()

    override suspend fun cancel() {
        values.cancel()
    }

    override fun close() {
        values.cancel()
    }
}

/** The recorded storage: a pull waits until a test delivers or the app cancels. */
internal class FakeRecordedStorageSubscription : RecordedStorageSubscription(SettingsNoHandle) {
    private val pulls = PullChannel<BridgeRecordedStorage>()

    fun deliver(recordedStorage: BridgeRecordedStorage) = pulls.deliver(recordedStorage)

    override suspend fun next(): BridgeRecordedStorage = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** Playback values a test hands the app a value at a time: each pull waits for the next. */
internal class FakePlaybackValuesSubscription : PlaybackValuesSubscription(PlaybackNoHandle) {
    private val values = PullChannel<BridgePlaybackValues>()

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
internal class FakePlaybackTimelineSubscription : PlaybackTimelineSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<BridgePlaybackTimeline>()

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
internal class FakeDeviceStorageSubscription : DeviceStorageSubscription(SettingsNoHandle) {
    private val pulls = PullChannel<BridgeDeviceStorage>()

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

/** A playlists read that delivers nothing: a page that only needs to open it, and never closes it, shows no playlists. */
internal class FakePlaylistsSubscription : PlaylistsSubscription(PlaylistsNoHandle) {
    private val events = Channel<List<BridgePlaylistListRow>>(Channel.UNLIMITED)

    override suspend fun next(): List<BridgePlaylistListRow> = events.receive()

    override suspend fun cancel() {
        events.close(BridgeException.Cancelled())
    }

    override fun close() {
        events.close(BridgeException.Cancelled())
    }
}

/** A read of the person's own playlists that delivers nothing, as [FakePlaylistsSubscription] does. */
internal class FakePlaylistAddTargetsSubscription : PlaylistAddTargetsSubscription(PlaylistsNoHandle) {
    private val events = Channel<List<BridgePlaylistCard>>(Channel.UNLIMITED)

    override suspend fun next(): List<BridgePlaylistCard> = events.receive()

    override suspend fun cancel() {
        events.close(BridgeException.Cancelled())
    }

    override fun close() {
        events.close(BridgeException.Cancelled())
    }
}

/** A count subscription whose caller supplies the count answers. */
internal class FakePlaylistCountSubscription(
    private val answers: Channel<ULong> = Channel(Channel.UNLIMITED),
) : PlaylistCountSubscription(PlaylistsNoHandle) {
    override suspend fun next(): ULong = answers.receive()

    override suspend fun cancel() {
        close()
    }

    override fun close() {
        answers.close(BridgeException.Cancelled())
    }
}

/** A read of whether the person can make a playlist that delivers nothing, as [FakePlaylistsSubscription] does. */
internal class FakeCanCreatePlaylistSubscription : CanCreatePlaylistSubscription(PlaylistsNoHandle) {
    private val events = Channel<BridgeCanCreatePlaylist>(Channel.UNLIMITED)

    override suspend fun next(): BridgeCanCreatePlaylist = events.receive()

    override suspend fun cancel() {
        events.close(BridgeException.Cancelled())
    }

    override fun close() {
        events.close(BridgeException.Cancelled())
    }
}
