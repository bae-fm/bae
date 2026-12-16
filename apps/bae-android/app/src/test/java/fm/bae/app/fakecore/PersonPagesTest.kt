package fm.bae.app.fakecore

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePersonSectionKind

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PersonPagesTest {
    private val line = AnswerLine()
    private val pages = PeopleLibrary.pages(line, bandMembers = true)

    @Test
    fun aBandAndComposerMergeIntoTheSmallerIdWithBothPagesSections() =
        runTest {
            val band = BrowseLibrary.personId(HARBOR_ARTIST)
            val composer = BrowseLibrary.personId(HARBOR_COMPOSER)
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
            pages.merge(band, composer, BridgeKeptName.THIS)

            val merged = checkNotNull(head.next().second)
            assertEquals(composer, merged.personId)
            assertEquals(HARBOR_ARTIST, merged.name)
            assertEquals(null, merged.alsoKnownAs)
            assertEquals(picture.copy(id = composer), merged.picture)
            assertEquals(
                sections,
                pages
                    .sections(band)
                    .next()
                    .sections
                    .map { BridgeMergeSection(it.kind, it.count) },
            )
            head.setId(composer)
            assertEquals(merged, head.next().second)
        }

    @Test
    fun aListReadRecordsItsOpeningAndReportedWindows() {
        val section = BridgePeopleList.PersonSection(BrowseLibrary.personId(HARBOR_ARTIST), BridgePersonSectionKind.Albums)

        val view = pages.openView(section, 0uL, 1uL)
        view.setVisible(1uL, 2uL)

        assertEquals(listOf(PersonPages.ListWindow(section, 0uL, 1uL)), pages.listViews)
        assertEquals(listOf(PersonPages.ListWindow(section, 1uL, 2uL)), pages.visibleWindows)
    }
}
