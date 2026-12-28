package fm.bae.app

import android.content.Context
import uniffi.bae_bridge_sync.BridgeTransferBatch

/** How many of a transfer line's releases are done, of all its batch holds ("1 of 3 releases"), from core's catalog. */
fun Context.releasesDoneText(batch: BridgeTransferBatch): String =
    coreString("core.activity.releases_done", mapOf("done" to batch.done.toInt(), "total" to batch.total.toInt()))

/** How many people's metadata is downloaded, of all the batch holds ("3 of 12 people"), from core's catalog. */
fun Context.peopleDoneText(batch: BridgeTransferBatch): String =
    coreString("core.activity.metadata_people", mapOf("done" to batch.done.toInt(), "total" to batch.total.toInt()))
