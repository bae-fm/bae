package fm.bae.app

import android.content.Context
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeAudioFormat
import uniffi.bae_bridge_shared.BridgeSourceAudioDescriptor
import uniffi.bae_bridge_shared.BridgeSourceAudioDifference
import uniffi.bae_bridge_shared.BridgeSourceAudioLayout
import uniffi.bae_bridge_shared.BridgeSourceAudioSummary

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class BridgeFormatTest {
    private val context: Context = RuntimeEnvironment.getApplication()
    private val stereoKey: (Long) -> String? = { "core.audio.channels.stereo" }

    @Test
    fun cueDescriptorUsesTheSharedLocalizedAudioFacts() {
        val summary =
            BridgeSourceAudioSummary.Uniform(
                BridgeSourceAudioDescriptor(
                    layout = BridgeSourceAudioLayout.CUE,
                    format =
                        BridgeAudioFormat(
                            codec = "FLAC",
                            sampleRateHz = 44_100,
                            bitsPerSample = 16,
                            bitrateKbps = null,
                            channels = 2,
                        ),
                ),
            )

        assertEquals(
            "CUE · FLAC · 44.1\u00a0kHz · 16\u2011bit · Stereo",
            summary.text(context, stereoKey),
        )
    }

    /** A mixed summary names what differs, each fact's values listed the locale's way. */
    @Test
    fun mixedSummaryNamesWhatDiffers() {
        val summary =
            BridgeSourceAudioSummary.Mixed(
                listOf(
                    BridgeSourceAudioDifference.Layout(
                        listOf(BridgeSourceAudioLayout.CUE, BridgeSourceAudioLayout.FILE),
                    ),
                    BridgeSourceAudioDifference.BitDepth(listOf(16L, 24L)),
                    BridgeSourceAudioDifference.Channels(listOf(2L, 1L)),
                ),
            )
        val channelsKey: (Long) -> String? = {
            if (it == 1L) "core.audio.channels.mono" else "core.audio.channels.stereo"
        }

        assertEquals(
            "CUE and track\u00a0files · 16\u2011bit and 24\u2011bit · Stereo and Mono",
            summary.text(context, channelsKey),
        )
    }
}
