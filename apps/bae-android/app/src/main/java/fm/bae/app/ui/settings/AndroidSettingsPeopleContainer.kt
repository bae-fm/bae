package fm.bae.app.ui.settings

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.Shown
import fm.bae.app.data.at
import fm.bae.app.performBridgeAction
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AvatarFace
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.RowIcon
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.navigation.MembersOpening
import fm.bae.app.ui.navigation.PeoplePage
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeAdminChange
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteEntry
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeMember
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeMembersView
import uniffi.bae_bridge_settings.BridgeRefusedInvite
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_shared.BridgeException

private const val TAG = "bae.AndroidSettingsPeopleContainer"
private val logger = BaeLogger(TAG)

/** The read of the library's people: running, answered, or failed with what to show. */
sealed interface PeopleRead {
    data object Loading : PeopleRead

    data class Loaded(
        val people: BridgeMembersView,
    ) : PeopleRead

    /** The read failed; the list is not known, so none is shown, and Retry reads it again. */
    data class Failed(
        val error: DisplayError,
    ) : PeopleRead
}

/** What a [MembersModel] read last, which a screen keeps to show again after another covered it. */
class MembersKept {
    var people by mutableStateOf<PeopleRead>(PeopleRead.Loading)
    var selfIsAdmin by mutableStateOf(false)
    val adminChanges = mutableStateOf<Shown<BridgeAdminChangePlace, BridgeAdminChanges>?>(null)
}

/**
 * The library's people as core joins them: this device's person, the others and how many people and devices there
 * are, one subscription that follows membership and profiles; and the page of one person, a subscription keyed by
 * that person's member id.
 */
class MembersModel(
    private val settings: BridgeSettingsInterface,
    private val errors: ErrorDisplays,
    private val scope: CoroutineScope,
    private val kept: MembersKept = MembersKept(),
) {
    val people: PeopleRead get() = kept.people
    val selfIsAdmin: Boolean get() = kept.selfIsAdmin

    /** The people once the read has answered; null while it runs or has failed. */
    fun loadedPeople(): BridgeMembersView? = (people as? PeopleRead.Loaded)?.people

    /**
     * The rows of People's invites in the order they were made: this device's open invites, each with its request
     * once it arrives, and the invites a sharing refusal ended, until the person dismisses them.
     */
    var inviteEntries by mutableStateOf<List<BridgeInviteEntry>>(emptyList())
        private set

    var error by mutableStateOf<DisplayError?>(null)

    /**
     * The admin changes this device asked for that show in the place the page reads, each until the person dismisses
     * its outcome.
     */
    val adminChanges =
        KeyedRead<BridgeAdminChangePlace, BridgeAdminChanges>(
            scope,
            "the library's admin changes",
            { place -> settings.subscribeAdminChanges(place).let { pulled(it::next, it::cancel) } },
            ::showReadError,
            kept = kept.adminChanges,
        )

    /** The admin changes the read returned for [place]; null while it has returned none for [place]. */
    fun adminChangesAt(place: BridgeAdminChangePlace): BridgeAdminChanges? = adminChanges.shown.at(place)

    /**
     * The first open invite whose join request waits for a decision, other than those of the invites whose dialog the
     * person closed: no invite while none waits.
     */
    val waitingRequest =
        KeyedRead<Set<String>, BridgeInvite?>(
            scope,
            "the waiting join request",
            { closed -> settings.subscribeWaitingJoinRequest(closed.toList()).let { pulled(it::next, it::cancel) } },
            ::showReadError,
        )

    /** Why the read of the invite whose dialog shows failed, until it returns a value or the dialog closes. */
    var inviteFailure by mutableStateOf<DisplayError?>(null)
        private set

    /** The open invite whose dialog shows, by its id: no invite once it has ended. */
    val invite =
        KeyedRead<String, BridgeInvite?>(
            scope,
            "an invite",
            { inviteId -> settings.subscribeInvite(inviteId).let { pulled(it::next, it::cancel) } },
            onError = { inviteFailure = errors.display(it) },
            onValue = { inviteFailure = null },
        )

    /** End the read of an invite as its dialog closes. */
    fun hideInvite() {
        invite.hide()
        inviteFailure = null
    }

    /** The person whose page is open, by their member id: no person once they have left the library. */
    val person =
        KeyedRead<String, BridgeLibraryMember?>(
            scope,
            "a person",
            { memberId -> settings.subscribeMember(memberId).let { pulled(it::next, it::cancel) } },
            ::showReadError,
        )

    private var peopleSubscription: ScreenSubscription<BridgeMembersView>? = null

    /** Which subscription a people callback belongs to; the model ignores a callback from a replaced subscription. */
    private var peopleGeneration = 0

    /** Follow the library's people, replacing any subscription already running; a failed read shows Retry. */
    fun watchPeople() {
        stopWatchingPeople()
        if (people !is PeopleRead.Loaded) kept.people = PeopleRead.Loading
        val generation = peopleGeneration
        peopleSubscription =
            ScreenSubscription(
                settings.subscribeMembersView().let { pulled(it::next, it::cancel) },
                scope,
                onValue = { value -> if (generation == peopleGeneration) kept.people = PeopleRead.Loaded(value) },
                onError = { error ->
                    logger.error("reading the library's people failed", error)
                    // A cancelled read shows nothing: the list stays as it was.
                    val shown = errors.display(error)
                    if (generation == peopleGeneration && shown != null) kept.people = PeopleRead.Failed(shown)
                },
            )
    }

    fun stopWatchingPeople() {
        peopleGeneration++
        peopleSubscription?.stop()
        peopleSubscription = null
    }

    private fun showReadError(error: BridgeException) {
        this.error = errors.display(error)
    }

    /** Subscribe to the people again after a failed read, showing the spinner while it runs. */
    fun retry() = watchPeople()

    fun subscribe(): () -> Unit {
        val members =
            ScreenSubscription(
                settings.subscribeMembers().let { pulled(it::next, it::cancel) },
                scope,
                onValue = { value -> kept.selfIsAdmin = value.selfIsAdmin },
                onError = { error ->
                    logger.error("reading the library's members failed", error)
                    this@MembersModel.error = errors.display(error)
                },
            )
        watchPeople()
        val open =
            ScreenSubscription(
                settings.subscribeInvites().let { pulled(it::next, it::cancel) },
                scope,
                onValue = { value -> inviteEntries = value },
                onError = { error ->
                    logger.error("reading the library's invites failed", error)
                    this@MembersModel.error = errors.display(error)
                },
            )
        return {
            members.stop()
            stopWatchingPeople()
            person.hide()
            waitingRequest.hide()
            hideInvite()
            open.stop()
            adminChanges.stopReading()
        }
    }

    /** Run a membership change, showing its failure above the list; the subscriptions show its effect. */
    fun perform(
        operation: String,
        action: suspend () -> Unit,
    ) {
        error = null
        scope.launch {
            performBridgeAction(logger, operation, errors, { error = it }, action)
        }
    }
}

/**
 * The library's people and devices, on pages: the first holds You and People, a person's page and this person's own
 * devices open from it. Admins invite people, change roles and remove people; each person adds and removes their own
 * devices, and an admin removes anyone's.
 */
@Composable
fun AndroidSettingsPeopleContainer(
    session: OpenLibrary,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    opening: MembersOpening? = null,
) {
    val scope = rememberScreenScope()
    val model = remember(session) { MembersModel(session.appHandle.settingsArea, session.errors, scope) }
    DisposableEffect(model) { onDispose(model.subscribe()) }
    val dialogs =
        remember {
            MembersDialogs().apply {
                addingDevice = opening == MembersOpening.ADD_DEVICE
                inviting = opening == MembersOpening.INVITE
            }
        }
    var pageKey by rememberSaveable { mutableStateOf((opening?.page ?: PeoplePage.People).key()) }
    // Kept for the key, so that the back action stays the same until the page changes.
    val requested = remember(pageKey) { peoplePage(pageKey) }
    val shownMember = (requested as? PeoplePage.Person)?.memberId
    DisposableEffect(model, shownMember) {
        if (shownMember != null) model.person.show(shownMember)
        onDispose { model.person.hide() }
    }
    // A person's page whose person has left the library falls back to the first page.
    val shown = model.person.shown
    val left = shown != null && shown.key == shownMember && shown.value == null
    val page = if (left) PeoplePage.People else requested
    // The admin changes of the page that shows: People's, or a person's; the devices page shows none.
    val adminPlace =
        when (page) {
            PeoplePage.People -> BridgeAdminChangePlace.Members
            is PeoplePage.Person -> BridgeAdminChangePlace.Member(page.memberId)
            PeoplePage.Devices -> null
        }
    DisposableEffect(model, adminPlace) {
        if (adminPlace != null) model.adminChanges.show(adminPlace)
        onDispose { model.adminChanges.hide() }
    }
    val goBack = { if (page == PeoplePage.People) onBack() else pageKey = PeoplePage.People.key() }
    BackHandler(enabled = page != PeoplePage.People, onBack = goBack)

    PeopleContent(
        session = session,
        model = model,
        dialogs = dialogs,
        page = page,
        onOpen = { pageKey = it.key() },
        onBack = goBack,
        modifier = modifier.countsLayout("AndroidSettingsPeopleContainer"),
    )
    MembersDialogsShown(session = session, model = model, dialogs = dialogs)
}

/**
 * The page: its screen over the people read, shown or failed, and the page it names. It reads only whether the
 * people read has answered, so that an answer that changes the people runs the parts that show them.
 */
@Composable
private fun PeopleContent(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
    page: PeoplePage,
    onOpen: (PeoplePage) -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    // Derived, so that an answer that changes nothing of the people runs nothing.
    val people = remember(model) { derivedStateOf { model.loadedPeople() } }
    val loaded by remember(people) { derivedStateOf { people.value != null } }
    if (loaded) {
        LoadedPeoplePage(
            session = session,
            model = model,
            people = { checkNotNull(people.value) { "the people page shows only once the people have loaded" } },
            callbacks = remember(session, model, dialogs) { memberCallbacks(session, model, dialogs) },
            dialogs = dialogs,
            page = page,
            onOpen = onOpen,
            onBack = onBack,
            modifier = modifier.countsLayout("PeopleContent"),
        )
        return
    }
    val titles =
        PageTitles(
            people = stringResource(R.string.members_title),
            devices = stringResource(R.string.people_your_devices),
            unnamed = stringResource(R.string.members_unnamed),
        )
    PeopleFrame(
        title = { pageTitle(page, model.person.shown, titles) },
        error = { model.error },
        onBack = onBack,
        modifier = modifier.countsLayout("PeopleContent"),
    ) {
        // Who is in the library is a local read; nothing shows until it lands.
        val read = model.people
        if (read is PeopleRead.Failed) {
            Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                AndroidNotice(
                    error = read.error,
                    look = NoticeLook.CENTERED,
                    action = read.error.retryAction(onClick = model::retry),
                )
            }
        }
    }
}

private fun memberCallbacks(
    session: OpenLibrary,
    model: MembersModel,
    dialogs: MembersDialogs,
): MemberCallbacks {
    val handle = session.appHandle
    return MemberCallbacks(
        onInvite = { dialogs.inviting = true },
        onSetRole = { member, role ->
            model.perform("set member role") { handle.settingsArea.setMemberRole(member.id, role) }
        },
        onRemovePerson = { member, name -> dialogs.pendingRemoval = PendingRemoval.Person(member, name) },
        onRemoveDevice = { device -> dialogs.pendingRemoval = PendingRemoval.Device(device) },
        onAddDevice = { dialogs.addingDevice = true },
        onDismissChange = { change ->
            model.perform("dismiss an admin change") { handle.settingsArea.acknowledgeAdminChange(change.operation) }
        },
    )
}

/** What this device's person can do to the library's members and their devices. */
class MemberCallbacks(
    val onInvite: () -> Unit,
    val onSetRole: (BridgeMember, BridgeMemberRole) -> Unit,
    val onRemovePerson: (BridgeMember, String) -> Unit,
    /** Remove a device, which is the person's own or another's. */
    val onRemoveDevice: (BridgeActiveDevice) -> Unit,
    val onAddDevice: () -> Unit,
    val onDismissChange: (BridgeAdminChange) -> Unit,
)

/** What this device's person can do with an invite it has open. */
class InviteCallbacks(
    val onOpen: (BridgeInvite) -> Unit,
    val onDismissRefused: (BridgeRefusedInvite) -> Unit,
)

/**
 * One of this device's open invites, which a tap opens: the address it shares with (the key's id on S3), marked
 * invited, or in a library that a computer keeps, the role it gives with when it was made and when it ends; "Shares
 * access once online" while its grant waits for this device to reach its storage; and why coven holds its work, when
 * it does. Once approval has begun the row is the person's name, marked joining, with the address under it, and opens
 * nothing: nothing is left to decide or cancel.
 */
@Composable
internal fun InviteRow(
    invite: BridgeInvite,
    callbacks: InviteCallbacks,
) {
    val context = LocalContext.current
    val shown = invite.shown
    val joining = (shown as? BridgeInviteShown.Code)?.progress as? BridgeInviteProgress.Joining
    if (joining != null) {
        AndroidRow(
            title = joining.name,
            avatar = AvatarFace(joining.initials, picture = null),
            subtitle = invite.label,
            tag = stringResource(R.string.members_joining),
            modifier = Modifier.countsLayout("InviteRow"),
        )
        return
    }
    val held = invite.held
    AndroidRow(
        title = invite.label ?: invite.roleLine(context),
        avatar = invite.labelInitials?.let { AvatarFace(it, picture = null) },
        tag = stringResource(R.string.members_invited).takeIf { invite.label != null },
        subtitle =
            when {
                held != null -> {
                    context.coreString(held.reason.key)
                }

                invite.label == null -> {
                    invite.lifetimeLine(context)
                }

                shown is BridgeInviteShown.WaitingForStorage -> {
                    stringResource(
                        R.string.members_invite_shares_access,
                    )
                }

                else -> {
                    null
                }
            },
        tone = if (held != null) StatusTone.DANGER else null,
        icon = RowIcon.CHEVRON,
        onClick = { callbacks.onOpen(invite) },
        modifier = Modifier.countsLayout("InviteRow"),
    )
}

/**
 * An invite a sharing refusal ended, in its row's place: the address it was to share with, why the provider refused
 * and what to fix, and Dismiss, which removes the notice for good.
 */
@Composable
internal fun RefusedInviteRow(
    refused: BridgeRefusedInvite,
    callbacks: InviteCallbacks,
) {
    val context = LocalContext.current
    AndroidRow(
        title = refused.address,
        avatar = AvatarFace(refused.addressInitials, picture = null),
        subtitle =
            stringResource(
                R.string.members_invite_refused,
                context.coreString(refused.reasonKey),
            ),
        tone = StatusTone.DANGER,
        trailing = {
            AndroidButton(kind = ButtonKind.TEXT, onClick = { callbacks.onDismissRefused(refused) }) {
                Text(stringResource(R.string.dismiss))
            }
        },
        modifier = Modifier.countsLayout("RefusedInviteRow"),
    )
}

internal fun BridgeMemberRole.labelRes(): Int =
    when (this) {
        BridgeMemberRole.ADMIN -> R.string.members_role_admin
        BridgeMemberRole.MEMBER -> R.string.members_role_member
    }
