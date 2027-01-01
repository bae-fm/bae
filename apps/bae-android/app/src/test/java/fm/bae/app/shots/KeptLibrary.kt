package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import fm.bae.app.data.LibraryHome
import fm.bae.app.ui.LocalNowMs
import uniffi.bae_bridge_shared.BridgeAwaitedOriginal
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeMessageArg
import uniffi.bae_bridge_shared.BridgeOriginalProblem
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.BridgeSyncCause
import uniffi.bae_bridge_shared.BridgeSyncFix
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncTone
import java.time.Instant
import java.time.LocalTime
import java.time.ZoneId

/** The library the boards draw that a computer, Ana’s Mac, keeps. */
internal object KeptLibrary {
    const val COMPUTER = "Ana’s Mac"

    val storage = BridgeStorageLocation.OwnComputer(COMPUTER)

    val home = LibraryHome.Computer(COMPUTER)

    /** Where a reset loads the library from. */
    val storedAt = BridgeStoredAt.Computer(COMPUTER)

    /** The file that a pin waits for, which Ana’s Mac does not find. */
    val missingOriginal = BridgeAwaitedOriginal("01 Harbor Lights.flac", BridgeOriginalProblem.MISSING, COMPUTER)

    /** 2:14 PM on the shots' day, when the boards say Ana’s Mac last answered. */
    private val lastAnswer: Instant =
        ZoneId.systemDefault().let { zone ->
            ShotClock.now
                .atZone(zone)
                .toLocalDate()
                .atTime(LocalTime.of(14, 14))
                .atZone(zone)
                .toInstant()
        }

    /** Sync while Ana’s Mac does not answer, when this device has nothing to send. */
    val noAnswer =
        BridgeMessage("core.sync.status.waiting_for_computer", listOf(BridgeMessageArg("computer", COMPUTER))).let { status ->
            BridgeSyncShown(
                status = status,
                shortStatus = status,
                tone = BridgeSyncTone.NEUTRAL,
                cause = BridgeSyncCause.ComputerNotReached(COMPUTER, since = lastAnswer, unsentChanges = false),
                fix = BridgeSyncFix.RetryNow,
                lastSynced = lastAnswer,
            )
        }

    /** [content] two hours after Ana’s Mac last answered. */
    @Composable
    fun TwoHoursUnanswered(content: @Composable () -> Unit) =
        CompositionLocalProvider(LocalNowMs provides { lastAnswer.plus(twoHoursAgo).toEpochMilli() }, content = content)
}
