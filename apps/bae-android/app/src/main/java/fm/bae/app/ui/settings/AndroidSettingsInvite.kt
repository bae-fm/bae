package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.performBridgeAction
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidS3KeyFields
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.ButtonAlign
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.components.closerToAbove
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_settings.BridgeInviteLifetime
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_shared.BridgeStorageLocation

private val logger = BaeLogger("bae.AndroidSettingsInvite")

/**
 * Invite a person: the access they reach the storage with, an S3 access key
 * or the provider account they sign in with, or none for a library that a
 * computer keeps, the role they join in, and how long the
 * invite lasts. The person types their own name when they join.
 * [onCreated] receives the new invite's id, for the people screen to show it.
 */
@Composable
fun AndroidSettingsInvite(
    session: OpenLibrary,
    storage: BridgeStorageLocation?,
    onCreated: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val scope = rememberScreenScope()
    var error by remember { mutableStateOf<DisplayError?>(null) }
    var busy by remember { mutableStateOf(false) }
    val errors = session.errors
    InviteFormDialog(
        storage = storage,
        error = error,
        busy = { busy },
        onCreate = { role, access, lifetime ->
            busy = true
            error = null
            scope.launch {
                performBridgeAction(logger, "invite a person", errors, { error = it }) {
                    onCreated(session.appHandle.settingsArea.inviteMember(role, access, lifetime))
                }
                busy = false
            }
        },
        onDismiss = onDismiss,
        modifier = Modifier.countsLayout("AndroidSettingsInvite"),
    )
}

/** What the person typed for the invited person's access, as the storage asks for it. */
class InviteAccessInput(
    email: String = "",
    accessKeyId: String = "",
    secretAccessKey: String = "",
) {
    var email by mutableStateOf(email)
    var accessKeyId by mutableStateOf(accessKeyId)
    var secretAccessKey by mutableStateOf(secretAccessKey)

    /** Whether the invited person uses this device's own S3 key, instead of one made for them. */
    var usesOwnKey by mutableStateOf(false)

    /** The role the invited person joins in. */
    var role by mutableStateOf(BridgeMemberRole.MEMBER)

    /** How long the invite stays open. */
    var lifetime by mutableStateOf(BridgeInviteLifetime.SEVEN_DAYS)

    /** The access for [storage], or null while what it needs is incomplete. */
    fun access(storage: BridgeStorageLocation): BridgeInviteAccess? =
        when (storage) {
            is BridgeStorageLocation.S3 -> {
                when {
                    usesOwnKey -> BridgeInviteAccess.HeldS3AccessKey
                    accessKeyId.isEmpty() || secretAccessKey.isEmpty() -> null
                    else -> BridgeInviteAccess.S3AccessKey(accessKeyId, secretAccessKey)
                }
            }

            is BridgeStorageLocation.Dropbox, is BridgeStorageLocation.OneDrive, is BridgeStorageLocation.CloudKit -> {
                email.takeIf { it.isNotEmpty() }?.let { BridgeInviteAccess.ProviderAccount(it) }
            }

            is BridgeStorageLocation.OwnComputer, is BridgeStorageLocation.StorageService -> {
                BridgeInviteAccess.Keeper
            }
        }
}

/**
 * The invite form's fields: the invited person's access to [storage] (the provider account they sign in
 * with, or on S3 a key made for them, or this device's own; nothing for a library that a computer or bae cloud keeps),
 * the role and the invite's length, and any [error].
 */
@Composable
fun AndroidInviteFields(
    storage: BridgeStorageLocation?,
    input: InviteAccessInput,
    error: DisplayError?,
) {
    Column(
        modifier = Modifier.verticalScroll(rememberScrollState()).countsLayout("AndroidInviteFields"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
    ) {
        // Where the library is stored is a local read; its fields show once it lands.
        if (storage != null && storage !is BridgeStorageLocation.OwnComputer &&
            storage !is BridgeStorageLocation.StorageService
        ) {
            // The first field takes the focus as the form opens.
            val first = remember { FocusRequester() }
            LaunchedEffect(storage is BridgeStorageLocation.S3) { if (!input.usesOwnKey) first.requestFocus() }
            if (storage is BridgeStorageLocation.S3) {
                S3InviteFields(input, first)
            } else {
                AndroidTextField(
                    value = input.email,
                    onValueChange = { input.email = it.trim() },
                    label = stringResource(storage.emailLabel()),
                    helper = stringResource(storage.emailHelp()),
                    modifier = Modifier.focusRequester(first),
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email, autoCorrectEnabled = false),
                )
            }
        }
        InviteChoices(input)
        error?.let { AndroidNotice(it, look = NoticeLook.QUIET) }
    }
}

/** The invite's access, asked for as the library's storage needs it, with its role and length. */
@Composable
internal fun InviteFormDialog(
    storage: BridgeStorageLocation?,
    error: DisplayError?,
    busy: () -> Boolean,
    onCreate: (BridgeMemberRole, BridgeInviteAccess, BridgeInviteLifetime) -> Unit,
    modifier: Modifier = Modifier,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            inviteFormParts(storage = storage, error = error, busy = busy, onCreate = onCreate, onDismiss = onDismiss),
        modifier = modifier.countsLayout("InviteFormDialog"),
    )
}

/** The form's parts; [input] holds what has been typed, which a shot hands over already filled. */
@Composable
fun inviteFormParts(
    storage: BridgeStorageLocation?,
    error: DisplayError?,
    busy: () -> Boolean,
    onCreate: (BridgeMemberRole, BridgeInviteAccess, BridgeInviteLifetime) -> Unit,
    onDismiss: () -> Unit,
    input: InviteAccessInput = remember { InviteAccessInput() },
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.invite_person_title),
        content = { AndroidInviteFields(storage = storage, input = input, error = error) },
        action =
            DialogAction(
                stringResource(R.string.invite_create),
                { storage?.let(input::access)?.let { onCreate(input.role, it, input.lifetime) } },
                enabled = { storage?.let(input::access) != null && !busy() },
            ),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )

/** The role the invited person joins in, and how long the invite stays open. */
@Composable
private fun InviteChoices(input: InviteAccessInput) {
    val roles = listOf(BridgeMemberRole.MEMBER, BridgeMemberRole.ADMIN)
    val lifetimes = listOf(BridgeInviteLifetime.SEVEN_DAYS, BridgeInviteLifetime.THIRTY_DAYS)
    AndroidSegmentedControl(
        options = roles.map { stringResource(it.labelRes()) },
        selected = roles.indexOf(input.role),
        onSelect = { input.role = roles[it] },
        label = stringResource(R.string.people_role),
    )
    AndroidSegmentedControl(
        options = lifetimes.map { stringResource(it.labelRes()) },
        selected = lifetimes.indexOf(input.lifetime),
        onSelect = { input.lifetime = lifetimes[it] },
        label = stringResource(R.string.invite_lasts),
    )
}

/** What an invite's length is called on the form. */
private fun BridgeInviteLifetime.labelRes(): Int =
    when (this) {
        BridgeInviteLifetime.SEVEN_DAYS -> R.string.invite_lasts_7_days
        BridgeInviteLifetime.THIRTY_DAYS -> R.string.invite_lasts_30_days
    }

/** What the invited person's address is called, by the provider whose account it is. */
private fun BridgeStorageLocation.emailLabel(): Int =
    when (this) {
        is BridgeStorageLocation.OneDrive -> R.string.invite_email_onedrive
        is BridgeStorageLocation.CloudKit -> R.string.invite_email_icloud
        else -> R.string.invite_email_dropbox
    }

/** Why the library is shared with that account. */
private fun BridgeStorageLocation.emailHelp(): Int =
    when (this) {
        is BridgeStorageLocation.OneDrive -> R.string.invite_email_help_onedrive
        is BridgeStorageLocation.CloudKit -> R.string.invite_email_help_icloud
        else -> R.string.invite_email_help_dropbox
    }

/** An S3 invite: a key made for the invited person, or this device's own, which they then share. */
@Composable
private fun S3InviteFields(
    input: InviteAccessInput,
    first: FocusRequester,
) {
    if (input.usesOwnKey) {
        Text(
            text = stringResource(R.string.invite_s3_mine),
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        AndroidButton(
            kind = ButtonKind.TEXT,
            alignTo = ButtonAlign.TEXT,
            modifier = Modifier.closerToAbove(KEY_SWITCH_PULL),
            onClick = { input.usesOwnKey = false },
        ) {
            Text(stringResource(R.string.invite_s3_use_their_key))
        }
    } else {
        AndroidS3KeyFields(
            accessKeyId = input.accessKeyId,
            secretAccessKey = input.secretAccessKey,
            onAccessKeyIdChange = { input.accessKeyId = it.trim() },
            onSecretAccessKeyChange = { input.secretAccessKey = it.trim() },
            secretNote = stringResource(R.string.invite_s3_theirs_note),
            accessKeyIdModifier = Modifier.focusRequester(first),
        )
        AndroidButton(
            kind = ButtonKind.TEXT,
            alignTo = ButtonAlign.FIELD,
            modifier = Modifier.closerToAbove(KEY_SWITCH_PULL),
            onClick = { input.usesOwnKey = true },
        ) {
            Text(stringResource(R.string.invite_s3_use_my_key))
        }
    }
}

/** The button that swaps whose key the invite uses sits 8dp closer to what is above it than the form's gap. */
private val KEY_SWITCH_PULL = 8.dp
