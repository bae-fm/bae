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
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMembersView

// The pages of People and devices as the screen shows them once it has read the people.

/**
 * Shows the page that [page] names from the [people] read, and on a person's page shows that person
 * from the model's person read. It reads none of them itself: each part of a page reads the value it shows, so that
 * an answer runs that part alone.
 */
@Composable
internal fun LoadedPeoplePage(
    session: OpenLibrary,
    model: MembersModel,
    people: () -> BridgeMembersView,
    callbacks: MemberCallbacks,
    dialogs: MembersDialogs,
    page: PeoplePage,
    onOpen: (PeoplePage) -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val root = modifier.countsLayout("LoadedPeoplePage")
    when (page) {
        PeoplePage.People -> {
            // Derived, and none while there is no change to show, so that the read's answer alone runs nothing again.
            val adminChanges =
                remember(model) {
                    derivedStateOf { model.adminChangesAt(BridgeAdminChangePlace.Members)?.takeIf { it.any } }
                }
            // Derived, so that only the line that flips between online and offline runs the invites' rows.
            val line = session.syncStatusStore.line.collectAsState()
            val offline = remember(line) { derivedStateOf { line.value.isOffline } }
            AndroidSettingsPeople(
                // Kept, as the invites' callbacks are, so that a card whose values stand is skipped.
                you = remember(session) { youActions(session) },
                people = people,
                selfIsAdmin = { model.selfIsAdmin },
                invites = { model.inviteEntries },
                adminChanges = { adminChanges.value },
                callbacks = callbacks,
                inviteCallbacks = remember(session, model, dialogs) { inviteCallbacks(session, model, dialogs) },
                offline = { offline.value },
                error = { model.error },
                onOpen = onOpen,
                onBack = onBack,
                modifier = root,
            )
        }

        is PeoplePage.Person -> {
            MemberPage(model, page, callbacks, onBack, root)
        }

        PeoplePage.Devices -> {
            OwnDevicesPage(model, people, callbacks, onBack, root)
        }
    }
}

/** This person's own devices, or the page's frame alone while the people read has no own member. */
@Composable
private fun OwnDevicesPage(
    model: MembersModel,
    people: () -> BridgeMembersView,
    callbacks: MemberCallbacks,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val own = people().own
    if (own == null) {
        val title = stringResource(R.string.people_your_devices)
        PeopleFrame(
            title = { title },
            error = { model.error },
            onBack = onBack,
            modifier = modifier.countsLayout("OwnDevicesPage"),
        ) {}
    } else {
        AndroidSettingsDevices(
            member = own.membership,
            callbacks = callbacks,
            error = model.error,
            onBack = onBack,
            modifier = modifier.countsLayout("OwnDevicesPage"),
        )
    }
}

/**
 * A member's [page], or its frame alone while the member's read has no answer. It reads only whether the read has
 * answered; the page reads the member, so an answer that changes the member runs the part that shows it.
 */
@Composable
private fun MemberPage(
    model: MembersModel,
    page: PeoplePage.Person,
    callbacks: MemberCallbacks,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val id = page.memberId
    val unnamed = stringResource(R.string.members_unnamed)
    // Derived, so that an answer that changes nothing of the member runs nothing.
    val shown = remember(model, id) { derivedStateOf { model.person.shown.at(id) } }
    val answered by remember(shown) { derivedStateOf { shown.value != null } }
    if (!answered) {
        PeopleFrame(
            title = { unnamed },
            error = { model.error },
            onBack = onBack,
            modifier = modifier.countsLayout("MemberPage"),
        ) {}
    } else {
        val name = remember(shown, unnamed) { derivedStateOf { shown.value?.profile?.name ?: unnamed } }
        val changes = remember(model, id) { derivedStateOf { model.adminChangesAt(BridgeAdminChangePlace.Member(id)) } }
        // The page has answered, so the member is present. When a write removes the person, the read turns empty
        // before this composable runs again and leaves the page, so a part that reads then gets the last answer.
        val member =
            remember(shown) {
                var last: BridgeMember? = null
                derivedStateOf {
                    val now = shown.value?.membership
                    if (now != null) last = now
                    checkNotNull(last) { "the member's page shows only once the member has answered" }
                }
            }
        AndroidSettingsPerson(
            member = { member.value },
            name = { name.value },
            adminChanges = { changes.value },
            callbacks = callbacks,
            error = { model.error },
            onBack = onBack,
            modifier = modifier.countsLayout("MemberPage"),
        )
    }
}

/** A page of People and devices: its bar with the [title], a failure of the last change above [content]. */
@Composable
internal fun PeopleFrame(
    title: () -> String,
    error: () -> DisplayError?,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    AndroidScreen(title = title(), onBack = onBack, modifier = modifier.fillMaxSize().countsLayout("PeopleFrame")) {
        PeopleNotice(error)
        content()
    }
}

/** The failure of the last change, when there is one. */
@Composable
private fun PeopleNotice(error: () -> DisplayError?) {
    error()?.let { shown ->
        AndroidNotice(
            error = shown,
            modifier =
                Modifier
                    .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)
                    .countsLayout("PeopleNotice"),
        )
    }
}

/** The bar's title for [page]; a person's page shows that person's name, or [unnamed] while there is none. */
internal fun pageTitle(
    page: PeoplePage,
    person: Shown<String, BridgeLibraryMember?>?,
    titles: PageTitles,
): String =
    when (page) {
        PeoplePage.People -> {
            titles.people
        }

        PeoplePage.Devices -> {
            titles.devices
        }

        is PeoplePage.Person -> {
            person
                .at(page.memberId)
                ?.profile
                ?.name ?: titles.unnamed
        }
    }

/** The titles of the pages that have a fixed one, read from the resources where the page is composed. */
internal class PageTitles(
    val people: String,
    val devices: String,
    val unnamed: String,
)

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
