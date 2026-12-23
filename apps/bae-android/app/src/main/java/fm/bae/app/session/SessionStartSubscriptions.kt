package fm.bae.app.session

import fm.bae.app.OpenLibraryHandle
import fm.bae.app.data.CastStore
import fm.bae.app.data.ConfigStore
import fm.bae.app.data.DownloadStore
import fm.bae.app.data.OpenLibraryStores
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.data.SyncStatusStore
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.StartedSubscription
import fm.bae.screensubscription.pulled
import fm.bae.screensubscription.start
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.withContext
import uniffi.bae_bridge_settings.BridgeConfig
import uniffi.bae_bridge_settings.BridgeRecordedStorage
import uniffi.bae_bridge_transfers.BridgeDownloadCounts

/**
 * The subscriptions an open library's stores are made with the first values of: the settings, the recorded
 * storage, the download counts, and whether files move only on unmetered networks. The session goes on pulling
 * the same ones, so a change made while it opens reaches the stores. Closing the library ends them.
 */
class SessionStartSubscriptions(
    val config: StartedSubscription<BridgeConfig>,
    val recordedStorage: StartedSubscription<BridgeRecordedStorage>,
    val downloadCounts: StartedSubscription<BridgeDownloadCounts>,
    val unmeteredOnly: StartedSubscription<Boolean>,
) {
    /** The open library's stores, made with these subscriptions' first values. */
    fun stores(): OpenLibraryStores =
        OpenLibraryStores(
            config = ConfigStore(config.first, recordedStorage.first),
            syncStatus = SyncStatusStore(),
            syncActivity = SyncActivityStore(),
            downloads = DownloadStore(downloadCounts.first, unmeteredOnly.first),
            cast = CastStore(),
        )

    companion object {
        /**
         * Subscribe on [handle] and wait for each first value. A first read that fails throws its failure. A start
         * that fails or is cancelled ends the reads it opened.
         */
        suspend fun start(handle: OpenLibraryHandle): SessionStartSubscriptions {
            val opened = mutableListOf<PulledSubscription<*>>()

            suspend fun <Value> PulledSubscription<Value>.startOpened(): StartedSubscription<Value> {
                opened += this
                return start()
            }

            var started = false
            try {
                val subscriptions =
                    SessionStartSubscriptions(
                        config =
                            handle.settingsArea
                                .subscribeConfig()
                                .let { pulled(it::next, it::cancel) }
                                .startOpened(),
                        recordedStorage =
                            handle.settingsArea
                                .subscribeRecordedStorage()
                                .let { pulled(it::next, it::cancel) }
                                .startOpened(),
                        downloadCounts =
                            handle.transfersArea
                                .subscribeDownloadCounts()
                                .let { pulled(it::next, it::cancel) }
                                .startOpened(),
                        unmeteredOnly =
                            handle.syncArea
                                .subscribeUnmeteredOnly()
                                .let { pulled(it::next, it::cancel) }
                                .startOpened(),
                    )
                started = true
                return subscriptions
            } finally {
                if (!started) withContext(NonCancellable) { opened.forEach { it.cancel() } }
            }
        }
    }
}
