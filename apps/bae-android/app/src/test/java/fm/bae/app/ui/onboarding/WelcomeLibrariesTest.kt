package fm.bae.app.ui.onboarding

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.FakeAnswered
import fm.bae.app.LocalBugReports
import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.fakecore.NoJoinsHost
import fm.bae.app.fakecore.owing
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.RemovalLoss
import fm.bae.app.ui.components.RemoveLibraryDialog
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.ReceiveChannel
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_shared.BridgeDropboxLocation
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeStandingState
import uniffi.bae_bridge_shared.BridgeStorageLocation
import java.time.Instant
import kotlin.coroutines.suspendCoroutine

private fun library(
    id: String,
    name: String?,
    state: BridgeLibraryState,
    offersOpen: Boolean = true,
) = BridgeLibrary(
    id = id,
    name = name,
    path = "/libraries/$id",
    state = state,
    isActive = false,
    offersOpen = offersOpen,
)

private val synced =
    library(
        "synced",
        "Home Library",
        BridgeLibraryState.Openable(
            BridgeStorageLocation.Dropbox(BridgeDropboxLocation.AppFolder, accountLabel = "ana@example.com", folderLabel = null),
        ),
    )
private val other =
    library(
        "other",
        "Office Library",
        BridgeLibraryState.Openable(
            BridgeStorageLocation.Dropbox(BridgeDropboxLocation.AppFolder, accountLabel = "bo@example.com", folderLabel = null),
        ),
    )

/** A phone's library always has storage; one without is a bug. */
private val noStorage = library("none", "No Storage Library", BridgeLibraryState.Openable(storage = null))
private val removalStopped = library("stopped", "Half Removed", BridgeLibraryState.DeletionUnfinished("core.error.deletion_unfinished"))

private val nameUnreadable = library("6f1c2a9e-4b7d", null, BridgeLibraryState.NameUnreadable, offersOpen = false)

/** What the welcome's library core was asked, in order, and what it answers. */
private class FakeLibraries(
    var libraries: List<BridgeLibrary>,
) {
    val calls = mutableListOf<String>()
    var unsent = false
    var failure: BridgeException? = null
    var standing = BridgeLibraryStanding(BridgeStandingState.UnsentChanges, lastSynced = null)
    var standingFailure: BridgeException? = null

    private val listingHost =
        object : NoJoinsHost() {
            override suspend fun listLibraries(): BridgeLibraryListing {
                calls += "list"
                return listing(libraries)
            }
        }

    fun model(
        scope: CoroutineScope,
        removalAsks: ReceiveChannel<BridgeLibrary> = Channel(),
        answers: AnswerLine? = null,
    ): WelcomeLibraries {
        val host = answers?.owing(BridgeHostInterface::class.java, listingHost) ?: listingHost
        return WelcomeLibraries(
            scope,
            WelcomeLibrariesCore(listLibraries = host::listLibraries, removals = core(answers)),
            errorDisplay = { DisplayError("Storage refused") },
            onFilesRemain = {},
            removalAsks = removalAsks,
        )
    }

    private fun core(answers: AnswerLine?) =
        LibraryRemovalsCore(
            libraryStanding = { libraryId ->
                answers.reply("libraryStanding", listOf(libraryId)) {
                    calls += "standing $libraryId"
                    standingFailure?.let { throw it }
                    standing
                }
            },
            unsentBeforeRemoval = { libraryId, _ ->
                answers.reply("unsentBeforeRemoval", listOf(libraryId)) {
                    calls += "unsent $libraryId"
                    unsent
                }
            },
            removeOpened = { libraryId, _ ->
                answers.reply("removeOpened", listOf(libraryId)) {
                    calls += "remove $libraryId"
                    remove(libraryId)
                }
            },
            removeUnopenable = { libraryId, _ ->
                answers.reply("removeUnopenable", listOf(libraryId)) {
                    calls += "remove unopenable $libraryId"
                    remove(libraryId)
                }
            },
            finishRemovals = { answers.reply("finishRemovals", emptyList()) { calls += "finish removals" } },
        )

    private fun remove(libraryId: String): BridgeLibraryRemoval {
        failure?.let { throw it }
        libraries = libraries.filter { it.id != libraryId }
        return BridgeLibraryRemoval.Removed
    }

    private suspend fun <T> AnswerLine?.reply(
        name: String,
        arguments: List<Any?>,
        answer: () -> T,
    ): T {
        if (this == null) return answer()
        val result = runCatching(answer)
        return suspendCoroutine { caller ->
            owedByCall(name, arguments) { caller.resumeWith(result) }
        }
    }
}

/** The welcome lists this device's libraries: Remove asks first. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class WelcomeLibrariesTest {
    @get:Rule
    val compose = createComposeRule()

    private val answers = AnswerLine()

    @After
    fun releaseAnswers() = answers.release()

    private fun showLibraries(fake: FakeLibraries) {
        compose.registerIdlingResource(FakeAnswered(answers))
        compose.setContent {
            val scope = rememberCoroutineScope()
            val model = remember { fake.model(scope, answers = answers) }
            LaunchedEffect(model) { model.watch() }
            CompositionLocalProvider(LocalBugReports provides BugReports()) {
                TestTheme {
                    AndroidWelcomeLibrariesContainer(model, onOpen = { fake.calls += "open ${it.id}" }, onAdd = { fake.calls += "add" })
                }
            }
        }
    }

    /** Open the only library's ⋮ menu and choose [item]. */
    private fun chooseFromMenu(item: String) {
        compose.onNodeWithContentDescription("More").performClick()
        compose.onNodeWithText(item).performClick()
    }

    @Test
    fun theListNamesEachLibraryAndNothingElse() {
        showLibraries(FakeLibraries(listOf(synced, other)))

        compose.onNodeWithText("Your libraries").assertIsDisplayed()
        compose.onNodeWithText("Home Library").assertIsDisplayed()
        compose.onNodeWithText("Office Library").assertIsDisplayed()
        compose.onNodeWithText("Dropbox · ana@example.com").assertDoesNotExist()
        compose.onAllNodesWithContentDescription("More").assertCountEquals(2)
    }

    /** A store whose name can't be read is titled by a fixed string with its id under it, offers nothing to open, and can be removed. */
    @Test
    fun aLibraryWhoseNameCantBeReadShowsItsIdUnderAFixedTitle() {
        val fake = FakeLibraries(listOf(synced, nameUnreadable))
        showLibraries(fake)

        compose.onNodeWithText("Library that cannot be read").assertIsDisplayed()
        compose.onNodeWithText("6f1c2a9e-4b7d").assertIsDisplayed()
        compose.onNodeWithText("Library that cannot be read").performClick()
        assertEquals(emptyList<String>(), fake.calls.filter { it.startsWith("open") })
    }

    /** A store whose name can't be read offers Remove… as a button on its row, never a ⋮ menu. */
    @Test
    fun aLibraryWhoseNameCantBeReadOffersRemoveAsAButton() {
        val removed = mutableListOf<String>()
        compose.setContent {
            TestTheme {
                AndroidWelcomeLibraries(
                    list = WelcomeLibrariesList.Loaded(listing(listOf(nameUnreadable))),
                    running = { null },
                    callbacks =
                        WelcomeLibrariesCallbacks(
                            onOpen = {},
                            onDetails = {},
                            onRemove = { removed += it.id },
                            onAdd = {},
                        ),
                )
            }
        }

        compose.onAllNodesWithContentDescription("More").assertCountEquals(0)
        compose.onNodeWithText("Remove…").performClick()
        assertEquals(listOf(nameUnreadable.id), removed)
    }

    /** The row being counted shows what it waits on as words under its name, a spinner where the ⋮ was, and nothing else taps. */
    @Test
    fun aLibraryBeingCountedShowsWhatItWaitsOnInsteadOfItsMenu() {
        val fake = FakeLibraries(listOf(synced, other))
        compose.setContent {
            TestTheme {
                AndroidWelcomeLibraries(
                    list = WelcomeLibrariesList.Loaded(listing(fake.libraries)),
                    running = { RunningRemoval(synced.id, removing = false, opening = null, closing = null) },
                    callbacks =
                        WelcomeLibrariesCallbacks(
                            onOpen = { fake.calls += "open ${it.id}" },
                            onDetails = {},
                            onRemove = {},
                            onAdd = { fake.calls += "add" },
                        ),
                )
            }
        }

        compose.onNodeWithText("Home Library").assertIsDisplayed()
        compose.onNodeWithText("Opening the library…").assertIsDisplayed()
        compose.onAllNodesWithContentDescription("More").assertCountEquals(1)

        compose.onNodeWithText("Office Library").performClick()
        compose.onNodeWithText("Add library").performClick()

        assertEquals(emptyList<String>(), fake.calls)
    }

    @Test
    fun addLibraryIsTheListsLastRow() {
        val fake = FakeLibraries(listOf(synced, other))
        answers.hold("listLibraries")
        showLibraries(fake)
        compose.onNodeWithText("Home Library").assertDoesNotExist()
        assertTrue(answers.handOnHeld("listLibraries"))

        compose.onNodeWithText("Add library").assertIsDisplayed()
        compose.onNodeWithText("Add library").performClick()

        assertEquals(listOf("list", "add"), fake.calls)
    }

    @Test
    fun removeWarnsOfUnsentChangesThenAsksBeforeLeavingIt() {
        val fake = FakeLibraries(listOf(synced))
        fake.unsent = true
        answers.hold("unsentBeforeRemoval")
        answers.hold("removeOpened")
        showLibraries(fake)

        chooseFromMenu("Remove…")

        compose.onNodeWithText("Remove Home Library from this device?").assertDoesNotExist()
        assertTrue(answers.handOnHeld("unsentBeforeRemoval"))
        compose.onNodeWithText("Remove Home Library from this device?").assertIsDisplayed()
        compose.onNodeWithText("Unsent changes will be lost").assertIsDisplayed()
        compose.onNodeWithText("The library will remain in the cloud and on your other devices.").assertIsDisplayed()
        assertEquals(listOf("list", "unsent synced"), fake.calls)

        compose.onNode(hasText("Remove") and hasAnyAncestor(isDialog())).performClick()

        compose.onNodeWithText("Home Library").assertIsDisplayed()
        assertTrue(answers.handOnHeld("removeOpened"))
        compose.onNodeWithText("Home Library").assertDoesNotExist()
        assertEquals(listOf("list", "unsent synced", "remove synced", "list"), fake.calls)
    }

    @Test
    fun nothingUnsentShowsNoWarning() {
        val fake = FakeLibraries(listOf(synced))
        showLibraries(fake)

        chooseFromMenu("Remove…")

        compose.onNodeWithText("Remove Home Library from this device?").assertIsDisplayed()
        compose.onNodeWithText("The library will remain in the cloud and on your other devices.").assertIsDisplayed()
        compose.onNodeWithText("Unsent changes will be lost").assertDoesNotExist()
    }

    /** The library the Libraries screen closed to remove is asked about as it arrives. */
    @Test
    fun theWelcomeAsksToRemoveTheLibraryThatClosedForIt() =
        runBlocking {
            val fake = FakeLibraries(listOf(synced, removalStopped))
            val asks = Channel<BridgeLibrary>(Channel.CONFLATED)
            val model = fake.model(CoroutineScope(Dispatchers.Unconfined), removalAsks = asks)
            val asking = launch(Dispatchers.Unconfined) { model.watch() }

            assertEquals(null, model.removals.pending)
            asks.send(removalStopped)
            assertEquals(PendingRemoval(removalStopped, RemovalLoss.Uncounted), model.removals.pending)
            asking.cancel()
        }

    /** A library that can't open has no count to read, so asking goes straight to the confirmation. */
    @Test
    fun aLibraryThatCantOpenIsNotOpenedToCountButRemovedWithoutOpening() =
        runBlocking {
            val fake = FakeLibraries(listOf(removalStopped))
            val model = fake.model(CoroutineScope(Dispatchers.Unconfined))

            model.removals.askToRemove(removalStopped)

            assertEquals(PendingRemoval(removalStopped, RemovalLoss.Uncounted), model.removals.pending)
            assertEquals(emptyList<String>(), fake.calls)

            model.removals.remove(model.removals.pending!!)

            assertEquals(listOf("remove unopenable stopped", "list"), fake.calls)
            assertEquals(null, model.removals.pending)
        }

    @Test
    fun theConfirmationForALibraryThatCantOpenSaysItsUnsentChangesAreLost() {
        compose.setContent {
            TestTheme {
                RemoveLibraryDialog(
                    library = removalStopped,
                    loss = RemovalLoss.Uncounted,
                    onConfirm = {},
                    onDismiss = {},
                )
            }
        }

        compose.onNodeWithText("Remove Half Removed from this device?").assertIsDisplayed()
        compose.onNodeWithText("Unsent changes will be lost").assertDoesNotExist()
        compose
            .onNodeWithText(
                "This library cannot be opened, so any changes on this device that were not sent are lost. " +
                    "Its copy on this device is deleted; if the library is kept in the cloud, it stays there.",
            ).assertIsDisplayed()
    }

    @Test
    fun cancellingTheConfirmationChangesNothing() {
        val fake = FakeLibraries(listOf(synced))
        showLibraries(fake)

        chooseFromMenu("Remove…")
        compose.onNode(hasText("Cancel") and hasAnyAncestor(isDialog())).performClick()

        compose.onNodeWithText("Home Library").assertIsDisplayed()
        assertEquals(listOf("list", "unsent synced"), fake.calls)
    }

    @Test
    fun aFailedRemovalIsADialogAndRetryRunsItAgain() {
        val fake = FakeLibraries(listOf(synced))
        fake.failure = BridgeException.Diagnostic(BridgeErrorCategory.Keyring, "refused")
        showLibraries(fake)

        chooseFromMenu("Remove…")
        compose.onNode(hasText("Remove") and hasAnyAncestor(isDialog())).performClick()

        compose.onNodeWithText("Could not remove Home Library").assertIsDisplayed()
        compose.onNodeWithText("Storage refused").assertIsDisplayed()

        fake.failure = null
        compose.onNodeWithText("Retry").performClick()

        compose.onNodeWithText("Home Library").assertDoesNotExist()
        assertEquals(listOf("list", "unsent synced", "remove synced", "remove synced", "list"), fake.calls)
    }

    @Test
    fun cancellingAFailedRemovalLeavesTheRowAsItWas() {
        val fake = FakeLibraries(listOf(synced))
        fake.failure = BridgeException.Diagnostic(BridgeErrorCategory.Keyring, "refused")
        showLibraries(fake)

        chooseFromMenu("Remove…")
        compose.onNode(hasText("Remove") and hasAnyAncestor(isDialog())).performClick()
        compose.onNodeWithText("Retry").assertIsDisplayed()

        compose.onNodeWithText("Cancel").performClick()

        compose.onNodeWithText("Retry").assertDoesNotExist()
        compose.onNodeWithText("Home Library").assertIsDisplayed()
        compose.onNodeWithContentDescription("More").assertIsDisplayed()
        assertEquals(listOf("list", "unsent synced", "remove synced"), fake.calls)
    }

    @Test
    fun detailsShowWhatTheReadReturned() =
        runBlocking {
            val fake = FakeLibraries(listOf(synced))
            val moment = Instant.now()
            fake.standing = BridgeLibraryStanding(BridgeStandingState.UnsentChanges, moment)
            val model = fake.model(CoroutineScope(Dispatchers.Unconfined))

            model.removals.showDetails(synced)

            assertEquals(listOf("standing synced"), fake.calls)
            assertEquals(LibraryDetails(synced, StandingRead.Loaded(fake.standing)), model.removals.details)

            model.removals.closeDetails()

            assertEquals(null, model.removals.details)
        }

    /** A library with no storage broke the guarantee a phone's libraries keep: the bug is reported, and its row and sheet say so. */
    @Test
    fun aLibraryWithNoStorageShowsSomethingWentWrongInItsRowAndSheet() {
        showLibraries(FakeLibraries(listOf(noStorage)))

        compose.onAllNodesWithText("Something went wrong.").assertCountEquals(1)

        chooseFromMenu("Details…")
        compose.onAllNodesWithText("Something went wrong.").assertCountEquals(2)
    }

    @Test
    fun aFailedReadShowsItsErrorInTheSheet() =
        runBlocking {
            val fake = FakeLibraries(listOf(synced))
            fake.standingFailure = BridgeException.Diagnostic(BridgeErrorCategory.Keyring, "refused")
            val model = fake.model(CoroutineScope(Dispatchers.Unconfined))

            model.removals.showDetails(synced)

            assertEquals(
                LibraryDetails(synced, StandingRead.Failed(DisplayError("Storage refused"))),
                model.removals.details,
            )
        }

    @Test
    fun theSheetNamesTheLibraryItsStatusAndWhenItLastSynced() {
        val fake = FakeLibraries(listOf(synced))
        fake.standing = BridgeLibraryStanding(BridgeStandingState.UnsentChanges, Instant.now().minusSeconds(7_200))
        answers.hold("libraryStanding")
        showLibraries(fake)

        compose.onNodeWithContentDescription("More").performClick()
        compose.onNodeWithText("Details…").performClick()

        compose.onNodeWithText("Unsent changes").assertDoesNotExist()
        assertTrue(answers.handOnHeld("libraryStanding"))
        compose.onNodeWithText("Unsent changes").assertIsDisplayed()
        compose.onNodeWithText("Status").assertIsDisplayed()
        compose.onNodeWithText("Last synced").assertIsDisplayed()
        // The storage rows sit below the sheet's fold on the test screen.
        compose.onNodeWithText("Provider").assertExists()
    }

    /** An unfinished join this phone can't read is a row with its library's id under a fixed title, and Discard… hands that id on. */
    @Test
    fun anUnreadableJoinShowsItsIdAndOffersToDiscardIt() {
        val fake = FakeLibraries(listOf(synced))
        val discarding = mutableListOf<String>()
        compose.setContent {
            TestTheme {
                AndroidWelcomeLibraries(
                    list = WelcomeLibrariesList.Loaded(listing(fake.libraries)),
                    running = { null },
                    callbacks =
                        WelcomeLibrariesCallbacks(
                            onOpen = {},
                            onDetails = {},
                            onRemove = {},
                            onAdd = {},
                            onDiscardInstallation = { discarding += it },
                        ),
                    unreadableInstallation = "3b9e07d4-51a2",
                )
            }
        }

        compose.onNodeWithText("Unfinished join that cannot be read").assertIsDisplayed()
        compose.onNodeWithText("3b9e07d4-51a2").assertIsDisplayed()
        compose.onNodeWithText("Discard…").performClick()

        assertEquals(listOf("3b9e07d4-51a2"), discarding)
    }

    /** A phone with no library still lists the unreadable join, so it can be discarded. */
    @Test
    fun anUnreadableJoinShowsWithNoLibrary() {
        compose.setContent {
            TestTheme {
                AndroidWelcomeLibraries(
                    list = WelcomeLibrariesList.Loaded(listing(emptyList())),
                    running = { null },
                    callbacks = WelcomeLibrariesCallbacks(onOpen = {}, onDetails = {}, onRemove = {}, onAdd = {}),
                    unreadableInstallation = "3b9e07d4-51a2",
                )
            }
        }

        compose.onNodeWithText("Unfinished join that cannot be read").assertIsDisplayed()
        compose.onNodeWithText("Add library").assertIsDisplayed()
    }

    /** The confirmation says the library in the cloud is untouched; Discard confirms and Cancel leaves it. */
    @Test
    fun theDiscardConfirmationSaysWhatItRemovesAndAsksBeforeDeleting() {
        val answers = mutableListOf<String>()
        compose.setContent {
            TestTheme {
                DiscardInstallationDialog(onConfirm = { answers += "discard" }, onDismiss = { answers += "cancel" })
            }
        }

        compose.onNodeWithText("Discard the unfinished join?").assertIsDisplayed()
        compose
            .onNodeWithText(
                "It did not finish, and this phone cannot read what it saved. Discarding removes it from this phone. " +
                    "The library in the cloud is not touched.",
            ).assertIsDisplayed()
        compose.onNodeWithText("Cancel").performClick()
        compose.onNodeWithText("Discard").performClick()

        assertEquals(listOf("cancel", "discard"), answers)
    }

    @Test
    fun tappingALibraryOpensIt() {
        val fake = FakeLibraries(listOf(synced))
        showLibraries(fake)

        compose.onNodeWithText("Home Library").performClick()

        assertEquals(listOf("list", "open synced"), fake.calls)
    }
}

private fun listing(libraries: List<BridgeLibrary>) =
    BridgeLibraryListing(libraries = libraries, hasLibraries = libraries.isNotEmpty(), activeNeighbors = null)
