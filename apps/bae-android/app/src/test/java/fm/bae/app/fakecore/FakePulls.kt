package fm.bae.app.fakecore

import kotlinx.coroutines.channels.Channel
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSections
import uniffi.bae_bridge_people.BridgePersonShownText
import uniffi.bae_bridge_people.BridgePersonSourceMenus
import uniffi.bae_bridge_people.BridgePersonSourcePictures
import uniffi.bae_bridge_people.CatalogArtistSearchSubscription
import uniffi.bae_bridge_people.MergePreviewSubscription
import uniffi.bae_bridge_people.PersonPictureSubscription
import uniffi.bae_bridge_people.PersonPicturesSubscription
import uniffi.bae_bridge_people.PersonSectionsSubscription
import uniffi.bae_bridge_people.PersonShownTextSubscription
import uniffi.bae_bridge_people.PersonSourceMenusSubscription
import uniffi.bae_bridge_people.PersonSourcePicturesSubscription
import uniffi.bae_bridge_people.SourcePictureKeptSubscription
import uniffi.bae_bridge_playback.BridgeMediaControlPlayback
import uniffi.bae_bridge_playback.BridgePreviewState
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueStatus
import uniffi.bae_bridge_playback.MediaControlSubscription
import uniffi.bae_bridge_playback.PreviewSubscription
import uniffi.bae_bridge_playback.QueueStatusSubscription
import uniffi.bae_bridge_playback.SessionUpNextSubscription
import uniffi.bae_bridge_playback.UpNextSubscription
import uniffi.bae_bridge_settings.AddDeviceStatusSubscription
import uniffi.bae_bridge_settings.BridgeAddDeviceStatus
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeMembersView
import uniffi.bae_bridge_settings.BridgeMembership
import uniffi.bae_bridge_settings.LibraryNameSubscription
import uniffi.bae_bridge_settings.MemberSubscription
import uniffi.bae_bridge_settings.MembersSubscription
import uniffi.bae_bridge_settings.MembersViewSubscription
import uniffi.bae_bridge_settings.OpenInviteSubscription
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_sync.UnmeteredOnlySubscription
import uniffi.bae_bridge_sync.UploadsPausedSubscription
import uniffi.bae_bridge_transfers.BridgeDownloadCounts
import uniffi.bae_bridge_transfers.DownloadCountsSubscription
import uniffi.bae_bridge_people.NoHandle as PeopleNoHandle
import uniffi.bae_bridge_playback.NoHandle as PlaybackNoHandle
import uniffi.bae_bridge_settings.NoHandle as SettingsNoHandle
import uniffi.bae_bridge_sync.NoHandle as SyncNoHandle
import uniffi.bae_bridge_transfers.NoHandle as TransfersNoHandle

/**
 * What a test hands a pulled subscription in place of core: each value or
 * failure answers the next pull, and cancelling answers a waiting pull that
 * it was cancelled. Over a fake core ([line]), a pull that has its value then
 * waits until the test hands the answer on, in the place of the read's first
 * pull.
 */
internal class PullChannel<V>(
    private val line: AnswerLine? = AnswerLine.ofTheRunningApp,
) {
    private var read: Long? = null
    private val answers = Channel<Result<V>>(Channel.UNLIMITED)

    var cancelled = false
        private set

    fun deliver(value: V) {
        answers.trySend(Result.success(value))
    }

    fun fail(error: BridgeException) {
        answers.trySend(Result.failure(error))
    }

    suspend fun next(): V {
        val number = line?.let { read ?: it.numberRead().also { number -> read = number } }
        val answer = answers.receive()
        if (line != null && number != null) line.owedByRead(number)
        return answer.getOrThrow()
    }

    /** The first value delivered that no pull took, or null when pulls took every value. */
    fun untaken(): V? = answers.tryReceive().getOrNull()?.getOrNull()

    fun cancel() {
        cancelled = true
        answers.close(BridgeException.Cancelled())
    }
}

/**
 * Hands a value on only when it differs from the one last handed on, as core's live queries do. A helper made with
 * [alreadyOwed] starts from that value, and one made without it hands on the first value it gets.
 */
internal class OweOnChange<V>(
    private val deliver: (V) -> Unit,
) {
    private var last: V? = null
    private var owedOnce = false

    constructor(alreadyOwed: V, deliver: (V) -> Unit) : this(deliver) {
        last = alreadyOwed
        owedOnce = true
    }

    /** Hand [value] on, unless it is the one last handed on. */
    fun owe(value: V) {
        if (owedOnce && value == last) return
        oweAlways(value)
    }

    /** Hand [value] on whether or not it is the one last handed on, as when a read is pointed at a new id. */
    fun oweAlways(value: V) {
        last = value
        owedOnce = true
        deliver(value)
    }
}

/** The library's name a test hands the app. */
internal class FakeLibraryNameSubscription : LibraryNameSubscription(SettingsNoHandle) {
    val pulls = PullChannel<String>()

    override suspend fun next(): String = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** A person page's sections a test hands the app. */
internal class FakePersonSectionsSubscription : PersonSectionsSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgePersonSections>()

    override suspend fun next(): BridgePersonSections = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The pictures kept for a person, which a test hands the app. */
internal class FakePersonPicturesSubscription : PersonPicturesSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgePersonPictures>()

    override suspend fun next(): BridgePersonPictures = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** One picture kept for a person, which a test hands the app. */
internal class FakePersonPictureSubscription : PersonPictureSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgePersonPicture?>()

    override suspend fun next(): BridgePersonPicture? = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The bio and links a person's page shows, which a test hands the app. */
internal class FakePersonShownTextSubscription : PersonShownTextSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgePersonShownText>()

    override suspend fun next(): BridgePersonShownText = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The source menus of a person's editor, which a test hands the app. */
internal class FakePersonSourceMenusSubscription : PersonSourceMenusSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgePersonSourceMenus>()

    override suspend fun next(): BridgePersonSourceMenus = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The pictures the sources of a person show, which a test hands the app. */
internal class FakePersonSourcePicturesSubscription : PersonSourcePicturesSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgePersonSourcePictures>()

    override suspend fun next(): BridgePersonSourcePictures = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** Where a search of a catalog's artists stands, which a test hands the app. */
internal class FakeCatalogArtistSearchSubscription : CatalogArtistSearchSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgeCatalogSearchState>()

    override suspend fun next(): BridgeCatalogSearchState = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** What merging two people shows, which a test hands the app. */
internal class FakeMergePreviewSubscription : MergePreviewSubscription(PeopleNoHandle) {
    val pulls = PullChannel<BridgeMergePreview?>()

    override suspend fun next(): BridgeMergePreview? = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The library's people a test hands the app. */
internal class FakePeopleSubscription : MembersViewSubscription(SettingsNoHandle) {
    val pulls = PullChannel<BridgeMembersView>()

    override suspend fun next(): BridgeMembersView = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The library's members a test hands the app: a pull waits until a test delivers or the app cancels. */
internal class FakeMembersSubscription : MembersSubscription(SettingsNoHandle) {
    val pulls = PullChannel<BridgeMembership>()

    override suspend fun next(): BridgeMembership = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** One person's page a test hands the app: the person, or null once they have left the library. */
internal class FakePersonSubscription : MemberSubscription(SettingsNoHandle) {
    val pulls = PullChannel<BridgeLibraryMember?>()

    override suspend fun next(): BridgeLibraryMember? = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** One open invite, or none, as a test hands it to the app. */
internal class FakeOpenInviteSubscription : OpenInviteSubscription(SettingsNoHandle) {
    val pulls = PullChannel<BridgeInvite?>()

    override suspend fun next(): BridgeInvite? = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The pairing statuses a test hands the app. */
internal class FakeAddDeviceStatusSubscription : AddDeviceStatusSubscription(SettingsNoHandle) {
    val pulls = PullChannel<BridgeAddDeviceStatus>()

    override suspend fun next(): BridgeAddDeviceStatus = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** A queue status a test hands the app a value at a time: each pull waits for the next. */
internal class FakeQueueStatusSubscription : QueueStatusSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<BridgeQueueStatus>()

    /** Answer the next pull with [value]. */
    fun deliver(value: BridgeQueueStatus) = pulls.deliver(value)

    override suspend fun next(): BridgeQueueStatus = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** What the media controls show, which nothing delivers: each pull waits until cancelled. */
internal class FakeMediaControlSubscription : MediaControlSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<BridgeMediaControlPlayback>()

    override suspend fun next(): BridgeMediaControlPlayback = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** What the preview player holds, which nothing delivers: each pull waits until cancelled. */
internal class FakePreviewSubscription : PreviewSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<BridgePreviewState>()

    override suspend fun next(): BridgePreviewState = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** An Up Next list a test hands the app a value at a time: each pull waits for the next. */
internal class FakeUpNextSubscription : UpNextSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<List<BridgeQueueEntry>>()

    /** Answer the next pull with [value]. */
    fun deliver(value: List<BridgeQueueEntry>) = pulls.deliver(value)

    override suspend fun next(): List<BridgeQueueEntry> = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** A session up-next list a test hands the app a value at a time: each pull waits for the next. */
internal class FakeSessionUpNextSubscription : SessionUpNextSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<List<BridgeQueueEntry>>()

    /** Answer the next pull with [value]. */
    fun deliver(value: List<BridgeQueueEntry>) = pulls.deliver(value)

    override suspend fun next(): List<BridgeQueueEntry> = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The download counts: a pull waits until a test delivers or the app cancels. */
internal class FakeDownloadCountsSubscription : DownloadCountsSubscription(TransfersNoHandle) {
    val pulls = PullChannel<BridgeDownloadCounts>()

    override suspend fun next(): BridgeDownloadCounts = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** Whether files move only on unmetered networks: a pull waits until a test delivers or the app cancels. */
internal class FakeUnmeteredOnlySubscription : UnmeteredOnlySubscription(SyncNoHandle) {
    val pulls = PullChannel<Boolean>()

    override suspend fun next(): Boolean = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** Whether uploads are paused, which nothing delivers: each pull waits until cancelled. */
internal class FakeUploadsPausedSubscription : UploadsPausedSubscription(SyncNoHandle) {
    private val pulls = PullChannel<Boolean>()

    override suspend fun next(): Boolean = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** Whether the library keeps a copy of a source picture, which a test hands the app. */
internal class FakeSourcePictureKeptSubscription : SourcePictureKeptSubscription(PeopleNoHandle) {
    val pulls = PullChannel<Boolean>()

    override suspend fun next(): Boolean = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
