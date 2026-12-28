package fm.bae.app.ui.welcome

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.only
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge.BridgeClosingStep
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_shared.BridgeDropboxLocation
import uniffi.bae_bridge_shared.BridgeStorageLocation

/**
 * The welcome on a phone that holds a synced library and one that was never
 * synced, for the `welcome-libraries` screenshot scene.
 */
@Composable
fun WelcomeLibrariesScene() {
    AndroidWelcomeHome(
        libraries = WelcomeLibrariesView(listed = { true }) { onAdd -> WelcomeLibrariesSceneContent(onAdd) },
        modifier = Modifier.countsLayout("WelcomeLibrariesScene"),
    )
}

/**
 * The same welcome while the synced library is being removed and is at its
 * leaving step, for the `welcome-removing` screenshot scene.
 */
@Composable
fun WelcomeRemovingScene() {
    AndroidWelcomeHome(
        libraries =
            WelcomeLibrariesView(
                listed = { true },
            ) { onAdd -> WelcomeLibrariesSceneContent(onAdd, sceneLeavingRemoval()) },
        modifier = Modifier.countsLayout("WelcomeRemovingScene"),
    )
}

/** The removal of the scenes' synced library, at its step that leaves the library. */
fun sceneLeavingRemoval() =
    RunningRemoval(
        libraryId = "lib-1",
        removing = true,
        opening = null,
        closing =
            LatestStream
                .closingSteps(
                    BridgeClosingProgress(
                        BridgeClosingStep.LEAVING_LIBRARY,
                        "core.library.closing_step.leaving_library",
                        null,
                    ),
                ).only,
    )

/** The library whose unfinished join the damaged-join screenshot scenes show as unreadable. */
const val SCENE_UNREADABLE_JOIN = "3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81"

/**
 * The same welcome with an unfinished join this phone can't read after the
 * libraries, for the `welcome-libraries-damaged-join` screenshot scenes.
 */
@Composable
fun WelcomeDamagedJoinScene() {
    AndroidWelcomeHome(
        libraries =
            WelcomeLibrariesView(listed = { true }) { onAdd ->
                WelcomeLibrariesSceneContent(onAdd, unreadableInstallation = SCENE_UNREADABLE_JOIN)
            },
        modifier = Modifier.countsLayout("WelcomeDamagedJoinScene"),
    )
}

/**
 * The scenes' list of a synced library and one that was never synced, then the
 * [extra] libraries, with the [running] removal and the
 * [unreadableInstallation] it is given.
 */
@Composable
fun WelcomeLibrariesSceneContent(
    onAdd: () -> Unit,
    running: RunningRemoval? = null,
    unreadableInstallation: String? = null,
    extra: List<BridgeLibrary> = emptyList(),
) {
    val dropbox =
        BridgeLibraryState.Openable(
            storage =
                BridgeStorageLocation.Dropbox(
                    location = BridgeDropboxLocation.AppFolder,
                    accountLabel = "name@example.com",
                    folderLabel = null,
                ),
        )
    AndroidWelcomeLibraryList(
        list =
            WelcomeLibrariesList.Loaded(
                BridgeLibraryListing(
                    libraries =
                        listOf(
                            BridgeLibrary(
                                "lib-1",
                                "Home music",
                                "/tmp/lib-1",
                                dropbox,
                                isActive = false,
                                offersOpen = true,
                            ),
                            PreviewData.library(id = "lib-2", name = "Odile’s records", isActive = false),
                        ) + extra,
                    hasLibraries = true,
                    activeNeighbors = null,
                ),
            ),
        running = { running },
        callbacks =
            WelcomeLibrariesCallbacks(
                onOpen = {},
                onDetails = {},
                onRemove = {},
                onAdd = onAdd,
            ),
        unreadableInstallation = unreadableInstallation,
        modifier = Modifier.countsLayout("WelcomeLibrariesSceneContent"),
    )
}
