package fm.bae.app.shots

import fm.bae.app.ui.welcome.SCENE_UNREADABLE_JOIN
import fm.bae.app.ui.welcome.WelcomeLibrariesSceneContent
import fm.bae.app.ui.welcome.sceneLeavingRemoval
import org.junit.Test
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState

/** The component shots of `AndroidWelcomeLibraryList`, one for each row of its preview. */
class AndroidWelcomeLibraryListShots : BaeBoardShot() {
    @Test
    fun androidComponentWelcomeLibraryListOpen() =
        component("android.component.welcome-library-list.open") {
            InsideScreenEdges { WelcomeLibrariesSceneContent(onAdd = {}) }
        }

    @Test
    fun androidComponentWelcomeLibraryListRemoving() =
        component("android.component.welcome-library-list.removing", enterMillis = SPINNER_ARC_MILLIS) {
            InsideScreenEdges { WelcomeLibrariesSceneContent(onAdd = {}, running = sceneLeavingRemoval()) }
        }

    @Test
    fun androidComponentWelcomeLibraryListUnreadable() =
        component("android.component.welcome-library-list.unreadable") {
            InsideScreenEdges { WelcomeLibrariesSceneContent(onAdd = {}, extra = listOf(nameUnreadable)) }
        }

    @Test
    fun androidComponentWelcomeLibraryListDamagedJoin() =
        component("android.component.welcome-library-list.damaged-join") {
            InsideScreenEdges { WelcomeLibrariesSceneContent(onAdd = {}, unreadableInstallation = SCENE_UNREADABLE_JOIN) }
        }
}

/** A library whose name bae cannot read: the welcome lists it by its id. */
internal val nameUnreadable =
    BridgeLibrary(
        id = "6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14",
        name = null,
        path = "/libraries/6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14",
        state = BridgeLibraryState.NameUnreadable,
        isActive = false,
        offersOpen = false,
    )
