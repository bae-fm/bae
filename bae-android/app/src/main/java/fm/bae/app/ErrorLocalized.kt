package fm.bae.app

import android.content.Context
import android.icu.text.ListFormatter
import android.icu.text.MeasureFormat
import android.icu.util.Measure
import android.icu.util.MeasureUnit
import androidx.compose.runtime.staticCompositionLocalOf
import kotlinx.coroutines.CancellationException
import uniffi.bae_bridge.BridgePlaybackErrorReason
import uniffi.bae_bridge.BridgeSyncRetryOutcome
import uniffi.bae_bridge.bridgePlaybackErrorReasonLine
import uniffi.bae_bridge.bridgeSyncRetryOutcomeKey
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.bridgeErrorLineKey
import uniffi.bae_bridge_shared.bridgeErrorRetryCanHelp
import uniffi.bae_bridge_shared.bridgeErrorShownDetail
import uniffi.bae_bridge_shared.bridgePlayOutcomeKey
import java.text.DateFormat
import java.util.Date
import java.util.Locale

// Renders bae's typed error events for the current locale. The locale never
// crosses the bridge: core emits the typed reason plus a stable `core.*` catalog
// key; this resolves the localized line. The opaque diagnostic `detail` (the
// Rust error chain) is never translated: it rides beside the line in a
// [DisplayError], which offers it behind a details disclosure with a copy
// action. Mirrors macOS's `BridgeError+Localized` / iOS's `DisplayError`.
//
// `BridgeException` is uniffi's Kotlin name for the bridge `BridgeError`.

/**
 * The localized, user-facing line for a typed [BridgeException], or null when it
 * has none to show — core's answer, not this app's. A cancellation is the user's
 * own doing and says nothing back to them.
 *
 * Null, never "": an empty string is not "nothing", it is a blank line.
 */
fun Context.localizedLine(error: BridgeException): String? = localizedError(error)?.line

private data class LocalizedError(
    val line: String,
    val refusingReceiver: String? = null,
)

private fun Context.localizedError(error: BridgeException): LocalizedError? {
    val key = bridgeErrorLineKey(error) ?: return null

    return when (val category = (error as? BridgeException.Diagnostic)?.category) {
        is BridgeErrorCategory.MetadataTrackCount -> {
            LocalizedError(
                coreString(
                    key,
                    mapOf(
                        "folder_tracks" to category.folderTracks.toLong(),
                        "release_tracks" to category.releaseTracks.toLong(),
                    ),
                ),
            )
        }

        is BridgeErrorCategory.TiedMediums -> {
            val headings = category.sides.map { it.text(this) }
            val listed = ListFormatter.getInstance(currentLocale()).format(headings)
            LocalizedError(coreString(key, mapOf("headings" to listed)))
        }

        is BridgeErrorCategory.AirPlayBackOff -> {
            LocalizedError(
                coreString(
                    key,
                    mapOf(
                        "receiver" to category.receiver,
                        "duration" to waitText(category.seconds.toLong(), currentLocale()),
                    ),
                ),
                refusingReceiver = category.receiver,
            )
        }

        is BridgeErrorCategory.PersonLookupFailed -> {
            LocalizedError(coreString(key, mapOf("person" to category.person)))
        }

        else -> {
            localizedRefusal(key, category) ?: LocalizedError(coreString(key))
        }
    }
}

private fun Context.localizedRefusal(
    key: String,
    category: BridgeErrorCategory?,
): LocalizedError? {
    val receiver =
        when (category) {
            is BridgeErrorCategory.AirPlayPairingFailed -> category.receiver
            is BridgeErrorCategory.AirPlayLockedOut -> category.receiver
            is BridgeErrorCategory.AirPlayBusy -> category.receiver
            is BridgeErrorCategory.AirPlayNotPairing -> category.receiver
            is BridgeErrorCategory.AirPlayFull -> category.receiver
            is BridgeErrorCategory.AirPlayUnreachable -> category.receiver
            is BridgeErrorCategory.AirPlayHomeOnly -> category.receiver
            is BridgeErrorCategory.AirPlayAdminsOnly -> category.receiver
            is BridgeErrorCategory.AirPlayOwnerOnly -> category.receiver
            else -> return null
        }
    return LocalizedError(
        coreString(key, mapOf("receiver" to receiver)),
        refusingReceiver = receiver,
    )
}

private const val SECONDS_PER_MINUTE = 60L
private const val SECONDS_PER_HOUR = 3600L

/**
 * A wait of [seconds] as a length of time in [locale]: hours, minutes and
 * seconds, each named in full ("1 hour, 2 minutes"), or "0 seconds" for none.
 */
@Suppress("SpreadOperator") // MeasureFormat takes its measures as varargs; there are at most three.
fun waitText(
    seconds: Long,
    locale: Locale,
): String {
    val parts =
        listOf(
            Measure(seconds / SECONDS_PER_HOUR, MeasureUnit.HOUR),
            Measure(seconds % SECONDS_PER_HOUR / SECONDS_PER_MINUTE, MeasureUnit.MINUTE),
            Measure(seconds % SECONDS_PER_MINUTE, MeasureUnit.SECOND),
        ).filter { it.number.toLong() != 0L }
    val shown = parts.ifEmpty { listOf(Measure(0, MeasureUnit.SECOND)) }
    return MeasureFormat
        .getInstance(locale, MeasureFormat.FormatWidth.WIDE)
        .formatMeasures(*shown.toTypedArray())
}

/**
 * The localized, user-facing line for a [BridgePlaybackErrorReason]. The
 * actionable cases, where this device can't reach the audio, resolve their own
 * line (core returns one for exactly those, naming the device a release's
 * audio is on); everything else renders through the shared [BridgeException]
 * path.
 */
fun Context.localizedLine(reason: BridgePlaybackErrorReason): String? =
    when (reason) {
        is BridgePlaybackErrorReason.SyncDisconnected,
        is BridgePlaybackErrorReason.OnOtherDevice,
        is BridgePlaybackErrorReason.OriginalMissing,
        is BridgePlaybackErrorReason.AudioOutput,
        -> {
            // Core owns a line for exactly the actionable cases.
            bridgePlaybackErrorReasonLine(reason)?.let { coreString(it) }
        }

        is BridgePlaybackErrorReason.Diagnostic -> {
            localizedLine(reason.error)
        }
    }

/**
 * The diagnostic core wrote behind a failure: the Rust error chain of a diagnostic, nothing for a keyed one.
 * For a headline this app words itself, where the category's line isn't shown.
 */
val BridgeException.diagnosticDetail: String?
    get() = (this as? BridgeException.Diagnostic)?.detail

/**
 * The diagnostic to show under core's line, or null when core says there is none to show: a keyed
 * failure has none, and a category whose line names the whole fault shows that line alone rather
 * than the same sentence again in English. Core's answer, not this app's.
 */
val BridgeException.shownDetail: String?
    get() = bridgeErrorShownDetail(this)

/**
 * Whether core says making the same call again can't get past this error: a damaged database, a
 * bug, an edit to fix, a call only another call answers. Core's answer, not this app's.
 */
val BridgeException.retryRuledOut: Boolean
    get() = !bridgeErrorRetryCanHelp(this)

/** Only a diagnostic playback failure carries core's answer, its error's; core keys the others without saying. */
val BridgePlaybackErrorReason.retryRuledOut: Boolean
    get() = (this as? BridgePlaybackErrorReason.Diagnostic)?.error?.retryRuledOut ?: false

/** The diagnostic to show under a playback failure's line: only a diagnostic one has one, as core says. */
val BridgePlaybackErrorReason.shownDetail: String?
    get() = (this as? BridgePlaybackErrorReason.Diagnostic)?.error?.shownDetail

/** A [BridgeException] ready to show, or null when core says it has nothing to show — a cancellation. */
fun Context.displayError(error: BridgeException): DisplayError? =
    localizedError(error)?.let { localized ->
        DisplayError(localized.line, error.shownDetail, !error.retryRuledOut, localized.refusingReceiver)
    }

/**
 * The error inside a failed open, whichever case it is, for a surface that only shows it. `BridgeOpenException` is
 * uniffi's Kotlin name for the bridge `BridgeOpenError`.
 */
val BridgeOpenException.failure: BridgeException
    get() =
        when (this) {
            is BridgeOpenException.ResetFromCloud -> error
            is BridgeOpenException.ReplacementUnfinished -> error
            is BridgeOpenException.DeletionUnfinished -> error
            is BridgeOpenException.KeychainLocked -> error
            is BridgeOpenException.Failed -> error
        }

/** A [BridgePlaybackErrorReason] ready to show, or null when core says it has nothing to show. */
fun Context.displayError(reason: BridgePlaybackErrorReason): DisplayError? =
    localizedLine(reason)?.let { line ->
        DisplayError(line, reason.shownDetail, !reason.retryRuledOut)
    }

/**
 * What a retry that didn't sync shows, or null when it synced. A failed pass
 * shows its error; the provider's cooldown and sync not running resolve the
 * line core keys for them, the cooldown's end formatted for the locale.
 */
fun Context.displayError(outcome: BridgeSyncRetryOutcome): DisplayError? =
    when (outcome) {
        is BridgeSyncRetryOutcome.Synced -> {
            null
        }

        is BridgeSyncRetryOutcome.Failed -> {
            displayError(outcome.error)
        }

        // Core owns a key for exactly these two; non-null here.
        is BridgeSyncRetryOutcome.CoolingDown -> {
            val until =
                DateFormat
                    .getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT, currentLocale())
                    .format(Date.from(outcome.until))
            DisplayError(coreString(bridgeSyncRetryOutcomeKey(outcome)!!, mapOf("until" to until)))
        }

        is BridgeSyncRetryOutcome.NotSyncing -> {
            DisplayError(coreString(bridgeSyncRetryOutcomeKey(outcome)!!))
        }
    }

/**
 * What a play shows, or null when it played everything it named. The lines for
 * what it left out take how many, formatted for the locale.
 */
fun Context.displayError(outcome: BridgePlayOutcome): DisplayError? {
    val key = bridgePlayOutcomeKey(outcome) ?: return null
    val line =
        when (outcome) {
            is BridgePlayOutcome.PlayingWithoutReleases -> coreString(key, mapOf("count" to outcome.count))

            is BridgePlayOutcome.PlayingWithoutTracks -> coreString(key, mapOf("count" to outcome.count))

            BridgePlayOutcome.Playing,
            BridgePlayOutcome.NothingToPlay,
            BridgePlayOutcome.StartMissing,
            -> coreString(key)
        }
    return DisplayError(line)
}

/**
 * Resolves a typed error event to what a person is shown. Production binds a
 * [Context] ([LocaleErrorDisplays]); unit tests pass a fixed one so the reducer
 * stays plain-JVM-testable.
 */
interface ErrorDisplays {
    /** Null when core says the failure has nothing to show. */
    fun display(reason: BridgePlaybackErrorReason): DisplayError?

    /** Null when core says the failure has nothing to show. */
    fun display(error: BridgeException): DisplayError?

    /** Null when the retry synced, or its failure has nothing to show. */
    fun display(outcome: BridgeSyncRetryOutcome): DisplayError?

    /** Null when the play played everything it named. */
    fun display(outcome: BridgePlayOutcome): DisplayError?
}

/**
 * The resolver of the open library's errors, provided once beside the library's stores (`SessionPictures`). No default:
 * resolving a failure outside that provider is a wiring bug, so it fails loudly.
 */
val LocalErrorDisplays =
    staticCompositionLocalOf<ErrorDisplays> {
        error("LocalErrorDisplays not provided")
    }

/** The production resolver: renders for the device locale via the Core catalog. */
class LocaleErrorDisplays(
    private val context: Context,
) : ErrorDisplays {
    override fun display(reason: BridgePlaybackErrorReason) = context.displayError(reason)

    override fun display(error: BridgeException) = context.displayError(error)

    override fun display(outcome: BridgeSyncRetryOutcome) = context.displayError(outcome)

    override fun display(outcome: BridgePlayOutcome) = context.displayError(outcome)
}

/**
 * Run a user-triggered bridge action, preserving coroutine cancellation while
 * turning its expected failure — a typed bridge error — into what [showError]
 * shows. Any other failure is a bug and propagates to the coroutine scope's
 * bug handler.
 */
suspend fun performBridgeAction(
    logger: BaeLogger,
    operation: String,
    errors: ErrorDisplays,
    showError: (DisplayError?) -> Unit,
    action: suspend () -> Unit,
) {
    try {
        action()
    } catch (e: CancellationException) {
        throw e
    } catch (e: BridgeException) {
        logger.error("$operation failed", e)
        showError(errors.display(e))
    }
}
