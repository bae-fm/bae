package fm.bae.app

import android.system.ErrnoException
import androidx.compose.runtime.staticCompositionLocalOf
import io.sentry.IScope
import io.sentry.ScopesAdapter
import io.sentry.Sentry
import io.sentry.SentryEvent
import io.sentry.SentryLevel
import io.sentry.android.core.IDebugImagesLoader
import io.sentry.android.core.SentryAndroidOptions
import io.sentry.protocol.DebugMeta
import io.sentry.protocol.SentryException
import io.sentry.protocol.SentryStackFrame
import io.sentry.protocol.SentryStackTrace
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineName
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.receiveAsFlow
import uniffi.bae_bridge.BridgeBugReporter
import uniffi.bae_bridge_shared.BridgeErrorField
import uniffi.bae_bridge_shared.BridgeException
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext

private val logger = BaeLogger("bae.BugReports")

private const val HEXADECIMAL = 16

/**
 * Bugs — code that broke its own guarantee — reported without crashing: to
 * the crash reporter as a non-fatal event, to the log, and to the person, who
 * is told "Something went wrong" by the app's snackbar. Expected failures are
 * not bugs and never come here; they are typed errors their screen shows.
 * One instance for the process, held by [fm.bae.app.session.BaeApp].
 *
 * A report's operation is text from the code, which the event names. Its error,
 * and what the operation is about, such as a row's id, go to the log in full;
 * the event has the error's fields ([errorFields]), and neither its messages
 * nor what the operation is about.
 */
class BugReports {
    private val channel = Channel<Unit>(Channel.UNLIMITED)

    /** One element per bug, for the snackbar that tells the person. */
    val reported: Flow<Unit> = channel.receiveAsFlow()

    /** Report a bug and tell the person by the app's snackbar. */
    fun report(
        operation: String,
        error: Throwable,
        about: String? = null,
    ) {
        reportShownInPlace(operation, error, about)
        channel.trySend(Unit)
    }

    /** Report a bug that the caller shows itself, where the person is looking, so no snackbar says it too. */
    fun reportShownInPlace(
        operation: String,
        error: Throwable,
        about: String? = null,
    ) {
        logger.error("bug: ${described(operation, about)} failed", error)
        Sentry.captureEvent(appBugEvent(operation, error))
    }

    /**
     * Installed on every coroutine scope of the open library's session and
     * screens, so a failure nothing caught is reported as a bug rather than
     * crashing or vanishing. The coroutine's [CoroutineName] names the
     * operation when it has one, and its [CoroutineAbout] what that is about.
     */
    val handler: CoroutineExceptionHandler =
        CoroutineExceptionHandler { context, error ->
            report(context[CoroutineName]?.name ?: "a coroutine", error, context[CoroutineAbout]?.about)
        }
}

/** What a coroutine's operation is about, such as a row's id, for the log of a bug that ends the coroutine. */
class CoroutineAbout(
    val about: String?,
) : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<CoroutineAbout>
}

/** An operation as a log line names it: with what it is about. */
fun described(
    operation: String,
    about: String?,
): String = listOfNotNull(operation, about).joinToString(" ")

/**
 * The event of a bug the app's own code found in [operation]: an [AppBug] in
 * place of [error], and as its context `error` the error's fields.
 */
fun appBugEvent(
    operation: String,
    error: Throwable,
): SentryEvent {
    val event = SentryEvent(AppBug(error))
    event.level = SentryLevel.ERROR
    event.setExtra("operation", operation)
    val fields = errorFields(error)
    if (fields.isNotEmpty()) {
        event.contexts.put("error", fields)
    }
    return event
}

/**
 * The fields that say what kind of failure [error] is, with none of its text. A
 * bridge diagnostic has those core gave it, which are none when core had the
 * failure only as text. Any other error has its class and those of its causes,
 * and the system error number when one of them has it.
 */
private fun errorFields(error: Throwable): Map<String, String> {
    if (error is BridgeException.Diagnostic) {
        return error.fields.associate { it.name to it.value }
    }
    val kind = causeChain(error).joinToString(" > ") { it.javaClass.name }
    return listOfNotNull("kind" to kind, systemError(error)?.let { "system_error" to it.toString() }).toMap()
}

/** [error] and its causes, outermost first, up to where a chain comes back to one it passed. */
private fun causeChain(error: Throwable): Sequence<Throwable> {
    val seen = mutableSetOf<Throwable>()
    return generateSequence(error) { it.cause }.takeWhile(seen::add)
}

/** The system error number of [error], or of the first of its causes that has one. */
fun systemError(error: Throwable): Int? =
    causeChain(error)
        .filterIsInstance<ErrnoException>()
        .firstOrNull()
        ?.errno

/**
 * A bug the app's own code reported, as the exception Sentry records. An
 * error's message can contain music paths, tag values and credentials, so this
 * copies the class name and the stack trace of [error] and of its causes, and
 * no message and no suppressed exception. [outer] has the errors whose cause
 * chain led to [error].
 */
class AppBug(
    error: Throwable,
    outer: List<Throwable> = emptyList(),
) : Exception(
        "An internal operation failed (${error.javaClass.name})",
        // A chain of causes can come back to an error it passed, where the copy ends.
        error.cause
            ?.takeIf { cause -> (outer + error).none { it === cause } }
            ?.let { AppBug(it, outer + error) },
    ) {
    init {
        stackTrace = error.stackTrace
    }
}

/**
 * The app's bug reports, provided at the app root: screen scopes install its
 * handler, and a screen that finds a broken guarantee reports it here. No
 * default: a screen scope with no handler would crash on a bug, so a missing
 * provider fails loudly instead.
 */
val LocalBugReports =
    staticCompositionLocalOf<BugReports> {
        error("LocalBugReports not provided")
    }

/**
 * The crash reporter core reports its bugs to — code that broke its own
 * guarantee: each one a non-fatal Sentry event carrying the operation, a
 * description that may leave the device and, as its context `error`, the
 * fields that say what kind of failure it was. Core has already logged the bug
 * in full. Without Sentry initialized
 * (the baeium edition, a test) the event goes nowhere. Core calls it from
 * whatever thread found the bug; Sentry's capture is thread-safe.
 */
object CoreBugReporter : BridgeBugReporter {
    override fun report(
        operation: String,
        detail: String,
        fields: List<BridgeErrorField>,
    ) {
        Sentry.captureException(CoreBug(operation, detail)) { scope -> fillCoreBugScope(scope, operation, fields) }
    }

    override fun reportPanic(
        operation: String,
        detail: String,
        addresses: List<ULong>,
    ) {
        // The options are Android's once Sentry has started, which it never
        // does in the baeium edition or a test.
        val options = ScopesAdapter.getInstance().options
        if (options is SentryAndroidOptions) {
            // A panic's frames are native addresses, and the SDK adds no debug
            // images to an event that the app builds, so the event takes them
            // from the loader that the NDK integration set in the options.
            // Sentry marks the loader's type, IDebugImagesLoader, as internal,
            // and no public type does this: the NDK library's
            // DebugImagesLoader has no such mark, but baeium's APK leaves that
            // library out, and this file is in both editions. An SDK update
            // that changes the type fails the compile.
            Sentry.captureEvent(panicEvent(operation, detail, addresses, options.debugImagesLoader))
        } else {
            logger.info("no crash reporter runs to tell of the panic in $operation")
        }
    }
}

/**
 * Puts a core bug's [operation] on its event's [scope], and the [fields] of its
 * error as the context `error`. A report with no field has no context.
 */
fun fillCoreBugScope(
    scope: IScope,
    operation: String,
    fields: List<BridgeErrorField>,
) {
    scope.setExtra("operation", operation)
    if (fields.isNotEmpty()) {
        scope.setContexts("error", fields.associate { it.name to it.value })
    }
}

/**
 * The event of a panic, with the stack at [addresses], innermost frame first,
 * and the debug images that [loader] finds at them.
 */
fun panicEvent(
    operation: String,
    detail: String,
    addresses: List<ULong>,
    loader: IDebugImagesLoader,
): SentryEvent {
    // Sentry lists a stack's frames outermost first.
    val outermostFirst = addresses.asReversed().map { "0x${it.toString(HEXADECIMAL)}" }
    val frames =
        outermostFirst.map { address ->
            SentryStackFrame().apply {
                instructionAddr = address
                // Sentry reads a frame with no platform as a Java one.
                platform = "native"
            }
        }
    val event = SentryEvent()
    event.level = SentryLevel.ERROR
    event.setExtra("operation", operation)
    event.exceptions =
        listOf(
            SentryException().apply {
                type = "Panic"
                value = detail
                stacktrace = SentryStackTrace(frames)
            },
        )
    val images = loader.loadDebugImagesForAddresses(outermostFirst.toSet())
    if (images == null) {
        logger.warning("no debug images for the panic in $operation")
    } else {
        event.debugMeta = DebugMeta().also { it.images = images.toList() }
    }
    return event
}

/** A bug core reported, as the exception Sentry records. */
class CoreBug(
    operation: String,
    detail: String,
) : Exception("$operation: $detail")
