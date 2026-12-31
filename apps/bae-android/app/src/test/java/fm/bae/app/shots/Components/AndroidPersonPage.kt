package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.data.PersonRow
import fm.bae.app.ui.library.AndroidPersonPage
import fm.bae.app.ui.library.PersonOpens
import fm.bae.app.ui.library.PersonSectionShown
import org.junit.Test
import uniffi.bae_bridge_people.BridgeListsNotice
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonSectionKind

/** The component shots of `AndroidPersonPage`, one for each row of its preview: the page in a 412-wide screen. */
class AndroidPersonPageShots : BaeBoardShot() {
    @Test
    fun androidComponentPersonPageAlbumsAndARole() =
        component("android.component.person-page.albums-and-a-role") {
            Page(
                height = 900,
                sections =
                    listOf(
                        previewPersonSection(
                            BridgePersonSectionKind.Albums,
                            "Albums",
                            previewPersonAlbums(listOf("Glass Weather" to 2003, "Winter Kitchen" to 1998)),
                        ),
                        previewPersonSection(
                            BridgePersonSectionKind.Albums,
                            "Piano",
                            previewPersonAlbums(listOf("Low Tide Hours" to 1992), line = "Mara Quill"),
                        ),
                    ),
            )
        }

    @Test
    fun androidComponentPersonPageOtherNames() =
        component("android.component.person-page.other-names") { Page(height = 520, head = previewPersonHead(listOf("J. Vale"))) }

    @Test
    fun androidComponentPersonPageDiscogsNotice() =
        component("android.component.person-page.discogs-notice") {
            Page(height = 520, discogsPage = Uri.parse("https://example.test/discogs/284731"))
        }

    @Test
    fun androidComponentPersonPageListsFetching() =
        component("android.component.person-page.lists-fetching") { Page(height = 520, notice = BridgeListsNotice.Fetching(share = 0.4)) }

    @Test
    fun androidComponentPersonPageListsUnreachable() =
        component("android.component.person-page.lists-unreachable") { Page(height = 520, notice = BridgeListsNotice.Unreachable) }

    @Test
    fun androidComponentPersonPageMembers() =
        component("android.component.person-page.members") {
            Page(
                height = 760,
                sections =
                    listOf(
                        previewPersonSection(
                            BridgePersonSectionKind.Members,
                            "Member of",
                            listOf(
                                previewPersonMember("Northlight String Quartet", "Piano", withPicture = true),
                                previewPersonMember("The Low Hours", "Voice and piano", withPicture = false),
                            ),
                            discogsPage = Uri.parse("https://example.test/discogs"),
                        ),
                    ),
            )
        }

    @Test
    fun androidComponentPersonPageALongSection() =
        component("android.component.person-page.a-long-section") {
            Page(
                height = 520,
                sections =
                    listOf(
                        previewPersonSection(
                            BridgePersonSectionKind.Albums,
                            "Albums",
                            previewPersonAlbums(listOf("Low Tide Hours" to 1992)),
                            count = 24,
                        ),
                    ),
            )
        }

    @Test
    fun androidComponentPersonPageNoPicture() =
        component("android.component.person-page.no-picture") { Page(height = 360, head = previewPersonHead(withPicture = false)) }

    /**
     * Scrolled 330 points in a 300-point view, which puts the Works heading's top 78 points above the view: the
     * heading stays at the top of the page.
     */
    @Test
    fun androidComponentPersonPageSectionHeadingHeld() =
        component("android.component.person-page.section-heading-held") {
            Page(
                height = 300,
                scrolledPastFirstSection = 78.dp,
                sections =
                    listOf(
                        previewPersonSection(
                            BridgePersonSectionKind.Works,
                            "Works",
                            previewPersonWorks("Glass Weather", "Weather Song", "Winter Song"),
                        ),
                    ),
            )
        }
}

@Composable
private fun Page(
    height: Int,
    head: BridgePersonHead = previewPersonHead(),
    discogsPage: Uri? = null,
    notice: BridgeListsNotice? = null,
    sections: List<PersonSectionShown> = emptyList(),
    scrolledPastFirstSection: Dp? = null,
) {
    val offset = with(LocalDensity.current) { (scrolledPastFirstSection ?: 0.dp).roundToPx() }
    // Scrolled from the first section's heading, the item after the header, so that the bio, which cuts itself to its
    // lines after its first layout, moves nothing below it.
    val state = rememberLazyListState(if (scrolledPastFirstSection == null) 0 else FIRST_SECTION_ITEM, offset)
    Covers {
        Box(modifier = Modifier.size(412.dp, height.dp)) {
            AndroidPersonPage(
                head = head,
                bio = rememberUpdatedState(previewPersonBio),
                discogsPage = rememberUpdatedState(discogsPage),
                links = rememberUpdatedState(previewPersonLinks),
                notice = rememberUpdatedState(notice),
                sections = sections,
                state = state,
                opens = PersonOpens(onAlbum = {}, onWork = {}, onPerson = {}, onLackedAlbum = {}, onLackedWork = {}),
                onSeeAll = {},
                onOpenLink = {},
                onOpenPictures = {},
                discogsDataNotice = shotWording.discogsDataNotice,
            )
        }
    }
}

/** The list's item of the first section's heading, after the header. */
private const val FIRST_SECTION_ITEM = 1
