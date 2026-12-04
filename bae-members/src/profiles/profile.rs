use super::*;
use crate::profiles::fragments::ProfileRow;
use crate::profiles::{Avatar, HistorySharing, Member, MembersView, Profile, ProfileError};
use bae_store::{exactly_one, statement_optional, WriteStatements};

// A member with their profile, none until a device of theirs has written it.
coven::fragment!(
    MemberWithProfile,
    r#"
    SELECT member.*, profile.*
    FROM @crate::membership::fragments::Member AS member
    LEFT JOIN @crate::profiles::fragments::ProfileRow AS profile ON profile.id = member.member_id
"#
);

// The current members: first the one using this device, which coven marks as
// this device's own, then the others. Of the others, those with a profile come
// first, by its name in the device's language; the read reads `name_sort`, so
// coven reruns it when the device's language changes. Those with no profile
// yet follow, and member id orders the rest.
coven::read!(
    writer CurrentMembersWithProfiles,
    r#"
    SELECT member.*
    FROM @crate::profiles::profile::MemberWithProfile AS member
    JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
    WHERE NOT member.removed
    ORDER BY NOT member.is_self, member.id IS NULL, bae_name_key(member.name, sort.language),
             member.member_id
"#
);

// How many people the library has and how many active devices they have.
coven::read!(
    writer MemberCounts { members: u32, devices: u32 },
    r#"
    SELECT count(*) AS members, coalesce(sum(member.active_device_count), 0) AS devices
    FROM @crate::membership::fragments::Member AS member
    WHERE NOT member.removed
"#
);

// The member this device writes as: its own member, also after the library
// removed them, with their profile, none until a device of theirs has written
// it.
coven::read!(
    writer WritingMember { member_id: coven::MemberId },
    r#"
    SELECT own.member_id, profile.*
    FROM (SELECT m.member AS member_id FROM coven_members AS m WHERE m.is_self) AS own
    LEFT JOIN @crate::profiles::fragments::ProfileRow AS profile ON profile.id = own.member_id
"#
);

// The profile of this device's person while the library holds them: the name
// an invite gives its inviter.
coven::read!(
    writer InviterProfile,
    r#"
    SELECT profile.*
    FROM (SELECT m.member AS member_id FROM coven_members AS m
          WHERE m.is_self AND NOT m.removed) AS own
    JOIN @crate::profiles::fragments::ProfileRow AS profile ON profile.id = own.member_id
"#
);

/// Who this device writes as, for plays, ratings, playlists and their
/// profile: its own member, who stays this device's person after the library
/// removes them, as the removed device keeps its copy and keeps writing to
/// it.
pub(super) struct Writer {
    pub(super) member: coven::MemberId,
    /// `None` until a device of the member's has written it.
    pub(super) profile: Option<Profile>,
}

/// Who this device writes as; `None` until its registration has applied.
pub(super) fn writer_on(sql: &impl bae_store::WriterRead) -> Result<Option<Writer>, DbError> {
    Ok(statement_optional(sql, &WritingMemberParams {})?.map(|row| Writer {
        member: row.member_id,
        profile: row.profile.map(ProfileRow::into_profile),
    }))
}

/// The profile this device writes as, or why it has none.
fn writing_profile_on(
    sql: &impl bae_store::WriterRead,
) -> Result<Result<Profile, ProfileError>, DbError> {
    Ok(match writer_on(sql)? {
        None => Err(ProfileError::NotRegistered),
        Some(writer) => writer.profile.ok_or(ProfileError::Missing),
    })
}

// The current member `:member`.
coven::read!(
    writer CurrentMember(member: coven::MemberId),
    r#"
    SELECT member.*
    FROM @crate::profiles::profile::MemberWithProfile AS member
    WHERE member.member_id = :member AND NOT member.removed
"#
);

// The profile of the person `:member`.
coven::read!(
    writer ProfileOf(member: coven::MemberId),
    r#"
    SELECT profile.*
    FROM @crate::profiles::fragments::ProfileRow AS profile
    WHERE profile.id = :member
"#
);

coven::write!(
    RenameProfile(name: &'p str, profile: coven::MemberId),
    r#"UPDATE profiles SET name = :name WHERE id = :profile"#
);

coven::write!(
    SetProfileHistorySharing(sharing: &'static str, profile: coven::MemberId),
    r#"UPDATE profiles SET history_sharing = :sharing WHERE id = :profile"#
);

coven::write!(
    SetProfileAvatar(avatar: coven::FileId, profile: coven::MemberId),
    r#"UPDATE profiles SET avatar_id = :avatar WHERE id = :profile"#
);

coven::write!(
    ClearProfileAvatar(profile: coven::MemberId),
    r#"UPDATE profiles SET avatar_id = NULL WHERE id = :profile"#
);

impl Profiles {
    /// The person using this device, once their registration has applied:
    /// their membership, and their profile, which the same registration wrote.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn own_member(&self) -> Result<Option<Member>, DbError> {
        let view = self.inner.store.read(|sql| members_view_of(sql.reads(&MEMBERS_VIEW)?)).await?;
        Ok(view.own)
    }

    /// The person using this device, the other people, and how many people and
    /// devices the library has, live: a statement for the people and one for
    /// the counts, over one snapshot of coven's members and devices and the
    /// profiles, so a screen draws its sections and its counts from the same
    /// moment.
    pub fn subscribe_members_view(&self) -> coven::LiveQuery<MembersView, bae_store::DbError> {
        self.inner.store.subscribe(MEMBERS_VIEW).process(members_view_of)
    }

    /// The person with member id `member`, live: none once they have left the
    /// library, or before their registration has applied.
    pub fn subscribe_member(
        &self,
        member: coven::MemberId,
    ) -> coven::LiveQuery<Option<Member>, bae_store::DbError> {
        self.inner
            .store
            .subscribe_optional(CurrentMemberParams { member })
            .process(|row| row.map(|row| row.member.into_member()).transpose())
    }

    pub async fn profile(&self, member: coven::MemberId) -> Result<Option<Profile>, DbError> {
        self.inner
            .store
            .read(move |sql| {
                statement_optional(&sql, &ProfileOfParams { member })?
                    .map(|row| Ok(row.profile.into_profile()))
                    .transpose()
            })
            .await
    }

    /// Write as this device's person: `write` is handed their profile, read
    /// in the write's own transaction, which writes nothing when this device
    /// has no profile.
    pub(super) async fn write_as_self<T, E>(
        &self,
        write: impl for<'ctx> FnOnce(&WriteContext<'ctx>, Profile) -> Result<Result<T, E>, DbError>
            + Send
            + 'static,
    ) -> Result<T, E>
    where
        T: Send + 'static,
        E: From<ProfileError> + From<DbError> + Send + 'static,
    {
        self.inner
            .store
            .call(move |sql| match writing_profile_on(sql)? {
                Ok(profile) => write(sql, profile),
                Err(refused) => Ok(Err(refused.into())),
            })
            .await?
    }

    pub async fn rename_profile(&self, name: &str) -> Result<(), ProfileError> {
        let name = bae_store::EnteredName::parse(name)?.into_string();
        self.write_as_self(move |sql, profile| {
            one_profile(sql.run(&RenameProfileParams { name: &name, profile: profile.id })?)?;
            Ok(Ok(()))
        })
        .await
    }

    /// Rename `person`'s profile whoever's it is, as no surface asks: coven
    /// refuses the write on a profile this device's person doesn't own.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn rename_profile_of_for_test(
        &self,
        profile: coven::MemberId,
        name: &str,
    ) -> Result<(), coven::CovenError> {
        let name = name.to_string();
        self.inner
            .store
            .write(move |sql| {
                one_profile(sql.run(&RenameProfileParams { name: &name, profile })?)?;
                Ok(())
            })
            .await
    }

    pub async fn set_history_sharing(&self, sharing: HistorySharing) -> Result<(), ProfileError> {
        self.write_as_self(move |sql, profile| {
            one_profile(sql.run(&SetProfileHistorySharingParams {
                sharing: sharing.as_str(),
                profile: profile.id,
            })?)?;
            Ok(Ok(()))
        })
        .await
    }

    /// Set the person's avatar to `avatar`, a JPEG, staged as a new coven
    /// file the profile row references; `None` clears it. The file the row
    /// named before goes with its last reference.
    pub async fn set_avatar(&self, avatar: Option<Vec<u8>>) -> Result<(), ProfileError> {
        let own = self.inner.store.read(|sql| writing_profile_on(&sql)).await??;
        let profile = own.id;
        match avatar {
            Some(bytes) => {
                self.inner
                    .store
                    .write_staged(
                        move |batch| {
                            Ok::<_, DbError>(batch.put_file(
                                crate::synced::AVATARS_NAMESPACE,
                                bytes,
                                coven::Place::Cloud,
                            ))
                        },
                        move |sql, file| {
                            one_profile(
                                sql.run(&SetProfileAvatarParams { avatar: file, profile })?,
                            )?;
                            Ok(())
                        },
                    )
                    .await?;
            }
            None => {
                self.inner
                    .store
                    .call_sql(move |sql| {
                        one_profile(sql.run(&ClearProfileAvatarParams { profile })?)?;
                        Ok(())
                    })
                    .await?
            }
        }
        Ok(())
    }

    /// The person's avatar, read through coven from wherever it has the
    /// file their row references. `None` when the row references none.
    pub async fn avatar(&self, member: coven::MemberId) -> Result<Option<Vec<u8>>, ProfileError> {
        let profile = self.profile(member).await?.ok_or(ProfileError::Missing)?;
        let Some(avatar) = profile.avatar else {
            return Ok(None);
        };
        let file = self.inner.store.file_ref(avatar.file).await?;
        let lease = bae_store::lease_one(&self.inner.files).await;
        Ok(Some(self.inner.store.read_file(&file, &lease).await.map_err(DbError::from)?))
    }
}

/// The name this device's person goes by: their profile's. None means a
/// person with no profile, which no registered device has: a bug of bae's,
/// for the caller to report. The one place that decides it, so an invite
/// names its inviter as the person is named everywhere else.
pub(crate) fn name_this_member_goes_by(
    sql: &impl bae_store::WriterRead,
) -> Result<Option<String>, DbError> {
    Ok(statement_optional(sql, &InviterProfileParams {})?
        .map(|row| row.profile.into_profile().name))
}

/// The reads of the people screen: the current people and their counts.
const MEMBERS_VIEW: coven::Both<CurrentMembersWithProfilesParams, MemberCountsParams> =
    coven::Both(CurrentMembersWithProfilesParams {}, MemberCountsParams {});

/// The people screen as its reads return it.
fn members_view_of(
    (members, counts): (Vec<CurrentMembersWithProfilesRow>, Vec<MemberCountsRow>),
) -> Result<MembersView, DbError> {
    let counts = exactly_one::<MemberCountsParams, _>(counts)?;
    let mut own = None;
    let mut others = Vec::new();
    for row in members {
        let is_self = row.member.member.is_self;
        let member = row.member.into_member()?;
        match is_self {
            true => own = Some(member),
            false => others.push(member),
        }
    }
    Ok(MembersView { own, others, members: counts.members.into(), devices: counts.devices.into() })
}

impl MemberWithProfile {
    fn into_member(self) -> Result<Member, DbError> {
        Ok(Member {
            profile: self.profile.map(ProfileRow::into_profile),
            membership: self.member.into_membership()?,
        })
    }
}

impl ProfileRow {
    pub(super) fn into_profile(self) -> Profile {
        Profile {
            id: self.id,
            name: self.name,
            private_circle: self.private_circle,
            history_sharing: self.history_sharing,
            avatar: self.avatar.map(|stored| {
                let (file, version) = stored.into_parts();
                Avatar { file, version }
            }),
        }
    }
}

/// A profile write changed `changed` rows, which must be the one profile it
/// names.
fn one_profile(changed: usize) -> rusqlite::Result<()> {
    if changed != 1 {
        return Err(rusqlite::Error::StatementChangedRows(changed));
    }
    Ok(())
}
