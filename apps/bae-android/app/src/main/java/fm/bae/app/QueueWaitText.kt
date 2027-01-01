package fm.bae.app

import android.content.Context
import uniffi.bae_bridge_shared.BridgeMetadataWait
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_shared.BridgeUploadQueueWait
import uniffi.bae_bridge_shared.bridgeMetadataWaitKey
import uniffi.bae_bridge_shared.bridgeQueueWaitKey
import uniffi.bae_bridge_shared.bridgeUploadQueueWaitKey
import java.text.DateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone

/**
 * The words for what holds a transfer queue back ("Paused", "Waiting for network", "Waiting for Ana's Mac"), from
 * core's catalog.
 */
fun Context.queueWaitText(wait: BridgeQueueWait): String {
    val key = bridgeQueueWaitKey(wait)
    return when (wait) {
        is BridgeQueueWait.Computer -> {
            coreString(key, mapOf("computer" to wait.computer))
        }

        BridgeQueueWait.Paused, BridgeQueueWait.Offline -> {
            coreString(key)
        }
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
 * The words for what holds the upload queue back ("Paused", "Waiting for Wi-Fi", "Retrying at 6:40 PM"), from
 * core's catalog; a retry's clock time is in the person's locale.
 */
fun Context.uploadQueueWaitText(wait: BridgeUploadQueueWait): String {
    val key = bridgeUploadQueueWaitKey(wait)
    return when (wait) {
        is BridgeUploadQueueWait.Retrying -> {
            coreString(key, mapOf("time" to retryTimeText(wait.atMs, currentLocale())))
        }

        BridgeUploadQueueWait.Paused, BridgeUploadQueueWait.Offline, BridgeUploadQueueWait.Metered -> {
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
