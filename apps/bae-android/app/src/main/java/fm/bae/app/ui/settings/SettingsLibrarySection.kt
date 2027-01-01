package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.DisplayError
import fm.bae.app.LocalBugReports
import fm.bae.app.coreString
import fm.bae.app.data.LibraryWithoutStorage
import fm.bae.app.localizedLine
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState

/** A failed read where its rows would be, with Retry when it can help. */
@Composable
fun ReadFailure(
    error: DisplayError,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
    look: NoticeLook = NoticeLook.FILLED,
) {
    AndroidNotice(
        error,
        look = look,
        action = error.retryAction(onClick = onRetry),
        modifier = modifier.countsLayout("ReadFailure"),
    )
}

/**
 * The line under a library's name: its provider and account, or why it doesn't
 * open: its settings can't be read, a reset or restore of this device's copy
 * stopped partway, or removing it from this device stopped partway. A library
 * with no storage, which a phone never has, is a reported bug, said in place.
 */
@Composable
fun libraryDetail(library: BridgeLibrary): LibraryDetail {
    val context = LocalContext.current
    return when (val state = library.state) {
        is BridgeLibraryState.Openable -> {
            val storage = state.storage
            if (storage == null) {
                val bugs = LocalBugReports.current
                LaunchedEffect(state) { bugs.reportShownInPlace("show a library's storage", LibraryWithoutStorage()) }
                LibraryDetail(context.coreString("core.error.category.internal"), StatusTone.DANGER)
            } else {
                LibraryDetail(storageLocationLabel(storage), tone = null)
            }
        }

        is BridgeLibraryState.Unreadable -> {
            val line =
                checkNotNull(context.localizedLine(state.error)) {
                    "unreadable settings are a diagnostic, never a cancellation"
                }
            LibraryDetail(line, StatusTone.DANGER)
        }

        is BridgeLibraryState.NameUnreadable -> {
            LibraryDetail(library.id, tone = null)
        }

        is BridgeLibraryState.ResetUnfinished -> {
            LibraryDetail(context.coreString(state.line), StatusTone.DANGER)
        }

        is BridgeLibraryState.RestoreUnfinished -> {
            LibraryDetail(
                context.coreString(state.lineKey),
                StatusTone.DANGER,
            )
        }

        is BridgeLibraryState.DeletionUnfinished -> {
            LibraryDetail(
                context.coreString(state.lineKey),
                StatusTone.DANGER,
            )
        }
    }
}

/** The line a library row shows under its name, and the tone it is in. */
data class LibraryDetail(
    val text: String,
    val tone: StatusTone?,
)
