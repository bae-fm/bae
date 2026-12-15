package fm.bae.app.core

import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeTestApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.session.AppSessionHolder
import kotlinx.coroutines.runBlocking
import uniffi.bae_bridge.BridgeLibrary
import java.io.File

/*
 * How an interaction test makes a library of its device fail as a disk would: it changes the files core keeps in the
 * test's own app folder, and core meets them as it opens, resets or removes the library.
 */

/** The folder core keeps the second library in. */
internal fun BaeTestApp.secondStoreDirectory(): File {
    val libraries = runBlocking { host.listLibraries() }.libraries
    return File(storesDirectory, libraries.single { it.name == SECOND_LIBRARY }.id)
}

/** The library the app has open, as the list of libraries shows it. */
internal fun BaeTestApp.openLibraryListed(): BridgeLibrary {
    val session = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }
    return runBlocking { host.listLibraries() }.libraries.single { it.id == session.libraryId }
}

/** The folder core keeps every library's folder in. */
internal val BaeTestApp.storesDirectory: File get() = File(filesDir, ".bae/stores")

/** Overwrites the database of the closed library in [store], as a damaged disk would. */
internal fun damageDatabase(store: File) {
    File(store, "store.db-wal").delete()
    File(store, "store.db-shm").delete()
    File(store, "store.db").writeBytes(ByteArray(DAMAGED_BYTES) { 'x'.code.toByte() })
}

/**
 * Makes a reset or restore of the library in [store] stop as it swaps the new copy in: the swap moves each of the
 * library's files aside, and the system refuses to move a folder that can't be written to.
 */
internal fun stopSwaps(store: File) {
    val stuck = File(store, STUCK)
    check(stuck.mkdir() && stuck.setWritable(false)) { "could not make $stuck" }
}

/** Lets every swap [stopSwaps] stopped finish, wherever the swap left the folder. */
internal fun BaeTestApp.allowSwaps() {
    storesDirectory
        .walk()
        .filter { it.name == STUCK }
        .toList()
        .forEach { check(it.setWritable(true)) { "could not allow writing $it" } }
}

/**
 * Makes deleting [folder] fail, as a removal deletes bae's own files for a library: the system refuses to remove a
 * file from a folder that can't be written to. Returns the call that lets the deletion finish.
 */
internal fun stopDeletion(folder: File): () -> Unit {
    val stuck = File(folder, STUCK)
    check(stuck.mkdirs() && File(stuck, STUCK).createNewFile() && stuck.setWritable(false)) { "could not make $stuck" }
    return { if (stuck.exists()) check(stuck.setWritable(true)) { "could not allow writing $stuck" } }
}

/** Runs [run] while nothing can be added to, renamed in or removed from [folder]. */
internal fun <T> whileReadOnly(
    folder: File,
    run: () -> T,
): T {
    check(folder.setWritable(false)) { "could not stop writing $folder" }
    try {
        return run()
    } finally {
        check(folder.setWritable(true)) { "could not allow writing $folder" }
    }
}

/** The person taps the library named [name], once the list of libraries shows it. */
internal fun ComposeTestRule.tapLibrary(name: String = SECOND_LIBRARY) {
    waitThrough(name)
    onNodeWithText(name).performClick()
    waitForIdle()
}

/** Waits until the screen shows [text], letting the app settle as each of core's answers arrives. */
internal fun ComposeTestRule.waitThrough(text: String) {
    waitUntil(HANG_GUARD_MS) {
        waitForIdle()
        onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty()
    }
}

/** The name of the folder [stopSwaps] and [stopDeletion] add. */
private const val STUCK = "stuck"
private const val DAMAGED_BYTES = 4096
