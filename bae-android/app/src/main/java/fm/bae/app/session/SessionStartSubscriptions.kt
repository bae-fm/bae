package fm.bae.app.session

import fm.bae.app.data.CastStore
import fm.bae.app.data.ConfigStore
import fm.bae.app.data.DownloadStore
import fm.bae.app.data.OpenLibraryStores
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.data.SyncStatusStore
import fm.bae.screensubscription.StartedSubscription
import fm.bae.screensubscription.pulled
import fm.bae.screensubscription.start
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeConfig
import uniffi.bae_bridge.BridgeDownloadCounts
import uniffi.bae_bridge.BridgeRecordedStorage

/**
 * The subscriptions an open library's stores are made with the first values of: the settings, the recorded
 * storage, the download counts, and whether files move only on unmetered networks. The session goes on pulling
 * the same ones, so a change made while it opens reaches the stores. Closing the library ends them.
 */
internal class SessionStartSubscriptions(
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
        /** Subscribe on [handle] and wait for each first value. A first read that fails throws its failure. */
        suspend fun start(handle: AppHandleInterface) =
            SessionStartSubscriptions(
                config = handle.subscribeConfig().let { pulled(it::next, it::cancel) }.start(),
                recordedStorage = handle.subscribeRecordedStorage().let { pulled(it::next, it::cancel) }.start(),
                downloadCounts = handle.subscribeDownloadCounts().let { pulled(it::next, it::cancel) }.start(),
                unmeteredOnly = handle.subscribeUnmeteredOnly().let { pulled(it::next, it::cancel) }.start(),
            )
    }
}
