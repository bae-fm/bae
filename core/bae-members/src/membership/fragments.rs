//! What the membership domain offers to other reads: a member of the library
//! with their devices, whether the member using this device is an admin, this
//! device's open invites and the invites a sharing refusal ended, and the admin
//! changes this device asked for, read from coven's views and
//! `admin_operations`.

coven::fragment!(
    SelfIsAdmin { self_is_admin: bool },
    r#"
    SELECT COUNT(*) > 0 AS self_is_admin
    FROM coven_members AS s
    WHERE s.is_self AND NOT s.removed AND s.role = 'admin'
"#
);

// A member of the library, current or removed, with their devices. An admin may
// remove anyone but themself. Another current member has a target role, which
// only an admin may set. An admin may remove any member's device and a
// member their own, and never this device, which leaves by removing the library
// from it instead. Nobody removes the computer that keeps the library, or its
// person: the other devices would lose the place they sync with, so
// `keeping_computer`, its name when it is this member's, is why they stay.
coven::fragment!(
    Member complete {
        member_id: coven::MemberId,
        removed: bool,
        role: coven::MemberRole,
        is_self: bool,
        can_remove: bool,
        keeping_computer: Option<String>,
        role_change_target: Option<coven::MemberRole>,
        viewer_is_admin: bool,
        account: Option<String>,
        access_key_id: Option<String>,
        struct ActiveDeviceDocument {
            id: hex, name: String, is_self: bool, keeps_library: bool, can_remove: bool
        }
        active_devices: json<Vec<ActiveDeviceDocument>>,
        struct FormerDeviceDocument { id: hex, name: String, state: String }
        former_devices: json<Vec<FormerDeviceDocument>>,
        active_device_count: u32,
        former_device_count: u32,
    },
    r#"
    SELECT m.member AS member_id, m.removed, m.role, m.is_self,
           viewer.self_is_admin AND NOT m.is_self
               AND keeper.device IS NULL AS can_remove,
           keeper.name AS keeping_computer,
           CASE WHEN NOT m.is_self AND NOT m.removed
                THEN CASE m.role WHEN 'admin' THEN 'member' WHEN 'member' THEN 'admin' END
           END AS role_change_target,
           viewer.self_is_admin AS viewer_is_admin,
           m.account, m.access_key_id,
           (SELECT json_group_array(json_object(
                       'id', hex(d.device), 'name', d.name,
                       'is_self', json(CASE WHEN d.is_self THEN 'true' ELSE 'false' END),
                       'keeps_library', json(CASE WHEN d.keeps_store THEN 'true' ELSE 'false' END),
                       'can_remove', json(CASE WHEN (viewer.self_is_admin OR m.is_self)
                                                    AND NOT d.is_self AND NOT d.keeps_store
                                               THEN 'true' ELSE 'false' END))
                       ORDER BY d.is_self DESC, d.device)
            FROM coven_devices AS d
            WHERE d.member = m.member AND d.state = 'active') AS active_devices,
           (SELECT json_group_array(json_object(
                       'id', hex(d.device), 'name', d.name, 'state', d.state)
                       ORDER BY d.device)
            FROM coven_devices AS d
            WHERE d.member = m.member AND d.state <> 'active') AS former_devices,
           (SELECT COUNT(*) FROM coven_devices AS d
            WHERE d.member = m.member AND d.state = 'active') AS active_device_count,
           (SELECT COUNT(*) FROM coven_devices AS d
            WHERE d.member = m.member AND d.state <> 'active') AS former_device_count
    FROM coven_members AS m
    JOIN @crate::membership::fragments::SelfIsAdmin AS viewer ON 1
    LEFT JOIN coven_devices AS keeper
           ON keeper.member = m.member AND keeper.state = 'active' AND keeper.keeps_store
"#
);

// One of this device's open invites, with the pending record of its operation
// unless that record is the invite's own waiting (the join request at its own
// path while no request has arrived, and the admin's decision once one has):
// what is left is a refused check, a failed grant, or a failure to read its
// request, which the person ends by cancelling the invite (§5.6). `requester`
// is the name its request shows: the one a new person typed, or for a member
// getting access again the name of their profile; none while no request has
// arrived.
coven::fragment!(
    OpenInvite complete {
        invite_id: sql,
        stage: sql,
        has_request: bool,
        requester: Option<String>,
        record: Option<Vec<u8>>,
        cause: Option<String>
    },
    r#"
    SELECT i.operation, i.invite, i.invite_id, i.stage,
           i.request_member IS NOT NULL AS has_request,
           CASE WHEN i.request_member IS NULL THEN NULL
                ELSE COALESCE(i.joiner_name, person.name) END AS requester,
           pending.record AS record, pending.cause AS cause
    FROM coven_invites AS i
    LEFT JOIN coven_pending AS pending
        ON pending.subject_kind = 'operation' AND pending.operation = i.operation
       AND NOT (i.stage = 'waiting'
                AND ((i.request_member IS NULL AND pending.reason_kind = 'missing')
                     OR (i.request_member IS NOT NULL AND pending.reason_kind = 'paused')))
    LEFT JOIN @crate::profiles::fragments::ProfileRow AS person
        ON person.id = i.request_member
"#
);

// The operation of each of this device's open invites, with no outcome, and of
// each invite whose operation ended with a sharing refusal nobody has
// dismissed, with how it ended: `coven_operations` lists an invite only once a
// sharing refusal ends it.
coven::fragment!(
    InviteOperations complete { listed_operation: i64, outcome: Option<coven::InviteOutcome> },
    r#"
    SELECT i.operation AS listed_operation, NULL AS outcome
    FROM coven_invites AS i
    UNION ALL
    SELECT ended.operation, ended.outcome
    FROM coven_operations AS ended
    WHERE ended.kind = 'Invite'
"#
);

// Each admin change this device asked for, with its operation as coven lists
// it (its kind, and its outcome once it has one), the person's profile name and
// the device's name. `coven_operations` lists a change's operation until the
// write that deletes the change's row acknowledges it. A device this device
// hasn't read has no name.
coven::fragment!(
    AdminOperationFacts complete {
        operation: i64,
        kind: String,
        outcome: Option<String>,
        member: Option<String>,
        device: Option<Vec<u8>>,
        role: Option<String>,
        name: Option<String>,
        profile_name: Option<String>,
        device_name: Option<String>
    },
    r#"
    SELECT a.operation, o.kind, CAST(o.outcome AS TEXT) AS outcome, a.member, a.device,
           a.role, a.name, profile.name AS profile_name, d.name AS device_name
    FROM admin_operations AS a
    JOIN coven_operations AS o ON o.operation = a.operation
    LEFT JOIN @crate::profiles::fragments::ProfileRow AS profile ON profile.id = a.member
    LEFT JOIN coven_devices AS d ON d.device = a.device
"#
);
