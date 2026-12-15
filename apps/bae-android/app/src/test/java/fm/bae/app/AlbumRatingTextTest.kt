package fm.bae.app

import android.content.Context
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeHearter
import uniffi.bae_bridge_albums.BridgeRater
import uniffi.bae_bridge_shared.BridgeStars

/** These tests check how the album page names who rated or hearted an album and which rating a tap on a star sets. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class AlbumRatingTextTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    @Test
    fun theLineNamesThisPersonFirstThenEachOtherByNameAndStars() {
        val raters = listOf(BridgeRater.You, BridgeRater.Member("Ana", BridgeStars.FIVE))

        assertEquals("You · Ana rated it 5", context.ratersText(raters))
    }

    @Test
    fun tappingTheStarsThePersonGaveClearsTheRating() {
        val rating = BridgeAlbumRating.Stars(mine = BridgeStars.FOUR, raters = listOf(BridgeRater.You))

        assertEquals(BridgeStars.TWO, rating.starsAfterTapping(BridgeStars.TWO))
        assertNull(rating.starsAfterTapping(BridgeStars.FOUR))
    }

    @Test
    fun theHeartLineNamesThisPersonFirstThenEachOtherByName() {
        val hearters = listOf(BridgeHearter.You, BridgeHearter.Member("Ana"))

        assertEquals("You · Ana hearted it", context.heartersText(hearters))
    }
}
