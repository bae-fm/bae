package fm.bae.app.fakecore

import fm.bae.app.BAND_MEMBER
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeCataloguedSection
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeListedAlbum
import uniffi.bae_bridge_people.BridgeListedRows
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgePersonEdit
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PersonPagesTest {
    private val line = AnswerLine()

    @Test
    fun aBandAndComposerMergeIntoTheSmallerIdWithBothPagesSections() =
        runTest {
            val band = BrowseLibrary.personId(HARBOR_ARTIST)
            val composer = BrowseLibrary.personId(HARBOR_COMPOSER)
            val bandPage =
                PeopleLibrary.page(HARBOR_ARTIST).apply {
                    sections += PeopleLibrary.memberSection(BridgePersonSectionKind.Members, BAND_MEMBER)
                }
            val pages = PersonPages(line, mapOf(band to bandPage, composer to PeopleLibrary.page(HARBOR_COMPOSER)))
            pages.describe(composer, emptyList(), "A composer bio", emptyList())
            pages.seedTwoPictures(band)
            line.release()

            val preview = checkNotNull(pages.mergePreview(band, composer).next())
            val sections =
                listOf(
                    BridgeMergeSection(BridgePersonSectionKind.Albums, 3uL),
                    BridgeMergeSection(BridgePersonSectionKind.Works, 2uL),
                    BridgeMergeSection(BridgePersonSectionKind.Members, 1uL),
                )
            val picture = checkNotNull(preview.first.head.picture)
            assertEquals(picture, preview.merged.picture)
            assertEquals(sections, preview.merged.sections)

            val head = pages.openHead()
            head.setId(band)
            assertEquals(preview.first.head, head.next().second)
            val openListing = pages.listing(band)
            val openText = pages.shownText(band, "en")
            val openPictures = pages.pictures(band)
            openListing.next()
            assertEquals(null, openText.next().bio)
            val initialPictures = openPictures.next()

            pages.merge(band, composer, BridgeKeptName.THIS)

            val merged = checkNotNull(head.next().second)
            assertEquals(composer, merged.personId)
            assertEquals(HARBOR_ARTIST, merged.name)
            assertEquals(null, merged.alsoKnownAs)
            assertEquals(picture.copy(id = composer), merged.picture)
            assertEquals(
                sections,
                openListing.next().sections.map { BridgeMergeSection(it.kind, it.count) },
            )
            head.setId(composer)
            assertEquals(merged, head.next().second)
            assertEquals("A composer bio", openText.next().bio?.text)
            val edit = BridgePersonEdit(null, emptyMap(), listOf("New other name"), emptyList())
            val staleEdit = assertThrows(BridgeException.Diagnostic::class.java) { pages.edit(band, edit) }
            assertEquals(BridgeErrorCategory.ChangedMeanwhile, staleEdit.category)
            val oldMain = initialPictures.pictures.first().pictureId
            val staleRemove = assertThrows(BridgeException.Diagnostic::class.java) { pages.removePicture(band, oldMain) }
            assertEquals(BridgeErrorCategory.ChangedMeanwhile, staleRemove.category)

            pages.removePicture(composer, oldMain)
            assertEquals(1u, openPictures.next().count)
        }

    @Test
    fun aListReadRecordsItsOpeningAndReportedWindows() {
        val person = BrowseLibrary.personId(HARBOR_ARTIST)
        val page = PersonPageModel(BrowseLibrary.personHead(HARBOR_ARTIST), mutableListOf(albumSection("first")))
        val pages = PersonPages(line, mapOf(person to page))
        val albums = BridgeCataloguedSection.Albums

        val view = pages.openListingView(person, albums, BridgeRowsOnScreen(0uL, 1uL, keepsTopRow = false))
        view.setVisible(BridgeRowsOnScreen(1uL, 2uL, keepsTopRow = false))

        assertEquals(listOf(PersonPages.ListingWindow(person, albums, 0uL, 1uL)), pages.listingViews)
        assertEquals(listOf(PersonPages.ListingWindow(person, albums, 1uL, 2uL)), pages.visibleListings)
    }

    @Test
    fun mergingTwoSingleAlbumSectionsShowsBothAlbums() =
        runTest {
            val first = BrowseLibrary.personId(HARBOR_ARTIST)
            val second = BrowseLibrary.personId(HARBOR_COMPOSER)
            val pages =
                PersonPages(
                    line,
                    mapOf(
                        first to PersonPageModel(BrowseLibrary.personHead(HARBOR_ARTIST), mutableListOf(albumSection("first"))),
                        second to PersonPageModel(BrowseLibrary.personHead(HARBOR_COMPOSER), mutableListOf(albumSection("second"))),
                    ),
                )
            line.release()
            val view =
                pages.openListingView(first, BridgeCataloguedSection.Albums, BridgeRowsOnScreen(0uL, 1uL, keepsTopRow = false))
            val read = pages.listing(first)
            view.next()
            assertEquals(
                1uL,
                read
                    .next()
                    .sections
                    .single()
                    .shown,
            )

            pages.merge(first, second, BridgeKeptName.THIS)

            val section = read.next().sections.single()
            assertEquals(2uL, section.shown)
            assertEquals(false, section.showsSeeAll)
            val albums = view.next().rows as BridgeListedRows.Albums
            assertEquals(listOf("first", "second"), albums.rows.map { (it as BridgeListedAlbum.Held).album.album.id })
        }

    private fun albumSection(id: String) =
        PeopleLibrary.albumSection(
            BridgePersonSectionKind.Albums,
            listOf(BridgeAlbumAppearance(BridgeFixtures.album(id, id), false, null)),
        )
}
