package fm.bae.app.fakecore

import uniffi.bae_bridge.BridgeHistoryMember
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge.BridgeHistoryShown
import uniffi.bae_bridge.BridgeListCount
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge.BridgeListView
import uniffi.bae_bridge.ListCountSubscription
import uniffi.bae_bridge.ListViewSubscription
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

/**
 * History as the bridge lists it: [plays], newest first, and the [members] whose plays it can show. A view answers
 * with every play of the member it was opened for, or everyone's, from the first row, whatever rows the app reports on
 * screen; its count says how many there are and who the list shows. History's plays do not change while a test runs.
 */
internal class FakeHistory(
    private val line: AnswerLine?,
    private val plays: List<BridgeHistoryPlay>,
    private val members: List<BridgeHistoryMember>,
) {
    private fun playsOf(member: String?) = plays.filter { member == null || it.member.member == member }

    fun openView(member: String?): ListViewSubscription =
        FakeHistoryView(line, BridgeListView(0uL, BridgeListRows.History(playsOf(member)), null))

    fun openCount(member: String?): ListCountSubscription {
        val shown =
            members.firstOrNull { it.member == member }?.let { BridgeHistoryShown.Member(it.name) } ?: BridgeHistoryShown.Everyone
        val menu = members.map { it.copy(chosen = it.member == member) }
        val rows = playsOf(member).size.toULong()
        return FakeHistoryCount(line, BridgeListCount(rows, rows, BridgeListCountExtra.History(menu, shown)))
    }
}

/** A window over History's plays, which answers once. */
private class FakeHistoryView(
    line: AnswerLine?,
    view: BridgeListView,
) : ListViewSubscription(NoHandle) {
    private val pulls = PullChannel<BridgeListView>(line).also { it.deliver(view) }

    override fun setVisible(rows: BridgeRowsOnScreen) = Unit

    override suspend fun next(): BridgeListView = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** How many plays History lists and whose they are, which answers once. */
private class FakeHistoryCount(
    line: AnswerLine?,
    count: BridgeListCount,
) : ListCountSubscription(NoHandle) {
    private val pulls = PullChannel<BridgeListCount>(line).also { it.deliver(count) }

    override suspend fun next(): BridgeListCount = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
