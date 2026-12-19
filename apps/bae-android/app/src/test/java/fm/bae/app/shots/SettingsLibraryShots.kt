package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.settings.AndroidSettingsLibrary
import fm.bae.app.ui.settings.RenameTarget
import fm.bae.app.ui.settings.SyncRowSummary
import fm.bae.app.ui.settings.renameParts
import org.junit.Test
import uniffi.bae_bridge_settings.BridgeAdminChange
import uniffi.bae_bridge_settings.BridgeAdminChangeKind
import uniffi.bae_bridge_settings.BridgeAdminChangeState
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeRatingSystem
import uniffi.bae_bridge_settings.BridgeRatingSystems

/** The shots of the ready android.settings.library* boards. */
class SettingsLibraryShots : BaeBoardShot() {
    /** The Library page as an admin sees it: the name has its edit mark and the Ratings rows open their choices. */
    @Test
    fun androidSettingsLibrary() = shot("android.settings.library") { ScreenScene { Library() } }

    /** The Library page as a member sees it: the name has no edit mark and the Ratings rows are plain values. */
    @Test
    fun androidSettingsLibraryMember() = shot("android.settings.library.member") { ScreenScene { Library(canChange = false) } }

    /** The rename dialog, with the new name typed, over the Library page. */
    @Test
    fun androidSettingsLibraryRename() =
        shot("android.settings.library.rename") {
            InPlaceDialogScene(behind = { Library() }, keyboardUp = true) {
                renameParts(
                    target = RenameTarget.LIBRARY,
                    draft = { "Our music" },
                    error = null,
                    saving = { false },
                    onDraftChange = {},
                    onSave = {},
                    onDismiss = {},
                )
            }
        }

    /** The Library page after the rename. */
    @Test
    fun androidSettingsLibraryRenamed() = shot("android.settings.library.renamed") { ScreenScene { Library(name = "Our music") } }

    /** The Library page after the rename was published: the name is new and the change says Done. */
    @Test
    fun androidSettingsLibraryRenameDone() =
        shot("android.settings.library.rename-done") {
            ScreenScene { Library(name = "Our music", changes = listOf(renameChange(BridgeAdminChangeState.Done))) }
        }

    /** The Library page while the rename waits for sync: the name is the old one and the change says Waiting to sync. */
    @Test
    fun androidSettingsLibraryRenameWaiting() =
        shot("android.settings.library.rename-waiting") {
            ScreenScene { Library(changes = listOf(renameChange(BridgeAdminChangeState.Waiting))) }
        }

    /** The Library page while the cloud is full. */
    @Test
    fun androidSettingsLibrarySyncProblem() =
        shot("android.settings.library.sync-problem") { ScreenScene { Library(sync = SyncRowSummary("Cloud full", StatusTone.DANGER)) } }
}

/** This device's rename of the library to "Our music", in [state]. */
private fun renameChange(state: BridgeAdminChangeState) =
    BridgeAdminChange(operation = 1, change = BridgeAdminChangeKind.RenameLibrary(name = "Our music"), state = state)

@Composable
private fun Library(
    name: String = "Home music",
    canChange: Boolean = true,
    sync: SyncRowSummary = SyncRowSummary("Synced", StatusTone.SUCCESS),
    changes: List<BridgeAdminChange> = emptyList(),
) = AndroidSettingsLibrary(
    name = { name },
    canRename = { canChange },
    sync = { sync },
    peopleAndDevices = { "2 people · 3 devices" },
    hasStorage = true,
    adminChanges = { if (changes.isEmpty()) null else BridgeAdminChanges(changes, any = true) },
    onDismissChange = {},
    ratingSystems = {
        BridgeRatingSystems(albums = BridgeRatingSystem.STARS, tracks = BridgeRatingSystem.HEART, canChange = canChange)
    },
    onChangeRatingSystem = { _, _ -> },
    onBack = {},
    onRename = {},
    onOpenSync = {},
    onOpenPeople = {},
)
