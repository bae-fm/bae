package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreAnswered
import fm.bae.app.CoreWaits
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.LocalCoreWaits
import fm.bae.app.MARA_ARTIST
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.activity.SessionPictures
import fm.bae.app.core.LibraryOnCore
import fm.bae.app.core.assertWithinBudget
import fm.bae.app.core.counting
import fm.bae.app.core.requireShown
import fm.bae.app.core.waitUntilShown
import fm.bae.app.playback.FakeMergePreviewSubscription
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.work.Interaction
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgePeopleInterface
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.MergePreviewSubscription
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import java.util.concurrent.atomic.AtomicBoolean

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "en-rUS-w411dp-h914dp")
class PersonMergeDialogTest {
    @get:Rule
    val compose = createComposeRule()

    @get:Rule
    val folder = TemporaryFolder()

    private val waits = CoreWaits()
    private val showPerson = mutableStateOf(true)
    private lateinit var library: LibraryOnCore

    @Before
    fun openTheLibrary() {
        library = LibraryOnCore(folder, FIXTURE, waits, ::failFirstPreview)
        compose.registerIdlingResource(CoreAnswered(waits))
    }

    @After
    fun closeTheLibrary() {
        if (!::library.isInitialized) return
        try {
            compose.runOnIdle { showPerson.value = false }
            compose.waitForIdle()
        } finally {
            library.close()
        }
    }

    @Test
    fun retryShowsThePreviewCoreReads() {
        showThePerson()
        compose.onNodeWithContentDescription("More").performClick()
        compose.onNodeWithText("Merge…").performClick()
        compose.onNode(hasSetTextAction()).performTextInput(HARBOR_ARTIST.substringBefore(' '))
        compose.waitUntilShown(HARBOR_ARTIST)
        compose.onNodeWithText(HARBOR_ARTIST).performClick()
        compose.waitUntilShown(READ_FAILURE)
        compose.requireShown("Details")
        compose.onNodeWithText(MERGED_ALBUMS).assertDoesNotExist()

        val counter =
            compose.counting {
                compose.onNodeWithText("Retry").performClick()
                compose.waitUntilShown(MERGED_ALBUMS)
            }

        compose.requireShown("Merge $MARA_ARTIST and $HARBOR_ARTIST?")
        compose.onNodeWithText(READ_FAILURE).assertDoesNotExist()
        compose.onNodeWithText("Retry").assertDoesNotExist()
        assertWithinBudget(Interaction.RETRY_MERGE_PREVIEW, counter)
    }

    private fun showThePerson() {
        val session = library.session
        val personId =
            runBlocking {
                session.appHandle.peopleArea.subscribeListView(BridgePeopleList.ArtistSearch(MARA_ARTIST), 0u, 0u).use {
                    (it.next().rows as BridgePeopleListRows.ArtistSearch)
                        .rows
                        .single()
                        .artist.personId
                }
            }
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalCoreWaits provides waits) {
                    if (showPerson.value) {
                        SessionPictures(session) {
                            PersonScreen(
                                session = session,
                                personId = personId,
                                onBack = {},
                                backLabel = "Back to library",
                                opens = PersonOpens({}, {}, {}),
                                onSeeAll = {},
                            )
                        }
                    }
                }
            }
        }
        compose.waitUntilShown(MARA_ARTIST)
    }

    private fun failFirstPreview(handle: OpenLibraryHandle): OpenLibraryHandle {
        val people = handle.peopleArea
        return object : OpenLibraryHandle by handle {
            override val peopleArea: BridgePeopleInterface =
                object : BridgePeopleInterface by people {
                    private val firstRead = AtomicBoolean(true)

                    override fun subscribeMergePreview(
                        firstId: String,
                        secondId: String,
                    ): MergePreviewSubscription =
                        if (firstRead.getAndSet(false)) {
                            FakeMergePreviewSubscription().apply {
                                pulls.fail(BridgeException.Diagnostic(BridgeErrorCategory.DatabaseBusy, "database is busy"))
                            }
                        } else {
                            people.subscribeMergePreview(firstId, secondId)
                        }
                }
        }
    }

    private companion object {
        const val READ_FAILURE = "Something went wrong reading your library."

        /** The albums the preview's merged card counts: one of each person's in [FIXTURE]. */
        const val MERGED_ALBUMS = "2"
        val FIXTURE =
            """
            {
              "albums": [
                {"title": "Copper Thimble Ledger", "artists": ["$MARA_ARTIST"], "tracks": ["Copper Thread at Furnace Nine"]},
                {"title": "Night Kettle Ferry", "artists": ["$HARBOR_ARTIST"], "tracks": ["Orchard at Kiln Six"]}
              ],
              "playlists": [],
              "works": []
            }
            """.trimIndent()
    }
}
