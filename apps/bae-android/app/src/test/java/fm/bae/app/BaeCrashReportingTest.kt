package fm.bae.app

import android.system.ErrnoException
import android.system.OsConstants
import fm.bae.app.session.BaeCrashReporting
import io.sentry.Hint
import io.sentry.ITransportFactory
import io.sentry.SentryClient
import io.sentry.SentryEnvelope
import io.sentry.SentryEvent
import io.sentry.SentryLevel
import io.sentry.android.core.SentryAndroidOptions
import io.sentry.transport.ITransport
import io.sentry.transport.RateLimiter
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import java.io.ByteArrayOutputStream
import java.io.IOException

/** What the events that the crash reporter sends have of an exception's text. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class BaeCrashReportingTest {
    private val path = "/fixture/private.flac"

    @Test
    fun aCrashsEventHasItsTypesAndNoneOfItsText() {
        val kept = mutableListOf<SentryEnvelope>()
        val options = options()
        options.setTransportFactory(ITransportFactory { _, _ -> KeptEnvelopes(kept, RateLimiter(options)) })
        val full = ErrnoException("open $path", OsConstants.ENOSPC)
        val crash = SentryEvent(IllegalStateException("no room for $path", IOException("write $path", full)))
        crash.level = SentryLevel.FATAL

        SentryClient(options).captureEvent(crash)

        val sent = ByteArrayOutputStream()
        options.serializer.serialize(kept.single(), sent)
        val envelope = sent.toString(Charsets.UTF_8.name())
        assertFalse(envelope, envelope.contains(path))
        listOf("IllegalStateException", "IOException", "ErrnoException").forEach { type ->
            assertTrue(envelope, envelope.contains("\"type\":\"$type\""))
        }
        assertTrue(envelope, envelope.contains("\"error\":{\"system_error\":28}"))
    }

    @Test
    fun aBugReportKeepsItsDescription() {
        val report =
            panicEvent(
                "read the upload queue",
                "The operation panicked at queue.rs:7:5",
                emptyList(),
                BugReportsTest.FoundImages(null),
            )

        val sent = options().beforeSend!!.execute(report, Hint())

        assertSame(report, sent)
        assertEquals("The operation panicked at queue.rs:7:5", sent!!.exceptions!!.single().value)
    }

    private fun options() =
        SentryAndroidOptions().also {
            BaeCrashReporting.setOptions(it, "https://key@localhost/1", "test", "abc1234")
        }

    private class KeptEnvelopes(
        private val kept: MutableList<SentryEnvelope>,
        private val limiter: RateLimiter,
    ) : ITransport {
        override fun send(
            envelope: SentryEnvelope,
            hint: Hint,
        ) {
            kept.add(envelope)
        }

        override fun flush(timeoutMillis: Long) = Unit

        override fun getRateLimiter() = limiter

        override fun close(isRestarting: Boolean) = Unit

        override fun close() = Unit
    }
}
