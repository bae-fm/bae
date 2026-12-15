package fm.bae.app.ui.onboarding

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.title
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidMoreMenu
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.RemoveLibraryDialog
import fm.bae.app.ui.settings.libraryDetail
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState

/** The widest the library list grows, on a tablet or a phone held sideways. */
private val librariesWidth = 400.dp

/** What the library list asks of the screen showing it. */
class WelcomeLibrariesCallbacks(
    val onOpen: (BridgeLibrary) -> Unit,
    val onDetails: (BridgeLibrary) -> Unit,
    val onRemove: (BridgeLibrary) -> Unit,
    val onAdd: () -> Unit,
    val onDiscardInstallation: (String) -> Unit = {},
)

/**
 * The welcome's list of this device's libraries, read each time the welcome
 * shows. Tapping a library opens it; its ⋮ menu shows its details in a sheet
 * or removes it, Remove, or Delete for one that was never synced, asking first.
 * The list ends in Add library. Nothing shows while the list loads or when the
 * device holds no library and no [unreadableInstallation], an unfinished join
 * or restore this phone can't read, which [onDiscardInstallation] asks to
 * discard.
 */
@Composable
fun AndroidWelcomeLibrariesContainer(
    libraries: WelcomeLibraries,
    onOpen: (BridgeLibrary) -> Unit,
    onAdd: () -> Unit,
    unreadableInstallation: String? = null,
    onDiscardInstallation: (String) -> Unit = {},
) {
    LaunchedEffect(libraries) {
        libraries.load()
        libraries.askRequested()
    }
    val removals = libraries.removals
    ListedLibraries(
        libraries = libraries,
        onOpen = onOpen,
        onAdd = onAdd,
        unreadableInstallation = unreadableInstallation,
        onDiscardInstallation = onDiscardInstallation,
        modifier = Modifier.countsLayout("AndroidWelcomeLibrariesContainer"),
    )
    LibraryRemovalDialogs(removals)
}

/**
 * The list, from the first read of the libraries on: it reads the list here, so the screen above runs no more when
 * it changes, and shows nothing until there is a library or an unreadable installation to list, so the list's own first run has something to show.
 */
@Composable
private fun ListedLibraries(
    libraries: WelcomeLibraries,
    onOpen: (BridgeLibrary) -> Unit,
    onAdd: () -> Unit,
    unreadableInstallation: String?,
    onDiscardInstallation: (String) -> Unit,
    modifier: Modifier,
) {
    val list = libraries.list
    if (list == WelcomeLibrariesList.Loading) return
    if (list is WelcomeLibrariesList.Loaded && !list.listsAnything(unreadableInstallation)) return
    val removals = libraries.removals
    AndroidWelcomeLibraries(
        list = list,
        running = { removals.running },
        callbacks =
            WelcomeLibrariesCallbacks(
                onOpen = onOpen,
                onDetails = removals::showDetails,
                onRemove = removals::askToRemove,
                onAdd = onAdd,
                onDiscardInstallation = onDiscardInstallation,
            ),
        unreadableInstallation = unreadableInstallation,
        modifier = modifier.countsLayout("ListedLibraries"),
    )
}

/** The details sheet, the removal's confirmation and its failure, each while [removals] has one to show. */
@Composable
fun LibraryRemovalDialogs(removals: LibraryRemovals) {
    FailedRemovalHost(removals)
    DetailsSheetHost(removals)
    PendingRemovalHost(removals)
}

/** The failure's dialog; it reads [LibraryRemovals.failed] here, so only this runs when it changes. */
@Composable
private fun FailedRemovalHost(removals: LibraryRemovals) {
    removals.failed?.let { failure ->
        RemovalFailedDialog(
            library = failure.library,
            error = failure.error,
            onRetry = { removals.retry(failure) },
            onCancel = removals::dismissFailure,
        )
    }
}

/**
 * The details sheet. It follows which library shows, and the sheet reads how the library stands where it draws that,
 * so the answer to the read runs only the rows.
 */
@Composable
private fun DetailsSheetHost(removals: LibraryRemovals) {
    val library by remember(removals) { derivedStateOf { removals.details?.library } }
    library?.let { shown ->
        LibraryDetailsSheet(
            library = shown,
            standing = { checkNotNull(removals.details) { "The details sheet shows only while a library has details" }.standing },
            onDismiss = removals::closeDetails,
        )
    }
}

/** The removal's confirmation; it reads [LibraryRemovals.pending] here, so only this runs when it changes. */
@Composable
private fun PendingRemovalHost(removals: LibraryRemovals) {
    removals.pending?.let { pending ->
        RemoveLibraryDialog(
            library = pending.library,
            loss = pending.loss,
            onConfirm = { removals.remove(pending) },
            onDismiss = removals::dismiss,
        )
    }
}

/**
 * The libraries under their heading, or why they couldn't be listed. While a
 * library is counted or removed, its row shows the step, and the other rows
 * and Add library stay buttons, dimmed and disabled.
 */
@Composable
fun AndroidWelcomeLibraries(
    list: WelcomeLibrariesList,
    running: () -> RunningRemoval?,
    callbacks: WelcomeLibrariesCallbacks,
    modifier: Modifier = Modifier,
    unreadableInstallation: String? = null,
) {
    val column =
        modifier
            .widthIn(max = librariesWidth)
            .fillMaxWidth()
            // The heading's own top padding counts on a gap above it.
            .padding(top = ThemeSpace.related)
            .countsLayout("AndroidWelcomeLibraries")
    when (val shown = list) {
        WelcomeLibrariesList.Loading -> {}

        is WelcomeLibrariesList.Failed -> {
            Column(modifier = column, verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline)) {
                Text(text = stringResource(R.string.settings_libraries_load_failed), style = ThemeText.heading.style)
                AndroidNotice(shown.error)
            }
        }

        is WelcomeLibrariesList.Loaded -> {
            Column(modifier = column, verticalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
                AndroidSection(stringResource(R.string.onboarding_libraries_title))
                AndroidCard {
                    shown.listing.libraries.forEach { library ->
                        WelcomeLibraryRow(library = library, running = running, callbacks = callbacks)
                    }
                    unreadableInstallation?.let {
                        UnreadableInstallationRow(it, running = running, onDiscard = callbacks.onDiscardInstallation)
                    }
                    AddLibraryRow(running = running, onAdd = callbacks.onAdd)
                }
            }
        }
    }
}

/**
 * One library: its name alone, or under it, in red, why it doesn't open, with a
 * ⋮ menu of Details, for a library that opens, and Remove, or for a library
 * whose name can't be read a Remove… button alone. A tap opens it, unless its
 * settings can't be read. While it is counted or removed the row shows the
 * step.
 */
@Composable
private fun WelcomeLibraryRow(
    library: BridgeLibrary,
    running: () -> RunningRemoval?,
    callbacks: WelcomeLibrariesCallbacks,
) {
    val removal = running()
    val busy = removal != null
    val runningHere = removal?.takeIf { it.libraryId == library.id }
    if (runningHere != null) {
        RunningLibraryRow(library, runningHere, modifier = Modifier.countsLayout("WelcomeLibraryRow"))
        return
    }
    val problem =
        libraryDetail(library).takeIf { (library.state as? BridgeLibraryState.Openable)?.storage == null }
    AndroidRow(
        title = library.title(),
        subtitle = problem?.text,
        tone = problem?.tone,
        enabled = !busy,
        onClick =
            if (library.offersOpen) {
                { callbacks.onOpen(library) }
            } else {
                null
            },
        modifier = Modifier.countsLayout("WelcomeLibraryRow"),
    ) {
        LibraryRowEnd(library, busy, onDetails = callbacks.onDetails, onRemove = callbacks.onRemove)
    }
}

/**
 * The end of a library's row: a ⋮ menu of Details, for a library that opens,
 * and Remove, or for a library whose name can't be read a Remove… button
 * alone.
 */
@Composable
fun LibraryRowEnd(
    library: BridgeLibrary,
    busy: Boolean,
    onDetails: (BridgeLibrary) -> Unit,
    onRemove: (BridgeLibrary) -> Unit,
) {
    if (library.state is BridgeLibraryState.NameUnreadable) {
        AndroidButton(
            kind = ButtonKind.TEXT,
            enabled = !busy,
            onClick = { onRemove(library) },
            modifier = Modifier.countsLayout("LibraryRowEnd"),
        ) {
            Text(stringResource(R.string.library_remove_menu))
        }
    } else {
        LibraryMenu(library, busy, onDetails, Modifier.countsLayout("LibraryRowEnd"), onRemove)
    }
}

/**
 * An unfinished join or restore this phone can't read: its library's id under
 * the name of what it is, with Discard… to delete it. It can't open or resume,
 * so nothing else is offered.
 */
@Composable
private fun UnreadableInstallationRow(
    libraryId: String,
    running: () -> RunningRemoval?,
    onDiscard: (String) -> Unit,
) {
    val busy = running() != null
    AndroidRow(
        title = stringResource(R.string.onboarding_unreadable_join_title),
        subtitle = libraryId,
        enabled = !busy,
        modifier = Modifier.countsLayout("UnreadableInstallationRow"),
    ) {
        AndroidButton(kind = ButtonKind.TEXT, enabled = !busy, onClick = { onDiscard(libraryId) }) {
            Text(stringResource(R.string.onboarding_unreadable_join_discard))
        }
    }
}

/** The row that adds a library, dimmed and disabled while a library is counted or removed. */
@Composable
private fun AddLibraryRow(
    running: () -> RunningRemoval?,
    onAdd: () -> Unit,
) {
    AndroidRow(
        title = stringResource(R.string.welcome_add_library),
        action = true,
        leadingIcon = SymbolIcons.Add,
        enabled = running() == null,
        onClick = onAdd,
        modifier = Modifier.countsLayout("AddLibraryRow"),
    )
}

/** The row's ⋮ menu: its details, for a library that opens, then ending it. */
@Composable
private fun LibraryMenu(
    library: BridgeLibrary,
    busy: Boolean,
    onDetails: (BridgeLibrary) -> Unit,
    modifier: Modifier = Modifier,
    onRemove: (BridgeLibrary) -> Unit,
) {
    AndroidMoreMenu(enabled = !busy, modifier = modifier.countsLayout("LibraryMenu")) { close ->
        if (library.state is BridgeLibraryState.Openable) {
            AndroidMenuEntry(
                text = { Text(stringResource(R.string.details_menu)) },
                onClick = {
                    close()
                    onDetails(library)
                },
            )
        }
        AndroidMenuEntry(
            text = {
                Text(stringResource(R.string.library_remove_menu))
            },
            onClick = {
                close()
                onRemove(library)
            },
        )
    }
}

/**
 * A library being counted or removed: its name over the removal's step, else
 * the open's, else what the row waits on, as words alone, with a spinner where
 * the ⋮ was.
 */
@Composable
fun RunningLibraryRow(
    library: BridgeLibrary,
    running: RunningRemoval,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    AndroidRow(
        title = library.title(),
        subtitleContent = {
            AndroidProgress(
                steps = running.closing,
                stepKey = { it.key },
                title = { context.coreString(it) },
                fraction = { null },
                modifier = Modifier.fillMaxWidth(),
                bar = false,
                textColor = MaterialTheme.colorScheme.onSurfaceVariant,
            ) {
                AndroidProgress(
                    steps = running.opening,
                    modifier = Modifier.fillMaxWidth(),
                    bar = false,
                    textColor = MaterialTheme.colorScheme.onSurfaceVariant,
                ) {
                    if (!running.removing) {
                        Text(
                            text = stringResource(R.string.loading_opening_library),
                            style = ThemeText.body.style,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        },
        modifier = modifier.countsLayout("RunningLibraryRow"),
    ) {
        Box(modifier = Modifier.size(SPINNER_SLOT), contentAlignment = Alignment.Center) {
            AndroidSpinner()
        }
    }
}

/** The room the ⋮ takes, which the spinner takes in its place. */
private val SPINNER_SLOT = 48.dp
