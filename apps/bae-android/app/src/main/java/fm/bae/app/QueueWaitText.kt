package fm.bae.app

import android.content.Context
import uniffi.bae_bridge_shared.BridgeMetadataWait
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_shared.BridgeTransferWait
import uniffi.bae_bridge_shared.bridgeMetadataWaitKey
import uniffi.bae_bridge_shared.bridgeQueueWaitKey
import uniffi.bae_bridge_shared.bridgeTransferWaitKey
import java.text.DateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone

/** The words for what holds a queue of releases back ("Paused", "Waiting for Ana's Mac"), from core's catalog. */
fun Context.queueWaitText(wait: BridgeQueueWait): String =
    when (wait) {
        is BridgeQueueWait.Transfer -> {
            transferWaitText(wait.wait)
        }

        is BridgeQueueWait.Computer -> {
            coreString(bridgeQueueWaitKey(wait), mapOf("computer" to wait.computer))
        }
    }

/** A retry's clock time ("6:40 PM", "18:40") in [locale]'s short time format, in [zone]. */
fun retryTimeText(
    atMs: Long,
    locale: Locale,
    zone: TimeZone = TimeZone.getDefault(),
): String =
    DateFormat
        .getTimeInstance(DateFormat.SHORT, locale)
        .apply { timeZone = zone }
        .format(Date(atMs))

/**
 * The words for what holds transfers back ("Paused", "Waiting for network", "Retrying at 6:40 PM"), from core's
 * catalog; a retry's clock time is in the person's locale.
 */
fun Context.transferWaitText(wait: BridgeTransferWait): String {
    val key = bridgeTransferWaitKey(wait)
    return when (wait) {
        is BridgeTransferWait.Retrying -> {
            coreString(key, mapOf("time" to retryTimeText(wait.atMs, currentLocale())))
        }

        BridgeTransferWait.Paused, BridgeTransferWait.Offline, BridgeTransferWait.Metered -> {
            coreString(key)
        }
    }
}

/**
 * The words for what the downloads of people's data wait for ("MusicBrainz is busy", "Retrying at 6:40 PM"), from
 * core's catalog; a retry's clock time is in the person's locale.
 */
fun Context.metadataWaitText(wait: BridgeMetadataWait): String {
    val key = bridgeMetadataWaitKey(wait)
    return when (wait) {
        is BridgeMetadataWait.Retrying -> {
            coreString(key, mapOf("time" to retryTimeText(wait.atMs, currentLocale())))
        }

        BridgeMetadataWait.Offline, BridgeMetadataWait.MusicBrainzBusy -> {
            coreString(key)
        }
    }
}
