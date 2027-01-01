package fm.bae.app

import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeResetWords

/**
 * The step of bringing a library up that failed. A failure screen titles the
 * failure by its step's [title], in the shared catalog's words. A launch
 * step says what is wrong and what the person can do in a line under the
 * title, since no button can run the launch again; every other step's title
 * says what failed and its screen's button is the fix.
 */
sealed class FailedStep(
    val title: BridgeMessage,
    val lineKey: String?,
) {
    /** A step whose title has the catalog key [titleKey]. */
    constructor(titleKey: String, lineKey: String?) : this(BridgeMessage(titleKey, emptyList()), lineKey)

    /** Starting the TLS stack, bae's directory or the host at launch. */
    data object Startup : FailedStep("ui.load_error.startup.title", "ui.load_error.startup.line")

    /** Opening the keystore every library's keys are kept in. */
    data object SecureStorage : FailedStep("ui.load_error.secure_storage.title", "ui.load_error.secure_storage.line")

    /** Reading which libraries are on this device, which Retry reads again. */
    data object LibraryList : FailedStep("ui.load_error.library_list.title", null)

    /** Opening the library [libraryId], which Retry opens again. */
    data class LibraryOpen(
        val libraryId: String,
    ) : FailedStep("ui.load_error.library_open.title", null)

    /**
     * Resetting this device's copy of a library. [failed] is its title, which names where the reset loads the library
     * from. The reset shows [notice] once the library opens: core's word on what a reset of
     * a copy behind another installation did not keep, null for a reset the person chose. [offersSignIn] says
     * whether the failure offers Sign in again: the provider refused the sign-in the reset started from.
     */
    data class DeviceReset(
        val failed: BridgeMessage,
        val notice: DisplayError?,
        val offersSignIn: Boolean,
    ) : FailedStep(failed, null)

    /** Removing a library from this device. */
    data object Removal : FailedStep("ui.load_error.removal.title", null)
}

/**
 * A failure a screen shows: the step that failed and its error, none when
 * core says the failure has nothing to show — a launch step that was
 * cancelled still stopped the launch.
 */
data class ScreenFailure(
    val step: FailedStep,
    val error: DisplayError?,
) {
    /** Whether the screen of this failure offers Sign in again. */
    val offersSignIn: Boolean get() = step is FailedStep.DeviceReset && step.offersSignIn

    /** The notice the failed reset was to show once the library opened; null for a failure of another step. */
    val resetNotice: DisplayError? get() = (step as? FailedStep.DeviceReset)?.notice

    /**
     * The line that names the provider this device is signed out of, the error's own, which the screen shows under
     * the title where it offers Sign in again; null where it doesn't.
     */
    val signedOutLine: String? get() = if (offersSignIn) error?.line else null

    companion object {
        /**
         * The reset that [error] failed, whose words are [words] and which was to show [notice], and which offers
         * Sign in again when core failed it as [BridgeErrorCategory.SignedOut]; null when core says the error has
         * nothing to show: a cancellation.
         */
        fun resetFailed(
            error: BridgeException,
            errors: ErrorDisplays,
            words: BridgeResetWords,
            notice: DisplayError?,
        ): ScreenFailure? {
            val offersSignIn = (error as? BridgeException.Diagnostic)?.category is BridgeErrorCategory.SignedOut
            return errors
                .display(
                    error,
                )?.let { ScreenFailure(FailedStep.DeviceReset(words.failed, notice, offersSignIn), it) }
        }
    }
}

/** A bridge launch step that stopped the app, and its error. */
data class StartupError(
    val step: FailedStep,
    val error: BridgeException,
)
