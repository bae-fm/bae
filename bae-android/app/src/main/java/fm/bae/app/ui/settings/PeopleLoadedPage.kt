package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.data.Shown
import fm.bae.app.data.at
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.navigation.PeoplePage
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeMembersView

// The pages of People and devices as the screen shows them once it has read the people.

/**
 * Shows the page that [page] names from the [people] read, and on a person's page shows that person
 * from the model's person read.
 */
@Composable
internal fun LoadedPeoplePage(
    session: OpenLibrary,
    model: MembersModel,
    people: BridgeMembersView,
    callbacks: MemberCallbacks,
    dialogs: MembersDialogs,
    page: PeoplePage,
    onOpen: (PeoplePage) -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val line by session.syncStatusStore.line.collectAsState()
    val offline = line.isOffline
    val root = modifier.countsLayout("LoadedPeoplePage")
    when (page) {
        PeoplePage.People -> {
            // Derived, and none while there is no change to show, so that the read's answer alone runs nothing again.
            val adminChanges by
                remember(model) {
                    derivedStateOf { model.adminChangesAt(BridgeAdminChangePlace.Members)?.takeIf { it.any } }
                }
            AndroidSettingsPeople(
                // Kept, as the invites' callbacks are, so that a card whose values stand is skipped.
                you = remember(session) { youActions(session) },
                people = people,
                selfIsAdmin = model.selfIsAdmin,
                invites = model.inviteEntries,
                adminChanges = adminChanges,
                callbacks = callbacks,
                inviteCallbacks = remember(session, model, dialogs) { inviteCallbacks(session, model, dialogs) },
                offline = offline,
                error = model.error,
                onOpen = onOpen,
                onBack = onBack,
                modifier = root,
            )
        }

        is PeoplePage.Person -> {
            MemberPage(model, page, callbacks, onBack, root)
        }

        PeoplePage.Devices -> {
            val own = people.own
            if (own == null) {
                PeopleFrame(
                    title = stringResource(R.string.people_your_devices),
                    error = model.error,
                    onBack = onBack,
                    modifier = root,
                ) {}
            } else {
                AndroidSettingsDevices(
                    member = own.membership,
                    callbacks = callbacks,
                    error = model.error,
                    onBack = onBack,
                    modifier = root,
                )
            }
        }
    }
}

/** A member's [page], or its frame alone while the member's read has no answer. */
@Composable
private fun MemberPage(
    model: MembersModel,
    page: PeoplePage.Person,
    callbacks: MemberCallbacks,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val shown = model.person.shown.at(page.memberId)
    if (shown == null) {
        PeopleFrame(
            title = stringResource(R.string.members_unnamed),
            error = model.error,
            onBack = onBack,
            modifier = modifier.countsLayout("MemberPage"),
        ) {}
    } else {
        AndroidSettingsPerson(
            member = shown.membership,
            name = shown.profile?.name ?: stringResource(R.string.members_unnamed),
            adminChanges = model.adminChangesAt(BridgeAdminChangePlace.Member(page.memberId)),
            callbacks = callbacks,
            error = model.error,
            onBack = onBack,
            modifier = modifier.countsLayout("MemberPage"),
        )
    }
}

/** A page of People and devices: its bar with the [title], a failure of the last change above [content]. */
@Composable
internal fun PeopleFrame(
    title: String,
    error: DisplayError?,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    AndroidScreen(title = title, onBack = onBack, modifier = modifier.fillMaxSize().countsLayout("PeopleFrame")) {
        error?.let { shown ->
            AndroidNotice(
                error = shown,
                modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related),
            )
        }
        content()
    }
}

@Composable
internal fun pageTitle(
    page: PeoplePage,
    person: Shown<String, BridgeLibraryMember?>?,
): String =
    when (page) {
        PeoplePage.People -> {
            stringResource(R.string.members_title)
        }

        PeoplePage.Devices -> {
            stringResource(R.string.people_your_devices)
        }

        is PeoplePage.Person -> {
            person
                .at(page.memberId)
                ?.profile
                ?.name ?: stringResource(R.string.members_unnamed)
        }
    }

internal fun youActions(session: OpenLibrary): YouActions =
    YouActions(
        errors = session.errors,
        rename = { name -> session.appHandle.settingsArea.renameProfile(name) },
        setAvatar = { bytes ->
            session.messages.performAndWait("set the avatar") { session.appHandle.settingsArea.setAvatar(bytes) }
        },
        show = session.messages::show,
        setHistory = { chosen ->
            session.messages.perform("set history sharing to $chosen") {
                session.appHandle.settingsArea.setHistorySharing(chosen)
            }
        },
    )

internal fun inviteCallbacks(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
): InviteCallbacks =
    InviteCallbacks(
        onOpen = dialogs::open,
        onDismissRefused = { refused ->
            model.perform("dismiss a refused invite") {
                session.appHandle.settingsArea.dismissRefusedInvite(refused.operation)
            }
        },
    )
