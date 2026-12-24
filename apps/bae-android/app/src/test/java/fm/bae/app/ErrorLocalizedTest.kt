package fm.bae.app

import android.content.Context
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgePlaybackDiagnostic
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLookupFailure

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class ErrorLocalizedTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    @Test
    fun anUnreadableCatalogAnswerNamesTheCatalog() {
        val unreadable = BridgeErrorCategory.CatalogAnswerUnreadable("Discogs")

        assertEquals(
            "Discogs sent an answer bae cannot read.",
            context.localizedLine(BridgeException.Diagnostic(unreadable, "invalid JSON")),
        )
    }

    @Test
    fun aFailedCatalogLookupNamesTheCatalog() {
        val unreached = BridgeErrorCategory.CatalogLookupFailed("Discogs", BridgeLookupFailure.Network)

        assertEquals(
            "Could not reach Discogs.",
            context.localizedLine(BridgeException.Diagnostic(unreached, "dns error")),
        )
    }

    @Test
    fun aDiagnosticPlaybackFailureShowsAsItsDiagnosticDoes() {
        val detail = "the decoder stopped"

        assertEquals(
            context.displayError(BridgeException.Diagnostic(BridgeErrorCategory.Internal, detail)),
            context.displayError(BridgePlaybackErrorReason.Diagnostic(BridgePlaybackDiagnostic.INTERNAL, detail)),
        )
    }
}
