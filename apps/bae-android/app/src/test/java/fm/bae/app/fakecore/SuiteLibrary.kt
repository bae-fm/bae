package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.FIRST_PART
import fm.bae.app.OTHER_SUITE_ALBUM
import fm.bae.app.PARTS_COMPOSER
import fm.bae.app.SECOND_PART
import fm.bae.app.SUITE
import fm.bae.app.creditLineNamed
import fm.bae.app.shots.releaseDetails
import fm.bae.app.suiteTrack
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge_albums.BridgeCreditsSection
import uniffi.bae_bridge_albums.BridgeDetailsWork
import uniffi.bae_bridge_albums.BridgeWorksHeading
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_shared.BridgeWorkPage

/**
 * The library of the details and works tests as a fake core answers for it: one album of six tracks, whose Details
 * list a suite and its two parts, and the suite's page, which lists both parts and the album that performs them.
 */
internal object SuiteLibrary {
    const val ALBUM_ID = "album-suite-revisited"
    private const val RELEASE_ID = "rel-album-suite-revisited"
    private const val SUITE_ID = "work-suite"
    private const val FIRST_PART_ID = "work-suite-dawn"
    private const val SECOND_PART_ID = "work-suite-dusk"
    private const val TRACKS = 6

    private fun summary(
        id: String,
        title: String,
    ) = BridgeFixtures.workSummary(id, title).copy(composerNames = PARTS_COMPOSER)

    /** A work row of the album's Details whose tap opens the suite's page, [SUITE_ID]. */
    private fun detailsWork(
        id: String,
        title: String,
        depth: UInt,
    ) = BridgeDetailsWork(workId = id, title = title, depth = depth, page = BridgeWorkPage.Held(SUITE_ID), composers = null, tracks = null)

    fun handle(line: AnswerLine): FakeAppHandle {
        val album = BridgeFixtures.album(ALBUM_ID, OTHER_SUITE_ALBUM).copy(artistLine = creditLineNamed("The Lamp Menders"))
        val tracks = (1..TRACKS).map { PreviewData.track("suite-track-$it", suiteTrack(OTHER_SUITE_ALBUM, it), it) }
        val details =
            releaseDetails().copy(
                albumId = ALBUM_ID,
                title = OTHER_SUITE_ALBUM,
                creditSections =
                    listOf(
                        BridgeCreditsSection.Works(
                            BridgeWorksHeading.WORKS,
                            listOf(
                                detailsWork(SUITE_ID, SUITE, 0u),
                                detailsWork(FIRST_PART_ID, FIRST_PART, 1u),
                                detailsWork(SECOND_PART_ID, SECOND_PART, 1u),
                            ),
                        ),
                    ),
            )
        val model =
            AlbumPageModel(
                album,
                listOf(
                    ModelRelease(BridgeFixtures.release(RELEASE_ID, ALBUM_ID), listOf(PreviewData.trackGroup(tracks)), details = details),
                ),
            )
        return FakeCoreState.withStartValues(
            FakeAppHandle(
                line,
                albumList = FakeAlbumList(listOf(album), line = line),
                albumModels = mapOf(ALBUM_ID to model),
                workHeads = mapOf(SUITE_ID to summary(SUITE_ID, SUITE)),
                workParts = mapOf(SUITE_ID to listOf(summary(FIRST_PART_ID, FIRST_PART), summary(SECOND_PART_ID, SECOND_PART))),
                workReleases = mapOf(SUITE_ID to listOf(BridgeFixtures.workRelease(RELEASE_ID, ALBUM_ID, OTHER_SUITE_ALBUM))),
                workTracks = mapOf(SUITE_ID to emptyList()),
                workSections = mapOf(SUITE_ID to BridgeWorkSections(childWorkCount = 2uL, releaseCount = 1uL, trackCount = 0uL)),
            ),
        )
    }
}
