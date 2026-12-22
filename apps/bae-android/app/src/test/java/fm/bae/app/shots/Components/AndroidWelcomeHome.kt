package fm.bae.app.shots

import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.welcome.AndroidWelcomeHome
import fm.bae.app.ui.welcome.WelcomeDamagedJoinScene
import fm.bae.app.ui.welcome.WelcomeLibrariesScene
import fm.bae.app.ui.welcome.WelcomeLibrariesSceneContent
import fm.bae.app.ui.welcome.WelcomeLibrariesView
import fm.bae.app.ui.welcome.WelcomeRemovingScene
import org.junit.Test

/** The component shots of `AndroidWelcomeHome`, one for each row of its preview. */
class AndroidWelcomeHomeShots : BaeBoardShot() {
    @Test
    fun androidComponentWelcomeHomeLibraries() =
        shot("android.component.welcome-home.libraries") { ScreenScene { WelcomeLibrariesScene() } }

    @Test
    fun androidComponentWelcomeHomeEmpty() = shot("android.component.welcome-home.empty") { ScreenScene { AndroidWelcomeHome() } }

    @Test
    fun androidComponentWelcomeHomeChildren() =
        shot("android.component.welcome-home.children") {
            ScreenScene {
                AndroidWelcomeHome(
                    libraries = WelcomeLibrariesView(listed = { true }) { onAdd -> WelcomeLibrariesSceneContent(onAdd) },
                    savedCodes = { PreviewSlot("Content", style = ThemeText.body.style) },
                )
            }
        }

    @Test
    fun androidComponentWelcomeHomeRemoving() =
        shot("android.component.welcome-home.removing", enterMillis = SPINNER_ARC_MILLIS) { ScreenScene { WelcomeRemovingScene() } }

    @Test
    fun androidComponentWelcomeHomeUnreadable() =
        shot("android.component.welcome-home.unreadable") {
            ScreenScene {
                AndroidWelcomeHome(
                    libraries =
                        WelcomeLibrariesView(
                            listed = { true },
                        ) { onAdd -> WelcomeLibrariesSceneContent(onAdd, extra = listOf(nameUnreadable)) },
                )
            }
        }

    @Test
    fun androidComponentWelcomeHomeDamagedJoin() =
        shot("android.component.welcome-home.damaged-join") { ScreenScene { WelcomeDamagedJoinScene() } }
}
