package fm.bae.app.session

import android.content.Context
import androidx.compose.runtime.State
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.ScreenFailure
import fm.bae.app.data.LibraryLoading
import fm.bae.app.displayError
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeSetupProgress
import uniffi.bae_bridge_shared.BridgeStoredAt

/** Lifecycle state for the app root. */
sealed interface AppScreen {
    /** A call in flight, whose screen shows how far it has come. */
    sealed interface InProgress : AppScreen

    /** What the screen waits on, which it names: [work]. */
    data class Loading(
        val work: LoadingWork,
    ) : InProgress

    /** What a loading screen waits on before any step of it runs. */
    enum class LoadingWork {
        /** Reading which libraries this device holds. */
        FINDING_LIBRARIES,

        /** A library opening. */
        OPENING,

        /** The open library closing. */
        CLOSING,

        /** The open library being removed from this device. */
        REMOVING,
    }

    /** A library opening by id, whose [steps] the screen draws once the open runs one. */
    data class Opening(
        val steps: LatestSource<BridgeOpenProgress>,
    ) : InProgress

    /** Finishing removals an earlier run left unfinished, whose [steps] count the removals as they finish. */
    data class FinishingRemovals(
        val steps: LatestSource<BridgeSetupProgress>,
    ) : InProgress

    /**
     * The open library closing, or being removed, as [work] names it, whose
     * [steps] the screen shows as they run.
     */
    data class Closing(
        val steps: LatestSource<BridgeClosingProgress>,
        val work: LoadingWork,
    ) : InProgress

    data object Onboarding : AppScreen

    /**
     * A device reset loading its library again [from] where it is stored; [status] is
     * where it stands, null before its first report, which only what shows it
     * reads, so a new report changes no screen; and [steps] the counted step it
     * runs, which the stream hands the screen; null before the reset starts.
     */
    data class Resetting(
        val status: State<BridgeBootstrapStatus?>,
        val steps: LatestSource<BridgeBootstrapStep>?,
        val from: BridgeStoredAt,
    ) : InProgress

    data class LibraryOpen(
        val session: OpenLibrary,
    ) : AppScreen

    /**
     * A library that didn't open, or can't sync, and the one call that
     * recovers it: resetting this device, restoring it with the person's
     * current restore code, finishing either when it stopped partway, or
     * finishing its removal.
     */
    sealed interface Recovery : AppScreen {
        val libraryId: String
    }

    /**
     * bae can't open this device's copy as it is, because its data is
     * damaged and the library has storage, or because sync found another
     * installation in this device's place. Resetting loads the library again
     * [from] where it is stored, under a new device id. [error] is why the open or the
     * last reset failed; none after the person cancelled a reset, or when the
     * Sync page offered the reset.
     */
    data class ResetOffered(
        override val libraryId: String,
        val from: BridgeStoredAt,
        val error: ScreenFailure?,
    ) : Recovery

    /**
     * Another of the person's devices replaced their keys, so this copy can't
     * send. The library is closed and the person restores it with their
     * current restore code, which registers this device again. The screen says
     * [warning], what the restore does to this copy.
     */
    data class RestoreOffered(
        override val libraryId: String,
        val warning: BridgeMessage,
    ) : Recovery

    /**
     * A reset of this device's copy of the library stopped partway, and
     * finishing it failed; finishing tries again, and the library opens once
     * it finishes. The reset loads the library [from] where it is stored.
     * [error] is why the last attempt failed.
     */
    data class ResetUnfinished(
        override val libraryId: String,
        val from: BridgeStoredAt,
        val error: ScreenFailure?,
    ) : Recovery

    /**
     * A restore of this device's copy of the library stopped partway, and
     * [finishing] is where the open that finishes it from what core kept
     * stands. Once it stopped, the person's current restore code finishes it
     * too, and the library opens once it finishes.
     */
    data class RestoreUnfinished(
        override val libraryId: String,
        val finishing: RestoreFinishing,
    ) : Recovery

    /**
     * Removing the library from this device stopped partway, after this
     * device began leaving it; it never opens again, and finishing the
     * removal ends it. [error] is why the last attempt failed.
     */
    data class DeletionUnfinished(
        override val libraryId: String,
        val error: ScreenFailure?,
    ) : Recovery

    /**
     * A library left its store, but this device's files for it remain, from
     * this run or an earlier one; finishing deletes them. [error] is why the
     * last attempt stopped, none when core says it has nothing to show, and
     * [canRetry] whether core says finishing again can succeed.
     */
    data class RemovalIncomplete(
        val error: DisplayError?,
        val canRetry: Boolean,
    ) : AppScreen

    data class Failed(
        val failure: ScreenFailure,
    ) : AppScreen

    companion object {
        /**
         * The screen the app shows after a failed open of [libraryId], one for each [offer]. When core says a reset
         * loads the library again, it is the reset offer, in place of Retry. When a removal stopped partway, it is the
         * screen that finishes the removal. Otherwise it is [open], the library still open when the open was a switch,
         * whose snackbar shows the failure, or else the failure as [shown].
         */
        fun openFailed(
            libraryId: String,
            offer: OpenFailureOffer,
            shown: DisplayError,
            open: OpenLibrary?,
        ): AppScreen =
            when (offer) {
                is OpenFailureOffer.Reset -> {
                    ResetOffered(libraryId, offer.from, ScreenFailure(FailedStep.LibraryOpen(libraryId), shown))
                }

                OpenFailureOffer.FinishRemoval -> {
                    DeletionUnfinished(libraryId, error = null)
                }

                OpenFailureOffer.Nothing -> {
                    open?.let(::LibraryOpen) ?: Failed(ScreenFailure(FailedStep.LibraryOpen(libraryId), shown))
                }
            }
    }
}

/** Where finishing a restore of this device's copy of a library stands, which core runs as the app opens it. */
sealed interface RestoreFinishing {
    /** The open that [loading] follows finishes it. */
    class Running(
        val loading: LibraryLoading,
    ) : RestoreFinishing

    /** It stopped with [error]. */
    class Stopped(
        val error: BridgeException,
    ) : RestoreFinishing
}

/**
 * What the app offers after a failed open that it shows, as the case of [BridgeOpenException] says. A reset or
 * restore that core could not finish has no offer: a screen of its own finishes it.
 */
sealed interface OpenFailureOffer {
    /** A reset loads the library again [from] where it is stored, so the app offers it in place of Retry. */
    data class Reset(
        val from: BridgeStoredAt,
    ) : OpenFailureOffer

    /** A removal stopped partway, so the app offers finishing it. */
    data object FinishRemoval : OpenFailureOffer

    /** Core names nothing that recovers the library. */
    data object Nothing : OpenFailureOffer
}

/** The screen that finishes deleting the files [removal] left on this device. */
fun Context.removalIncomplete(removal: BridgeUnfinishedRemoval) =
    AppScreen.RemovalIncomplete(displayError(removal.error), removal.canRetry)
