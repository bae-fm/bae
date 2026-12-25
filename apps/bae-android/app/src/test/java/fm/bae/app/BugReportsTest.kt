package fm.bae.app

import io.sentry.android.core.IDebugImagesLoader
import io.sentry.protocol.DebugImage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The event the app builds of a panic for the crash reporter. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class BugReportsTest {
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

    private fun panicOf(loader: IDebugImagesLoader) =
        panicEvent(
            "read the upload queue",
            "The operation panicked at queue.rs:7:5",
            listOf(0x1010uL, 0x2020uL),
            loader,
        )

    /** A loader that finds [found] at any addresses, and keeps the ones it is asked for. */
    private class FoundImages(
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
