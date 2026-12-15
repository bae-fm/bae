package fm.bae.app.shots

import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.onboarding.AndroidWelcomeHome
import fm.bae.app.ui.onboarding.WelcomeDamagedJoinScene
import fm.bae.app.ui.onboarding.WelcomeLibrariesScene
import fm.bae.app.ui.onboarding.WelcomeLibrariesSceneContent
import fm.bae.app.ui.onboarding.WelcomeLibrariesView
import fm.bae.app.ui.onboarding.WelcomeRemovingScene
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
