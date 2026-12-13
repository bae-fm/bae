package builds.shots

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The shots harness's selection of boards, which compiles only inside the app's tests. */
class ShotSelectionTest {
    @Test
    fun aPrefixEndingInADotPicksTheBoardOfItsOwnName() {
        assertTrue(isSelected("android.welcome", "android.welcome."))
    }

    @Test
    fun aPrefixEndingInADotPicksTheBoardsBelowIt() {
        assertTrue(isSelected("android.welcome.page", "android.welcome."))
    }

    @Test
    fun aPrefixEndingInADotLeavesABoardThatOnlySharesItsText() {
        assertFalse(isSelected("android.welcomer", "android.welcome."))
    }
}
