package fm.bae.app.uitest

import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.coreWorkCount
import uniffi.bae_bridge.undeliveredLiveQueryChanges

/** How many changes of [library]'s live queries core has not delivered to the reads that pull them. */
fun coreUndeliveredChanges(library: AppHandle): ULong = undeliveredLiveQueryChanges(library)

/** How much core still works on that will change what [library] shows without the app doing anything. */
fun coreWorks(library: AppHandle): ULong = coreWorkCount(library)
