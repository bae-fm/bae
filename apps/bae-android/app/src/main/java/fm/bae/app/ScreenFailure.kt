package fm.bae.app

import uniffi.bae_bridge_shared.BridgeException

/**
 * The step of bringing a library up that failed. A failure screen titles the
 * failure by its step through shared `ui.load_error` catalog keys. A launch
 * step says what is wrong and what the person can do in a line under the
 * title, since no button can run the launch again; every other step's title
 * says what failed and its screen's button is the fix.
 */
sealed class FailedStep(
    val titleKey: String,
    val lineKey: String?,
) {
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
     * Resetting this device's copy of a library, which shows [notice] once it opens: core's word on what a reset of
     * a copy behind another installation did not keep, null for a reset the person chose.
     */
    data class DeviceReset(
        val notice: DisplayError?,
    ) : FailedStep("ui.load_error.device_reset.title", null)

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
    companion object {
        /**
         * The reset that [error] failed, which was to show [notice]; null when core says the error has nothing to
         * show: a cancellation.
         */
        fun resetFailed(
            error: BridgeException,
            errors: ErrorDisplays,
            notice: DisplayError?,
        ): ScreenFailure? = errors.display(error)?.let { ScreenFailure(FailedStep.DeviceReset(notice), it) }
    }
}

/** A bridge launch step that stopped the app, and its error. */
data class StartupError(
    val step: FailedStep,
    val error: BridgeException,
)
