package fm.bae.app

import fm.bae.app.data.LibraryHome
import fm.bae.app.session.DiscoveredLibraries
import fm.bae.app.session.LibraryListing
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_shared.BridgeStorageLocation

/**
 * The discovered-libraries holder mirrors each listing into its published
 * state, so the Libraries screen shows every local library — a later listing
 * that omits a library drops it (the removal case) — and a listing that failed
 * replaces the last list rather than leaving it to look current.
 */
class DiscoveredLibrariesTest {
    @Test
    fun startsUnlisted() {
        assertEquals(LibraryListing.Unlisted, DiscoveredLibraries().libraries.value)
    }

    @Test
    fun replaceAllPublishesTheScanAndDropsLibrariesAbsentFromALaterScan() {
        val discovered = DiscoveredLibraries()
        val a = BridgeFixtures.library("lib-a")
        val b = BridgeFixtures.library("lib-b")

        discovered.replaceAll(listing(listOf(a, b)))
        assertEquals(LibraryListing.Listed(listing(listOf(a, b))), discovered.libraries.value)

        discovered.replaceAll(listing(listOf(a)))
        assertEquals(LibraryListing.Listed(listing(listOf(a))), discovered.libraries.value)
    }

    @Test
    fun aFailedListingReplacesTheLastListUntilTheNextOne() {
        val discovered = DiscoveredLibraries()
        val a = BridgeFixtures.library("lib-a")
        discovered.replaceAll(listing(listOf(a)))
        val failure = DisplayError("Couldn't read the device's libraries.", "disk I/O error")

        discovered.fail(failure)
        assertEquals(LibraryListing.Failed(failure), discovered.libraries.value)

        discovered.replaceAll(listing(listOf(a)))
        assertEquals(LibraryListing.Listed(listing(listOf(a))), discovered.libraries.value)
    }

    @Test
    fun theListingSaysWhereALibraryThatOpensIsKept() {
        val discovered = DiscoveredLibraries()
        assertNull(discovered.homeOf("kept"))

        val onMac = BridgeLibraryState.Openable(BridgeStorageLocation.OwnComputer("Ana’s Mac"))
        val kept = BridgeFixtures.library("kept", "Home music").copy(state = onMac)
        discovered.replaceAll(listing(listOf(kept, BridgeFixtures.library("cloud", "Work"))))

        assertEquals(LibraryHome.Computer("Ana’s Mac"), discovered.homeOf("kept"))
        assertEquals(LibraryHome.Cloud, discovered.homeOf("cloud"))
        assertNull(discovered.homeOf("unlisted"))
    }

    /** A listing of [libraries] that names no neighbors. */
    private fun listing(libraries: List<BridgeLibrary>) =
        BridgeLibraryListing(libraries = libraries, hasLibraries = libraries.isNotEmpty(), activeNeighbors = null)
}
