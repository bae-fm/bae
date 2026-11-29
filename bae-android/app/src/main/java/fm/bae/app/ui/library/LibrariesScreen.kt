package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.LibraryListing
import fm.bae.app.R
import fm.bae.app.title
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.isUnopenableListing
import fm.bae.app.ui.settings.libraryDetail
import kotlinx.coroutines.flow.StateFlow
import uniffi.bae_bridge.BridgeLibrary

/**
 * The Libraries screen, from the library screen's ⋮ menu: each library on
 * this device with its provider and account, the open one chosen. A tap on
 * another opens it in place of the open one.
 */
@Composable
internal fun LibrariesScreen(
    libraries: StateFlow<LibraryListing>,
    onBack: () -> Unit,
    backLabel: String,
    onReloadLibraries: () -> Unit,
    onSwitchLibrary: (BridgeLibrary) -> Unit,
) {
    val listing by libraries.collectAsState()
    AndroidScreen(
        title = stringResource(R.string.libraries_title),
        onBack = onBack,
        backLabel = backLabel,
        modifier = Modifier.fillMaxSize(),
    ) {
        Column(modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            LibrariesList(
                listing = listing,
                onReloadLibraries = onReloadLibraries,
                onSwitchLibrary = onSwitchLibrary,
            )
        }
    }
}

/**
 * The libraries under the top bar, or why they could not be listed, with
 * Retry when it can help; nothing until the first listing ends.
 */
@Composable
internal fun LibrariesList(
    listing: LibraryListing,
    onReloadLibraries: () -> Unit,
    onSwitchLibrary: (BridgeLibrary) -> Unit,
) {
    val area = Modifier.fillMaxWidth().padding(ThemeSpace.edge)
    when (listing) {
        LibraryListing.Unlisted -> {
            Unit
        }

        is LibraryListing.Listed -> {
            AndroidCard(modifier = area) {
                listing.listing.libraries.forEach { library ->
                    LibraryRow(library = library, onSwitchLibrary = onSwitchLibrary)
                }
            }
        }

        is LibraryListing.Failed -> {
            Column(modifier = area) {
                ReadFailure(
                    error =
                        DisplayError(
                            stringResource(R.string.settings_libraries_load_failed),
                            listing.error.detail,
                            listing.error.offersRetry,
                        ),
                    onRetry = onReloadLibraries,
                )
            }
        }
    }
}

/**
 * One library: its name over its provider and account, or why it doesn't
 * open. The open library is chosen and offers nothing; a library whose
 * settings or name can't be read offers nothing either.
 */
@Composable
private fun LibraryRow(
    library: BridgeLibrary,
    onSwitchLibrary: (BridgeLibrary) -> Unit,
) {
    val isActive = library.isActive
    val detail = libraryDetail(library)
    AndroidRow(
        title = library.title(),
        subtitle = detail.text,
        tone = detail.tone,
        selected = isActive,
        // One whose reset or restore stopped partway opens to finish it.
        onClick =
            if (!isActive && !library.state.isUnopenableListing()) {
                { onSwitchLibrary(library) }
            } else {
                null
            },
    )
}
