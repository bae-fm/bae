package fm.bae.app.ui.onboarding

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.ui.components.AndroidQRScanner
import fm.bae.app.ui.work.countsLayout

/** The code step: the camera while [scanning], else the screen to type or scan a code. */
@Composable
internal fun EnterCodeStep(
    flow: OnboardingFlow,
    step: OnboardingStep.EnterCode,
    scanning: Boolean,
    onScanning: (Boolean) -> Unit,
    requestScan: () -> Unit,
    libraries: WelcomeLibrariesView?,
    modifier: Modifier = Modifier,
) {
    if (scanning) {
        AndroidQRScanner(
            onScanned = { code ->
                onScanning(false)
                flow.enter(step, code, CodeSource.SCANNED)
            },
            onDismiss = { onScanning(false) },
            modifier = modifier.countsLayout("EnterCodeStep"),
        )
    } else {
        val text = codeScreenText(step.entry)
        // The welcome screen leaves Back to the system.
        text?.let { BackHandler(onBack = it.onBack) }
        CodeScreen(
            flow = flow,
            step = step,
            text = text,
            onScan = requestScan,
            libraries = libraries,
            modifier = modifier.countsLayout("EnterCodeStep"),
        )
    }
}
