package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import fm.bae.app.data.PersonRow
import fm.bae.app.ui.library.PersonOpens
import fm.bae.app.ui.library.PersonPageContent
import fm.bae.app.ui.library.PersonSectionShown
import org.junit.Test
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

    /** Scrolled 330 points: the Works heading stays at the top of the page. */
    @Test
    fun androidComponentPersonPageSectionHeadingHeld() =
        component("android.component.person-page.section-heading-held") {
            Page(
                height = 400,
                scrolled = 330,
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
    sections: List<PersonSectionShown> = emptyList(),
    scrolled: Int = 0,
) {
    val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
    val state = rememberLazyListState(0, offset)
    Covers {
        Box(modifier = Modifier.size(412.dp, height.dp)) {
            PersonPageContent(
                head = head,
                bio = rememberUpdatedState(previewPersonBio),
                links = rememberUpdatedState(previewPersonLinks),
                sections = sections,
                state = state,
                opens = PersonOpens(onAlbum = {}, onWork = {}, onPerson = {}),
                onSeeAll = {},
                onOpenLink = {},
            )
        }
    }
}
