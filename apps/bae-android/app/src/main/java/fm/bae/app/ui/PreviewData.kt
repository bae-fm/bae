package fm.bae.app.ui

import fm.bae.app.creditLineNamed
import fm.bae.app.data.DownloadStore
import fm.bae.app.playback.SidePausePrompt
import fm.bae.fastvalues.LatestStream
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleasePlayability
import uniffi.bae_bridge_albums.BridgeTrack
import uniffi.bae_bridge_albums.BridgeTrackGroup
import uniffi.bae_bridge_playback.BridgeSidePausePrompt
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeFormerDevice
import uniffi.bae_bridge_settings.BridgeHistorySharing
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeProfile
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeCountLabel
import uniffi.bae_bridge_shared.BridgeCountdown
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeEditionLabel
import uniffi.bae_bridge_shared.BridgeFactTerm
import uniffi.bae_bridge_shared.BridgeFormerDeviceState
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeSideHeading
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeTermLabel
import uniffi.bae_bridge_shared.BridgeTrackRating
import uniffi.bae_bridge_shared.BridgeWorkSummary
import uniffi.bae_bridge_transfers.BridgeDownloadCounts
import uniffi.bae_bridge_transfers.BridgeDownloadKind
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgeDownloadState
import uniffi.bae_bridge_transfers.BridgeDownloadTransferProgress
import uniffi.bae_bridge_transfers.BridgeQueuedRelease
import java.time.Instant

/**
 * `Bridge*` fixtures for the screenshot scenes and the tests, in the main source
 * set so they need no native library or `AppHandle`. Names are generic placeholders, never real
 * artists, albums or tracks.
 */
object PreviewData {
    // Sample track length (3:34) and the same value as a clock, built here
    // rather than through `bridgeClock` because a shot cannot
    // call the native bridge.
    private const val TRACK_DURATION_MS = 214_000uL

    /** [durationMs] as a clock of minutes and seconds, as the bridge words a track under an hour. */
    fun durationClock(durationMs: ULong): BridgeDurationClock {
        val seconds = durationMs / MILLIS_PER_SECOND
        return BridgeDurationClock(
            negative = false,
            hours = null,
            minutes = (seconds / SECONDS_PER_MINUTE).toUInt(),
            seconds = (seconds % SECONDS_PER_MINUTE).toUInt(),
        )
    }

    private const val MILLIS_PER_SECOND = 1_000uL
    private const val SECONDS_PER_MINUTE = 60uL

    fun imageRef(id: String = "img-1"): BridgeImageRef =
        BridgeImageRef(
            id = id,
            version = "1",
            imageType = BridgeLibraryImageType.COVER,
        )

    fun album(
        id: String = "alb-1",
        title: String = "Album Title",
        year: Int? = 2020,
        cover: BridgeImageRef? = imageRef(),
        artistNames: String = "Artist Name",
    ): BridgeAlbum =
        BridgeAlbum(
            id = id,
            title = title,
            year = year,
            isCompilation = false,
            artistLine = creditLineNamed(artistNames),
            primaryReleaseId = "rel-$id",
            cover = cover,
        )

    fun track(
        id: String = "trk-1",
        title: String = "Track Title",
        number: Int = 1,
    ): BridgeTrack =
        BridgeTrack(
            id = id,
            title = title,
            durationClock = durationClock(TRACK_DURATION_MS),
            displayArtist = null,
            positionText = number.toString(),
            rating = BridgeTrackRating.Stars(mine = null),
            current = null,
        )

    fun trackGroup(
        tracks: List<BridgeTrack> = listOf(track("trk-1", "Track Title", 1), track("trk-2", "Another Track", 2)),
    ): BridgeTrackGroup =
        BridgeTrackGroup(
            heading = null,
            tracks = tracks,
            totalDuration = null,
            // When a group has more than eight tracks, core starts a second column after half of them, rounded up.
            secondColumnStart = if (tracks.size > 8) ((tracks.size + 1) / 2).toUInt() else null,
        )

    fun release(
        id: String = "rel-alb-1",
        albumId: String = "alb-1",
        cover: BridgeImageRef? = imageRef(),
    ): BridgeRelease =
        BridgeRelease(
            id = id,
            albumId = albumId,
            name = BridgeReleaseName.Named("Release"),
            editionTerms =
                listOf(
                    BridgeFactTerm.Labels(
                        listOf(BridgeEditionLabel(name = "Label A", catalogNumbers = listOf("AB 100"))),
                    ),
                    BridgeFactTerm.Worded(BridgeTermLabel.Localized("core.pressing.country.us")),
                ),
            // What core words for a vinyl record, written out because a shot
            // cannot call the bridge.
            mediaTerms = listOf(BridgeFactTerm.Worded(BridgeTermLabel.Localized("core.pressing.medium.vinyl"))),
            pressingDetails = emptyList(),
            galleryItemCount = 0u,
            playability = BridgeReleasePlayability.Playable,
            offersPlayback = true,
            totalDuration = null,
            cover = cover,
            discogsPage = null,
        )

    fun workSummary(
        workId: String = "work-1",
        title: String = "Work Title",
    ): BridgeWorkSummary =
        BridgeWorkSummary(
            workId = workId,
            title = title,
            composerNames = "Composer Name",
            representativeCover = null,
        )

    fun downloadOp(
        releaseId: String = "rel-1",
        state: BridgeDownloadState = BridgeDownloadState.Queued,
        title: String? = "Album Title",
        fileCount: ULong = 10UL,
        totalSize: ULong = 300_000_000UL,
    ): BridgeDownloadOp =
        BridgeDownloadOp(
            releaseId = releaseId,
            kind = BridgeDownloadKind.PIN,
            fileCount = fileCount,
            totalSize = totalSize,
            release = title?.let { BridgeQueuedRelease(title = it) },
            createdAt = 0,
            state = state,
        )

    /** A pin that downloads and one that is queued. */
    private fun downloadCounts(): BridgeDownloadCounts =
        BridgeDownloadCounts(
            pinSummary =
                listOf(
                    BridgeCountLabel(key = "core.queue.pinning", count = 1uL),
                    BridgeCountLabel(key = "core.queue.queued_to_pin", count = 1uL),
                ),
            hasEntries = true,
            hasFailures = false,
            wait = null,
            paused = false,
        )

    fun library(
        id: String = "lib-1",
        name: String = "Library Name",
        isActive: Boolean = true,
    ): BridgeLibrary =
        BridgeLibrary(
            id = id,
            name = name,
            path = "/tmp/$id",
            state = BridgeLibraryState.Openable(BridgeStorageLocation.S3("music", "us-east-1", null, null)),
            isActive = isActive,
            offersOpen = true,
        )

    /** A download store holding [counts], with [downloadingReleaseId]'s download at [transfer]. */
    fun downloadStore(
        counts: BridgeDownloadCounts = downloadCounts(),
        downloadingReleaseId: String = "rel-1",
        transfer: BridgeDownloadTransferProgress = downloadTransferProgress(),
    ): DownloadStore =
        DownloadStore(
            counts,
            initialUnmeteredOnly = false,
            releaseProgress = LatestStream.downloads(mapOf(downloadingReleaseId to transfer)),
        )

    fun downloadTransferProgress(
        bytesDone: ULong = 120_000_000uL,
        bytesTotal: ULong = 300_000_000uL,
        fraction: Double = 0.4,
    ): BridgeDownloadTransferProgress =
        BridgeDownloadTransferProgress(
            bytesDone = bytesDone,
            bytesTotal = bytesTotal,
            fraction = fraction,
            throughputBps = 4_800_000uL,
        )

    /** The prompt after side A of a record ends, with the keys the bridge gives a side, counting down to [until]
     *  when it is set. */
    fun sidePausePrompt(until: Instant? = null): SidePausePrompt =
        SidePausePrompt(
            prompt =
                BridgeSidePausePrompt(
                    id = "prompt-1",
                    ended = BridgeSideHeading.Sided(sideLetter = "A"),
                    countdown =
                        until?.let { BridgeCountdown(key = "core.playback.pause.side_ended.countdown", until = it) },
                ),
            titleKey = "core.playback.pause.side_ended.title",
            keepPausingKey = "core.playback.pause.side_ended.keep_pausing",
        )

    /** The prompt after disc 2 of a CD box ends, with the keys the bridge gives a disc, counting down to [until]
     *  when it is set. */
    fun discPausePrompt(until: Instant? = null): SidePausePrompt =
        SidePausePrompt(
            prompt =
                BridgeSidePausePrompt(
                    id = "prompt-2",
                    ended = BridgeSideHeading.Disc(disc = 2u),
                    countdown =
                        until?.let { BridgeCountdown(key = "core.playback.pause.disc_ended.countdown", until = it) },
                ),
            titleKey = "core.playback.pause.disc_ended.title",
            keepPausingKey = "core.playback.pause.disc_ended.keep_pausing",
        )

    fun member(
        id: String = "00000000-0000-4000-8000-000000000001",
        role: BridgeMemberRole = BridgeMemberRole.ADMIN,
        isSelf: Boolean = true,
    ): BridgeMember =
        BridgeMember(
            id = id,
            role = role,
            access = BridgeMemberAccess.S3AccessKey(accessKeyId = "AKIAPREVIEWKEY"),
            isSelf = isSelf,
            canRemove = !isSelf,
            keepingComputer = null,
            roleChange = null,
            activeDevices =
                listOf(
                    BridgeActiveDevice(
                        id = 1uL,
                        name = "Phone",
                        isSelf = isSelf,
                        keepsLibrary = false,
                        canRemove = !isSelf,
                    ),
                    BridgeActiveDevice(
                        id = 2uL,
                        name = "Laptop",
                        isSelf = false,
                        keepsLibrary = false,
                        canRemove = true,
                    ),
                ),
            formerDevices =
                listOf(
                    BridgeFormerDevice(id = 3uL, name = "Old Phone", state = BridgeFormerDeviceState.REPLACED),
                    BridgeFormerDevice(id = 4uL, name = "Tablet", state = BridgeFormerDeviceState.REMOVED),
                ),
            activeDeviceCount = 2u,
            formerDeviceCount = 2u,
        )

    fun person(member: BridgeMember = member()): BridgeLibraryMember =
        BridgeLibraryMember(
            profile =
                BridgeProfile(
                    id = member.id,
                    name = "Person Name",
                    initials = "PN",
                    historySharing = BridgeHistorySharing.PRIVATE,
                    avatarVersion = null,
                ),
            membership = member,
        )
}
