package fm.bae.app

import fm.bae.app.data.LibraryHome
import fm.bae.app.session.AppScreen
import fm.bae.app.session.OpenFailureOffer
import org.junit.Assert.assertEquals
import org.junit.Test

/** These tests check which screen the app shows for each offer that core names after a failed open. */
class OpenFailedScreenTest {
    private val mac = LibraryHome.Computer("Ana’s Mac")

    @Test
    fun anUnfinishedRemovalLandsOnFinishingTheRemoval() {
        assertEquals(
            AppScreen.DeletionUnfinished("library", error = null),
            AppScreen.openFailed(
                "library",
                mac,
                OpenFailureOffer.FINISH_REMOVAL,
                DisplayError("Removing did not finish."),
                open = null,
            ),
        )
    }

    private val damaged = DisplayError("Something went wrong reading your library.", "damaged", offersRetry = false)

    @Test
    fun aFailureAResetLoadsAgainOffersTheResetInPlaceOfRetry() {
        assertEquals(
            AppScreen.ResetOffered("library", mac, ScreenFailure(FailedStep.LibraryOpen("library"), damaged)),
            AppScreen.openFailed("library", mac, OpenFailureOffer.RESET_FROM_CLOUD, damaged, open = null),
        )
    }

    /** When a damaged library has no storage, its failed open offers nothing, because a reset has no copy to load. */
    @Test
    fun aDamagedLibraryWithNoStorageOffersNoReset() {
        assertEquals(
            AppScreen.Failed(ScreenFailure(FailedStep.LibraryOpen("library"), damaged)),
            AppScreen.openFailed("library", mac, OpenFailureOffer.NOTHING, damaged, open = null),
        )
    }

    @Test
    fun anyOtherFailureIsShownAsItIs() {
        assertEquals(
            AppScreen.Failed(ScreenFailure(FailedStep.LibraryOpen("library"), DisplayError("Offline.", "offline"))),
            AppScreen.openFailed("library", mac, OpenFailureOffer.NOTHING, DisplayError("Offline.", "offline"), open = null),
        )
    }
}
