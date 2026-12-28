package fm.bae.app.shots

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.library.KeptPictureGrid
import fm.bae.app.ui.library.SourceSections
import org.junit.Test
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSourcePictures

/** The component shots of `AndroidPictureSections`, one for each row of its preview: the kept pictures, then each source's. */
class AndroidPictureSectionsShots : BaeBoardShot() {
    @Test
    fun androidComponentPictureSectionsKeptAndTwoSources() =
        component("android.component.picture-sections.kept-and-two-sources") { Sections(previewKeptPictures(2), previewPictureSources()) }

    @Test
    fun androidComponentPictureSectionsFetching() =
        component("android.component.picture-sections.fetching") { Sections(previewKeptPictures(2), previewFetchingPictures()) }

    @Test
    fun androidComponentPictureSectionsWaitingOnMusicbrainz() =
        component("android.component.picture-sections.waiting-on-musicbrainz") {
            Sections(previewKeptPictures(2), previewFetchingPictures(musicBrainzBusy = true))
        }

    @Test
    fun androidComponentPictureSectionsOffline() =
        component("android.component.picture-sections.offline") { Sections(previewKeptPictures(2), previewUnreachablePictures()) }
}

@Composable
private fun Sections(
    kept: BridgePersonPictures,
    sources: BridgePersonSourcePictures,
) = Portraits {
    Column(modifier = Modifier.width(412.dp)) {
        KeptPictureGrid(pictures = rememberUpdatedState(kept), onOpen = {})
        SourceSections(sources, onOpen = { _, _, _ -> }, discogsDataNotice = shotWording.discogsDataNotice)
    }
}
