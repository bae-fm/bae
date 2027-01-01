-- Why playback last failed, while the failure stands: a host table, whose row
-- coven keeps in this process's memory, at most one. Playback puts the row as
-- it fails, over an earlier failure's. The edit that puts a playing state in
-- `playback_now` deletes the row, and so does the person dismissing the
-- failure notice. Never synced. coven checks none of the table's constraints
-- on the row bae puts: they state what the row always holds.
CREATE TABLE playback_failure (
    singleton   INTEGER PRIMARY KEY CHECK (singleton = 1),
    -- A reason the person can act on, the other device a release's audio is on
    -- (by its name, and whether it is still in the library, removed, or
    -- replaced), the computer that keeps the library and does not answer (by its
    -- name), the AirPlay receiver that no longer accepts this device
    -- (named as `playback_now`'s cast_receiver_* columns name one, so Pair
    -- again… casts to it), or a full disk's, storage's, bae's own or the
    -- renderer's failure with its untranslated detail.
    failure         TEXT NOT NULL CHECK (failure IN (
        'sync_disconnected', 'on_other_device', 'computer_not_reached', 'original_missing',
        'audio_output', 'disk_full', 'network', 'internal', 'renderer')),
    failure_problem TEXT CHECK (failure_problem IN (
        'device_unavailable', 'unsupported_format', 'airplay_refused',
        'airplay_pairing_lost')),
    failure_detail  TEXT,
    failure_device       TEXT,
    failure_device_state TEXT CHECK (failure_device_state IN ('active', 'removed', 'replaced')),
    failure_receiver_id   TEXT,
    failure_receiver_name TEXT,
    failure_receiver_kind TEXT CHECK (failure_receiver_kind IN ('cast', 'dlna', 'airplay')),
    failure_receiver_model TEXT,
    failure_receiver_address TEXT,
    failure_receiver_takes_volume INTEGER CHECK (failure_receiver_takes_volume IN (0, 1)),
    CHECK ((failure IS 'audio_output') = (failure_problem IS NOT NULL)),
    CHECK ((failure IS 'disk_full' OR failure IS 'network' OR failure IS 'internal'
        OR failure IS 'renderer') = (failure_detail IS NOT NULL)),
    CHECK ((failure IS 'on_other_device' OR failure IS 'computer_not_reached')
            = (failure_device IS NOT NULL)
        AND (failure IS 'on_other_device') = (failure_device_state IS NOT NULL)),
    CHECK ((failure_problem IS 'airplay_pairing_lost') = (failure_receiver_id IS NOT NULL)
        AND (failure_problem IS 'airplay_pairing_lost') = (failure_receiver_name IS NOT NULL)
        AND (failure_problem IS 'airplay_pairing_lost') = (failure_receiver_kind IS NOT NULL)
        AND (failure_problem IS 'airplay_pairing_lost') = (failure_receiver_address IS NOT NULL)
        AND (failure_problem IS 'airplay_pairing_lost') = (failure_receiver_takes_volume IS NOT NULL)
        AND (failure_problem IS 'airplay_pairing_lost' OR failure_receiver_model IS NULL))
) STRICT;
