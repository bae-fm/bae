package fm.bae.app.uitest

import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.undeliveredLiveQueryChanges

/** How many changes of [library]'s live queries core has not delivered to the reads that pull them. */
internal fun coreUndeliveredChanges(library: AppHandle): ULong = undeliveredLiveQueryChanges(library)
