package fm.bae.app.ui.settings

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.data.LibraryWithoutStorage
import fm.bae.app.data.LiveValue
import fm.bae.app.data.SyncLine
import fm.bae.app.factSeparator
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.RowIcon
import fm.bae.app.ui.components.SomethingWentWrongNotice
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.navigation.LibraryDestination
import fm.bae.app.ui.rememberKept
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeAdminChange
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeRatedItems
import uniffi.bae_bridge_settings.BridgeRatingSystem
import uniffi.bae_bridge_settings.BridgeRatingSystems

/**
 * The open library: its name, with Rename for an admin, and rows that show where its sync and its people and devices
 * stand and open their pages. Each row reads the value it shows, so an answer runs that row and not the page.
 */
@Composable
fun AndroidSettingsLibraryContainer(
    session: OpenLibrary,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    val scope = rememberScreenScope()
    val libraryName = rememberLibraryNameRead(session)
    val ratingSystems = rememberRatingSystemsRead(session)
    val kept = rememberKept(session) { MembersKept() }
    val members = remember(session) { MembersModel(session.appHandle.settingsArea, session.errors, scope, kept) }
    DisposableEffect(members) { onDispose(members.subscribe()) }
    LaunchedEffect(members) { members.adminChanges.show(BridgeAdminChangePlace.Library) }
    val line = session.syncStatusStore.line.collectAsState()
    val recorded = session.configStore.recordedStorage.collectAsState()
    val hasStorage by remember { derivedStateOf { recorded.value.location != null } }
    val bugs = LocalBugReports.current
    // A phone joins a library and never makes one, so a library without storage is a bug, said in place.
    LaunchedEffect(session, hasStorage) {
        if (!hasStorage) bugs.reportShownInPlace("show a library's storage", LibraryWithoutStorage())
    }
    val renaming = remember { mutableStateOf(false) }
    val context = LocalContext.current
    AndroidSettingsLibrary(
        name = { libraryName.value },
        canRename = { members.selfIsAdmin },
        sync = { syncRowSummary(context, line.value) },
        peopleAndDevices = { if (hasStorage) peopleAndDevices(context, members.people) else null },
        hasStorage = hasStorage,
        adminChanges = { members.adminChangesAt(BridgeAdminChangePlace.Library) },
        onDismissChange = { change ->
            members.perform("dismiss an admin change") {
                session.appHandle.settingsArea.acknowledgeAdminChange(change.operation)
            }
        },
        ratingSystems = { ratingSystems.value },
        onChangeRatingSystem = { items, system ->
            session.messages.performAndWait("set the rating system") {
                session.appHandle.settingsArea.setRatingSystem(items, system)
            }
        },
        onBack = onBack,
        onRename = { renaming.value = true },
        onOpenSync = { onPush(LibraryDestination.Sync) },
        onOpenPeople = { onPush(LibraryDestination.Members()) },
        modifier = modifier.countsLayout("AndroidSettingsLibraryContainer"),
    ) {
        if (!hasStorage) SomethingWentWrongNotice()
        LibraryReadFailures(libraryName, ratingSystems, members)
    }
    RenameLibraryHost(renaming = renaming, libraryName = libraryName, session = session)
}

/** The dialog that renames the library, while [renaming] is on and the library's name has been read. */
@Composable
private fun RenameLibraryHost(
    renaming: MutableState<Boolean>,
    libraryName: SettingsRead<String>,
    session: OpenLibrary,
) {
    if (!renaming.value) return
    // The dialog's draft starts from the name as it is when the dialog opens, and a later answer doesn't run it.
    val name = Snapshot.withoutReadObservation { libraryName.value } ?: return
    RenameDialog(
        target = RenameTarget.LIBRARY,
        current = name,
        errors = session.errors,
        rename = { session.appHandle.settingsArea.renameLibrary(it) },
        onDismiss = { renaming.value = false },
    )
}

/**
 * The Library page shows the name with an edit mark when [canRename], and shows [ratingSystems] as soon as the
 * read returns. [aboveRows] holds the read failures. Each value is a read that the row showing it makes, so the page
 * runs once and a value's answer runs only its row.
 */
@Composable
fun AndroidSettingsLibrary(
    name: () -> String?,
    canRename: () -> Boolean,
    sync: () -> SyncRowSummary,
    peopleAndDevices: () -> String?,
    hasStorage: Boolean,
    adminChanges: () -> BridgeAdminChanges?,
    onDismissChange: (BridgeAdminChange) -> Unit,
    ratingSystems: () -> BridgeRatingSystems?,
    onChangeRatingSystem: suspend (BridgeRatedItems, BridgeRatingSystem) -> Unit,
    onBack: () -> Unit,
    onRename: () -> Unit,
    onOpenSync: () -> Unit,
    onOpenPeople: () -> Unit,
    modifier: Modifier = Modifier,
    aboveRows: @Composable ColumnScope.() -> Unit = {},
) {
    // Read where the list shows, so that a change's coming runs the page's column and not the page.
    val hasChanges by rememberAnyChange(adminChanges)
    AndroidScreen(
        title = stringResource(R.string.settings_library),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsLibrary"),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(ThemeSpace.edge),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        ) {
            aboveRows()
            AndroidCard {
                NameRow(name = name, canRename = canRename, onRename = onRename)
                SyncRow(sync = sync, onOpen = onOpenSync)
                if (hasStorage) PeopleRow(peopleAndDevices = peopleAndDevices, onOpen = onOpenPeople)
            }
            RatingSystemsCard(ratingSystems, onChange = onChangeRatingSystem)
            if (hasChanges) AdminChangesList(changes = adminChanges, onDismiss = onDismissChange)
        }
    }
}

/** The library's name, with an edit mark for an admin; nothing until the name has been read. */
@Composable
private fun NameRow(
    name: () -> String?,
    canRename: () -> Boolean,
    onRename: () -> Unit,
) {
    val shown = name() ?: return
    val editable = canRename()
    AndroidRow(
        title = stringResource(R.string.library_name_row),
        subtitle = shown,
        onClick = if (editable) onRename else null,
        onClickLabel = stringResource(R.string.settings_rename_library),
        icon = if (editable) RowIcon.EDIT else null,
        modifier = Modifier.countsLayout("NameRow"),
    )
}

/** The Sync row: where sync stands, in the color core gives it. */
@Composable
private fun SyncRow(
    sync: () -> SyncRowSummary,
    onOpen: () -> Unit,
) {
    val summary = sync()
    AndroidRow(
        title = stringResource(R.string.settings_sync),
        subtitle = summary.text,
        tone = summary.tone,
        onClick = onOpen,
        modifier = Modifier.countsLayout("SyncRow"),
    )
}

/** The People and devices row, with how many there are once they have been read. */
@Composable
private fun PeopleRow(
    peopleAndDevices: () -> String?,
    onOpen: () -> Unit,
) {
    AndroidRow(
        title = stringResource(R.string.members_title),
        subtitle = peopleAndDevices(),
        onClick = onOpen,
        modifier = Modifier.countsLayout("PeopleRow"),
    )
}

/** Shows why the screen could not read the name, the rating systems or the people, each with Retry. */
@Composable
private fun LibraryReadFailures(
    libraryName: SettingsRead<String>,
    ratingSystems: SettingsRead<BridgeRatingSystems>,
    members: MembersModel,
) {
    // Each is derived, so that a read's answer runs this only when the read has failed or stopped failing.
    val nameFailure by remember(libraryName) { derivedStateOf { libraryName.state as? LiveValue.Failed } }
    val ratingsFailure by remember(ratingSystems) { derivedStateOf { ratingSystems.state as? LiveValue.Failed } }
    val peopleFailure by remember(members) { derivedStateOf { members.people as? PeopleRead.Failed } }
    nameFailure?.let { ReadFailure(error = it.error, onRetry = libraryName::watch) }
    ratingsFailure?.let { ReadFailure(error = it.error, onRetry = ratingSystems::watch) }
    peopleFailure?.let { ReadFailure(error = it.error, onRetry = members::retry) }
}

/** What the Sync row says under its title, and the tone it is in. */
data class SyncRowSummary(
    val text: String?,
    val tone: StatusTone?,
)

/** The Sync row's state: the state's words in the color core gives it. */
internal fun syncRowSummary(
    context: Context,
    line: SyncLine,
): SyncRowSummary = SyncRowSummary(syncLineText(context, line), (line as? SyncLine.Read)?.shown?.tone?.statusTone())

/** "2 people · 3 devices", once the people have been read. */
private fun peopleAndDevices(
    context: Context,
    people: PeopleRead,
): String? {
    val loaded = (people as? PeopleRead.Loaded)?.people ?: return null
    val peopleCount = loaded.members.toInt()
    val devices = loaded.devices.toInt()
    val peopleText = context.resources.getQuantityString(R.plurals.people_count, peopleCount, peopleCount)
    val devicesText = context.resources.getQuantityString(R.plurals.device_count, devices, devices)
    return "$peopleText${context.factSeparator()}$devicesText"
}
