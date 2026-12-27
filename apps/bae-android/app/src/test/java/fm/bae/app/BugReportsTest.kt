package fm.bae.app

import android.system.ErrnoException
import android.system.OsConstants
import io.sentry.Scope
import io.sentry.SentryOptions
import io.sentry.android.core.IDebugImagesLoader
import io.sentry.protocol.DebugImage
import kotlinx.coroutines.CoroutineName
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeErrorField
import uniffi.bae_bridge_shared.BridgeException
import java.io.IOException

private const val PRIVATE_PATH = "/fixture/private.flac"

/** The events the app builds for the crash reporter, and what its log has of a bug. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class BugReportsTest {
    @Test
    fun aCoreBugsEventHasItsErrorsFieldsAsTheContextError() {
        val scope = Scope(SentryOptions())

        fillCoreBugScope(
            scope,
            "save the fixture",
            listOf(BridgeErrorField("kind", "std::io::Error"), BridgeErrorField("system_error", "28")),
        )

        assertEquals(mapOf("kind" to "std::io::Error", "system_error" to "28"), scope.contexts["error"])
        assertEquals("save the fixture", scope.extras["operation"])
    }

    @Test
    fun aCoreBugWithNoFieldHasNoContextError() {
        val scope = Scope(SentryOptions())

        fillCoreBugScope(scope, "save the fixture", emptyList())

        assertNull(scope.contexts["error"])
    }

    @Test
    fun aPanicsEventHasItsStackAndTheImagesAtItsAddresses() {
        val image = DebugImage().apply { imageAddr = "0x1000" }
        val loader = FoundImages(setOf(image))

        val event = panicOf(loader)

        val exception = event.exceptions!!.single()
        assertEquals("Panic", exception.type)
        assertEquals("The operation panicked at queue.rs:7:5", exception.value)
        val frames = exception.stacktrace!!.frames!!
        assertEquals(listOf("0x2020", "0x1010"), frames.map { it.instructionAddr })
        assertEquals(listOf("native", "native"), frames.map { it.platform })
        assertEquals(setOf("0x1010", "0x2020"), loader.asked)
        assertEquals(listOf(image), event.debugMeta!!.images)
        assertEquals("read the upload queue", event.getExtra("operation"))
    }

    @Test
    fun aPanicsEventKeepsItsFramesWithoutImages() {
        val event = panicOf(FoundImages(null))

        assertEquals(
            2,
            event.exceptions!!
                .single()
                .stacktrace!!
                .frames!!
                .size,
        )
        assertNull(event.debugMeta)
    }

    @Test
    fun anAppBugsEventHasTheErrorsTypeAndStackAndNoneOfItsText() {
        val error = privateError()

        val event = appBugEvent("read a fixture", error)

        val sent = event.throwable!!
        val printed = sent.stackTraceToString()
        assertFalse(printed, printed.contains(PRIVATE_PATH))
        assertTrue(printed, printed.contains("java.lang.IllegalStateException"))
        assertTrue(printed, printed.contains("java.io.IOException"))
        assertEquals(error.stackTrace.first(), sent.stackTrace.first())
        assertEquals("read a fixture", event.getExtra("operation"))
    }

    @Test
    fun aBridgeErrorsEventHasTheFieldsCoreGaveIt() {
        val error =
            BridgeException.Diagnostic(
                BridgeErrorCategory.DatabaseBusy,
                "database is locked: $PRIVATE_PATH",
                listOf(BridgeErrorField("kind", "bae_store::DbError::Sqlite"), BridgeErrorField("sqlite_code", "5")),
            )

        val event = appBugEvent("read a fixture", error)

        assertEquals(mapOf("kind" to "bae_store::DbError::Sqlite", "sqlite_code" to "5"), event.contexts["error"])
    }

    @Test
    fun aPlatformErrorsEventHasItsTypesAndSystemErrorAndNoneOfItsText() {
        val error = IOException("cannot open $PRIVATE_PATH", ErrnoException(PRIVATE_PATH, OsConstants.EACCES))

        val event = appBugEvent("read a fixture", error)

        assertEquals(
            mapOf(
                "kind" to "java.io.IOException > android.system.ErrnoException",
                "system_error" to OsConstants.EACCES.toString(),
            ),
            event.contexts["error"],
        )
    }

    @Test
    fun anAppBugsCausesEndWhereAChainComesBack() {
        val first = IllegalStateException(PRIVATE_PATH)
        first.initCause(IOException(PRIVATE_PATH, first))

        val sent = AppBug(first)

        assertNull(sent.cause!!.cause)
    }

    @Test
    fun aReportedBugsLogHasTheErrorsText() {
        BugReports().reportShownInPlace("read a fixture", privateError(), about = "row 7")

        val logged = ShadowLog.getLogsForTag("bae.BugReports").single().msg
        assertTrue(logged, logged.startsWith("bug: read a fixture row 7 failed"))
        assertTrue(logged, logged.contains(PRIVATE_PATH))
    }

    @Test
    fun aCoroutinesBugLogsWhatItsOperationIsAbout() {
        val scope = CoroutineScope(Dispatchers.Unconfined + SupervisorJob() + BugReports().handler)

        scope.launch(CoroutineName("read a fixture") + CoroutineAbout("row 7")) { throw privateError() }

        val logged = ShadowLog.getLogsForTag("bae.BugReports").single().msg
        assertTrue(logged, logged.startsWith("bug: read a fixture row 7 failed"))
    }

    private fun privateError() = IllegalStateException("no file at $PRIVATE_PATH", IOException("cannot open $PRIVATE_PATH"))

    private fun panicOf(loader: IDebugImagesLoader) =
        panicEvent(
            "read the upload queue",
            "The operation panicked at queue.rs:7:5",
            listOf(0x1010uL, 0x2020uL),
            loader,
        )

    /** A loader that finds [found] at any addresses, and keeps the ones it is asked for. */
    class FoundImages(
        private val found: Set<DebugImage>?,
    ) : IDebugImagesLoader {
        var asked: Set<String>? = null

        override fun loadDebugImages(): List<DebugImage>? = error("a panic loads the images at its addresses")

        override fun loadDebugImagesForAddresses(addresses: Set<String>): Set<DebugImage>? {
            asked = addresses
            return found
        }

        override fun clearDebugImages() {
            error("a panic clears no images")
        }
    }
}
