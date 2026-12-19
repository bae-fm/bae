package fm.bae.app.shots

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.ButtonAlign
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.ButtonTone
import org.junit.Test

/** The component shots of `AndroidButton`, one for each row of its preview. */
class AndroidButtonShots : BaeBoardShot() {
    @Test
    fun androidComponentButtonFilled() = component("android.component.button.filled") { JoinButton() }

    @Test
    fun androidComponentButtonOutlined() = component("android.component.button.outlined") { JoinButton(ButtonKind.OUTLINED) }

    @Test
    fun androidComponentButtonText() = component("android.component.button.text") { JoinButton(ButtonKind.TEXT) }

    @Test
    fun androidComponentButtonDestructive() =
        component("android.component.button.destructive") { JoinButton(tone = ButtonTone.DESTRUCTIVE) }

    @Test
    fun androidComponentButtonOff() = component("android.component.button.off") { JoinButton(enabled = false) }

    @Test
    fun androidComponentButtonLarge() = component("android.component.button.large") { JoinButton(large = true) }

    @Test
    fun androidComponentButtonUnderText() =
        component("android.component.button.under-text") {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
                Text(
                    "They will use your key.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                AndroidButton(onClick = {}, kind = ButtonKind.TEXT, alignTo = ButtonAlign.TEXT) { Text("Use their own key instead") }
            }
        }

    @Test
    fun androidComponentButtonUnderAField() =
        component("android.component.button.under-a-field") {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
                AndroidTextField(value = "AKIAEXAMPLEKEY", onValueChange = {}, label = "Access key ID")
                AndroidButton(onClick = {}, kind = ButtonKind.TEXT, alignTo = ButtonAlign.FIELD) { Text("Use my key instead") }
            }
        }

    @Test
    fun androidComponentButtonWithIcon() =
        component("android.component.button.with-icon") {
            AndroidButton(onClick = {}, icon = SymbolIcons.Keep) { Text("Pin") }
        }

    @Test
    fun androidComponentButtonTonal() = component("android.component.button.tonal") { JoinButton(ButtonKind.TONAL) }

    @Test
    fun androidComponentButtonTonalOnTheStage() =
        component("android.component.button.tonal-on-the-stage") {
            Box(Modifier.background(BaeTheme.colors.backdrop).padding(8.dp)) { JoinButton(ButtonKind.TONAL, stage = true) }
        }

    @Test
    fun androidComponentButtonInverse() =
        component("android.component.button.inverse") {
            Box(
                Modifier
                    .background(
                        MaterialTheme.colorScheme.inverseSurface,
                        RoundedCornerShape(4.dp),
                    ).padding(horizontal = ThemeSpace.related),
            ) {
                JoinButton(ButtonKind.TEXT, tone = ButtonTone.INVERSE)
            }
        }

    @Test
    fun androidComponentButtonSmall() = component("android.component.button.small") { JoinButton(small = true) }

    @Test
    fun androidComponentButtonMenu() = component("android.component.button.menu") { JoinButton(menu = true) }

    @Test
    fun androidComponentButtonNeutral() =
        component("android.component.button.neutral") { JoinButton(ButtonKind.TEXT, tone = ButtonTone.NEUTRAL) }
}

@Composable
private fun JoinButton(
    kind: ButtonKind = ButtonKind.FILLED,
    tone: ButtonTone = ButtonTone.DEFAULT,
    large: Boolean = false,
    enabled: Boolean = true,
    stage: Boolean = false,
    small: Boolean = false,
    menu: Boolean = false,
) = AndroidButton(
    onClick = {},
    modifier = if (large) Modifier.fillMaxWidth() else Modifier,
    kind = kind,
    tone = tone,
    large = large,
    enabled = enabled,
    stage = stage,
    small = small,
    menu = menu,
) { Text("Join library") }
