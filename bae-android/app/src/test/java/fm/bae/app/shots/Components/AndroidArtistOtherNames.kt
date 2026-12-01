package fm.bae.app.shots

import fm.bae.app.ui.library.AndroidArtistOtherNames
import org.junit.Test

/** The component shots of `AndroidArtistOtherNames`, one for each row of its preview. */
class AndroidArtistOtherNamesShots : BaeBoardShot() {
    @Test
    fun androidComponentArtistOtherNamesOneName() =
        component("android.component.artist-other-names.one-name") {
            InsideScreenEdges { AndroidArtistOtherNames(listOf("Cold Assassins")) }
        }

    @Test
    fun androidComponentArtistOtherNamesTwoNames() =
        component("android.component.artist-other-names.two-names") {
            InsideScreenEdges { AndroidArtistOtherNames(listOf("Cold Assassins", "The Cold Assassins Band")) }
        }
}
