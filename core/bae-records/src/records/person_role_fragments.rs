//! The roles a person holds on albums, for a person's page's sections (§2.3).

// Each role an artist holds on an album, by the artist it shows as after
// merges: the role of a release's credit is held on the release's album, the
// role of a track's credit on the album of the track's release. Writing roles
// are the works a person wrote, so they are no role section. A role held
// through several credits of one album is one row. `held_rank` orders the
// sections: musicians first, then production, then the rest.
coven::fragment!(
    PersonRoleCredit complete {
        holder_id: String,
        held_album: String,
        held_role: String,
        held_role_words: Option<String>,
        held_rank: i64
    },
    r#"
    SELECT shown.shown_person_id AS holder_id, release.album_id AS held_album,
           credit.role AS held_role, credit.role_words AS held_role_words,
           CASE section.section WHEN 'musicians' THEN 0 WHEN 'production' THEN 1 ELSE 2 END
               AS held_rank
    FROM release_person_roles AS credit
    JOIN person_shown_as AS shown ON shown.person_id = credit.person_id
    JOIN releases AS release ON release.id = credit.release_id
    JOIN credit_role_sections AS section ON section.role = credit.role
    WHERE credit.role NOT IN (SELECT role FROM writing_credit_roles)
    UNION
    SELECT shown.shown_person_id, release.album_id, credit.role, credit.role_words,
           CASE section.section WHEN 'musicians' THEN 0 WHEN 'production' THEN 1 ELSE 2 END
    FROM track_person_roles AS credit
    JOIN person_shown_as AS shown ON shown.person_id = credit.person_id
    JOIN tracks AS track ON track.id = credit.track_id
    JOIN releases AS release ON release.id = track.release_id
    JOIN credit_role_sections AS section ON section.role = credit.role
    WHERE credit.role NOT IN (SELECT role FROM writing_credit_roles)
"#
);
