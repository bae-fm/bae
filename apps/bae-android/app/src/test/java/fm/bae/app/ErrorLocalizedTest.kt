package fm.bae.app

import android.content.Context
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLookupFailure

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class ErrorLocalizedTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    @Test
    fun aFailedCatalogLookupNamesTheCatalog() {
        val unreached = BridgeErrorCategory.CatalogLookupFailed("Discogs", BridgeLookupFailure.Network)

        assertEquals(
            "Could not reach Discogs.",
            context.localizedLine(BridgeException.Diagnostic(unreached, "dns error")),
        )
    }
}
