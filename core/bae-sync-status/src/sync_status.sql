-- The sync status's host table: coven keeps its row in this process's memory,
-- and no migration makes it.

-- Why this device's last attempt to start sync failed, while it stands: a
-- start that failed before coven's loop ran, such as a keychain locked for
-- the session, which coven's own status can't name. Put when starting fails,
-- and deleted as any attempt to start sync begins: a reconnect's, the one as
-- the library opens, and a storage setup's. The sync status shows it beside
-- coven's. The process keeps it, so no attempt outlives the process that made
-- it, and it never syncs. coven checks none of the table's constraints on the
-- row bae puts: they state what the row always holds.
CREATE TABLE sync_start_failure (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    -- The failure's class, as the status line words it: one of the classes
    -- coven's sync errors map to, `disk_full` for a start that met a full
    -- disk, or `internal` for a start that panicked.
    category TEXT NOT NULL CHECK (category IN (
        'database', 'database_busy', 'database_damaged', 'disk_full', 'config',
        'internal', 'sync_update_required',
        'device_reset_required', 'device_removed', 'member_keys_replaced',
        'membership', 'keyring',
        'keyring_locked', 'keychain_entitlement_missing',
        'saved_restore_codes_full', 'saved_restore_code_too_large', 'storage'
    )),
    -- For a storage failure, coven's reason, which the line names.
    storage_failure TEXT CHECK (storage_failure IN (
        'provider_unavailable', 'access_not_registered', 'access_not_granted',
        'dropbox_app_folder_not_shareable', 'computer_not_reached',
        'computer_unavailable', 'another_store', 'catch_up_required', 'network',
        'corrupted', 'authentication', 'permission_denied', 'not_found',
        'already_exists', 'conflict', 'container_not_found', 'region_mismatch',
        'store_exists', 'clock_skew', 'own_location_required',
        'quota_exceeded', 'amount_full', 'amount_ended', 'bound_files_full',
        'sync_objects_full', 'rate_limited', 'invalid_configuration', 'refused',
        'protocol', 'invalid_path', 'invalid_range', 'not_store_owner',
        'invitee_is_store_owner', 'account_id_unavailable',
        'invitation_mismatch', 'session_mismatch', 'session_expired',
        'invalid_part', 'single_request_too_large',
        'copy_too_large', 'encoding', 'file', 'member_keys_missing'
    )),
    -- For a sign-in that lacks access: the access it must have.
    required_access TEXT CHECK (required_access IN (
        'dropbox_app_folder', 'dropbox_full', 'one_drive'
    )),
    -- For a body past what the provider takes in one request or one copy:
    -- its size and that limit, in bytes. For a library that fills what a
    -- storage service lets it have: what it uses and that limit.
    size_bytes INTEGER CHECK (size_bytes >= 0),
    limit_bytes INTEGER CHECK (limit_bytes >= 0),
    -- The failure's untranslated text, with every cause below it.
    detail TEXT NOT NULL,
    CHECK ((storage_failure IS NOT NULL) = (category = 'storage')),
    CHECK ((required_access IS NOT NULL) = coalesce(
        storage_failure IN ('access_not_registered', 'access_not_granted'), 0
    )),
    CHECK ((size_bytes IS NOT NULL) = coalesce(
        storage_failure IN (
            'single_request_too_large', 'copy_too_large', 'amount_full',
            'amount_ended', 'bound_files_full', 'sync_objects_full'
        ), 0
    )),
    CHECK ((limit_bytes IS NOT NULL) = (size_bytes IS NOT NULL))
) STRICT;
