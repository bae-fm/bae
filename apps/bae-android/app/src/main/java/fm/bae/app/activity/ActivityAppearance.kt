package fm.bae.app.activity

import android.graphics.drawable.ColorDrawable
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.glance.appwidget.updateAll
import fm.bae.app.session.NowPlayingWidget
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.LocalAppearanceStore

/**
 * What the activity does for the chosen appearance, placed once under the root [BaeTheme]: the window draws the
 * theme's background and the bars' icons follow its mode, and the home-screen widget redraws with the same look.
 */
@Composable
fun ActivityAppearance() {
    val context = LocalContext.current
    val activity = LocalView.current.context as ComponentActivity
    val preferences by LocalAppearanceStore.current.preferences.collectAsState()
    val background = MaterialTheme.colorScheme.background
    val isDark = BaeTheme.isDark
    LaunchedEffect(preferences) { NowPlayingWidget().updateAll(context.applicationContext) }
    SideEffect {
        activity.window.setBackgroundDrawable(ColorDrawable(background.toArgb()))
        // The app draws edge to edge on every release, as Android 15 and
        // later require: the bars are clear over the window's background,
        // with icons dark or light for the chosen appearance.
        val bars = SystemBarStyle.auto(Color.Transparent.toArgb(), Color.Transparent.toArgb()) { isDark }
        activity.enableEdgeToEdge(statusBarStyle = bars, navigationBarStyle = bars)
    }
}
