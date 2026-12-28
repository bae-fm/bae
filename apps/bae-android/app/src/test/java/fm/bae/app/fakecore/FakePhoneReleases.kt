package fm.bae.app.fakecore

import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_transfers.BridgePhoneReleaseFilter
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow
import uniffi.bae_bridge_transfers.BridgeTransfersListCount
import uniffi.bae_bridge_transfers.BridgeTransfersListCountExtra
import uniffi.bae_bridge_transfers.BridgeTransfersListRows
import uniffi.bae_bridge_transfers.BridgeTransfersListView
import uniffi.bae_bridge_transfers.NoHandle
import uniffi.bae_bridge_transfers.TransfersListCountSubscription
import uniffi.bae_bridge_transfers.TransfersListViewSubscription

/** The phone's storage list over the releases the test supplies. */
internal class FakePhoneReleases(
    private val line: AnswerLine,
    var releases: List<BridgePhoneReleaseRow>,
) {
    /** Whether each count has its releases' total size, which core's always have. */
    var countsTotal = true

    val views = mutableListOf<BridgePhoneReleaseFilter>()
    val counts = mutableListOf<BridgePhoneReleaseFilter>()

    /** Deliver each open read's value as [releases] stands. */
    private val deliveries = mutableListOf<() -> Unit>()

    fun changed() = deliveries.forEach { it() }

    private fun rows(filter: BridgePhoneReleaseFilter) =
        when (filter) {
            BridgePhoneReleaseFilter.ALL -> releases
            BridgePhoneReleaseFilter.PINNED -> releases.filter { it.place == BridgePhoneReleasePlace.PINNED }
            BridgePhoneReleaseFilter.NOT_PINNED -> releases.filter { it.place != BridgePhoneReleasePlace.PINNED }
        }

    fun openView(filter: BridgePhoneReleaseFilter): TransfersListViewSubscription {
        views += filter
        val pulls = PullChannel<BridgeTransfersListView>(line)
        val deliver = { pulls.deliver(BridgeTransfersListView(0uL, BridgeTransfersListRows.PhoneReleases(rows(filter)), 0L)) }
        deliveries += deliver
        deliver()
        return object : TransfersListViewSubscription(NoHandle) {
            override fun setVisible(rows: BridgeRowsOnScreen) {}

            override suspend fun next() = pulls.next()

            override suspend fun cancel() = pulls.cancel()

            override fun close() = pulls.cancel()
        }
    }

    fun openCount(filter: BridgePhoneReleaseFilter): TransfersListCountSubscription {
        counts += filter
        val pulls = PullChannel<BridgeTransfersListCount>(line)
        val deliver = {
            val rows = rows(filter)
            val count = rows.size.toULong()
            val size = rows.fold(0uL) { total, row -> total + row.totalSize }
            val extra =
                if (countsTotal) {
                    BridgeTransfersListCountExtra.Storage(size, searching = false)
                } else {
                    BridgeTransfersListCountExtra.None
                }
            pulls.deliver(BridgeTransfersListCount(count, count, extra))
        }
        deliveries += deliver
        deliver()
        return object : TransfersListCountSubscription(NoHandle) {
            override suspend fun next() = pulls.next()

            override suspend fun cancel() = pulls.cancel()

            override fun close() = pulls.cancel()
        }
    }
}
