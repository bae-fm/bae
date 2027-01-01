package fm.bae.app.ui.settings

import android.app.Application
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeMessageArg
import uniffi.bae_bridge_shared.BridgeSyncCause
import java.time.Instant
import java.time.LocalDateTime
import java.time.ZoneId
import java.time.temporal.ChronoUnit

/** What the status says of a library that one of the person's computers keeps. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class SyncCauseTextTest {
    private val context: Context get() = ApplicationProvider.getApplicationContext()

    private fun at(
        day: Int,
        hour: Int,
    ) = LocalDateTime
        .of(2026, 12, day, hour, 14)
        .atZone(ZoneId.systemDefault())
        .toInstant()

    /** The cause core words by [key], about the computer that [argument] names. */
    private fun aboutTheComputer(
        key: String,
        argument: String = "computer",
    ) = BridgeSyncCause.Message(BridgeMessage(key, listOf(BridgeMessageArg(argument, COMPUTER))), countdown = null)

    private fun notReached(
        since: Int?,
        unsent: Boolean = false,
    ) = BridgeSyncCause.ComputerNotReached(COMPUTER, since?.let { at(it, hour = 14) }, unsent)

    /** What [cause] reads on the afternoon of December 31. */
    private fun shown(
        cause: BridgeSyncCause,
        now: Instant = at(31, hour = 16),
    ) = syncCauseText(context, cause, now).replace('\u202f', ' ')

    @Test
    fun aComputerLastReachedTodayShowsTheTime() =
        assertEquals("Ana’s Mac has not answered since 2:14 PM. $CHECK_IT", shown(notReached(since = 31)))

    @Test
    fun changesNotSentStayHere() =
        assertEquals(
            "Ana’s Mac has not answered since 2:14 PM. $CHECK_IT Your changes stay here until then.",
            shown(notReached(since = 31, unsent = true)),
        )

    @Test
    fun aComputerLastReachedOnAnotherDayShowsTheDay() =
        assertEquals("Ana’s Mac has not answered since Dec 30. $CHECK_IT", shown(notReached(since = 30)))

    @Test
    fun aDayOfAnotherYearShowsItsYear() =
        assertEquals(
            "Ana’s Mac has not answered since Dec 31, 2026. $CHECK_IT",
            shown(notReached(since = 31), now = at(31, hour = 16).plus(1, ChronoUnit.DAYS)),
        )

    @Test
    fun aComputerNeverReachedShowsNoTime() = assertEquals("Ana’s Mac does not answer. $CHECK_IT", shown(notReached(since = null)))

    @Test
    fun aTryThatFailedNamesTheComputer() =
        assertEquals(
            "Syncing with Ana’s Mac did not go through.",
            shown(aboutTheComputer("core.sync.cause.retrying", argument = "provider")),
        )

    @Test
    fun damagedDataNamesTheComputer() =
        assertEquals(
            "Some of the library’s data on Ana’s Mac is damaged and cannot be used.",
            shown(aboutTheComputer("core.sync.cause.data_damaged_on_computer")),
        )

    @Test
    fun aRefusedSharedCopySendsThePersonToTheComputer() =
        assertEquals(
            "Ana’s Mac cannot read the library’s shared copy. Open bae there to see what to do.",
            shown(aboutTheComputer("core.sync.cause.shared_copy_refused")),
        )

    @Test
    fun aMissingSharedCopySendsThePersonToTheComputer() =
        assertEquals(
            "Ana’s Mac cannot find the library’s shared copy. Open bae there to see what to do.",
            shown(aboutTheComputer("core.sync.cause.shared_copy_missing")),
        )

    @Test
    fun aFullComputerSaysWhatCannotUpload() =
        assertEquals(
            "Changes, new music and covers cannot upload until there is space on Ana’s Mac.",
            shown(aboutTheComputer("core.sync.cause.computer_full")),
        )
}

private const val COMPUTER = "Ana’s Mac"

/** What to check on the computer, and what this device does until it answers. */
private const val CHECK_IT =
    "Check that it is awake and that this library is open there in bae. Until it answers, this device plays what it has."
