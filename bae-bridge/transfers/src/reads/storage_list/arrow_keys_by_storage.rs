//! What an arrow key does in the Storage Manager list sorted by storage either
//! way: the read of [`super::arrow_keys`] over the list in its two storage
//! orders, with the originals that this computer can't read.

// [`super::arrow_keys::StorageBeside`] in the list sorted by storage.
//
// SQLite finds the rows at a place in the sort in the storage index of each
// half of `StorageOrdered` when a select reads that list alone, takes the place
// from a subquery, and has no window function. So each search by the sort here
// is such a select. `asked` and `ends` have window functions, and SQLite still
// finds their rows by release id in each half, since each reads the list alone
// and takes the ids from a subquery.
coven::read!(
    StorageBesideByStorage(
        sort: crate::reads::storage_list::order::StorageOrder,
        stored: Option<i64>,
        search: Option<String>,
        release_ids: String,
        anchor: Option<String>,
        top: i64,
        upward: bool,
    ) { release_id: String, position: u64, is_picked: bool, left_behind: bool },
    r#"
    WITH asked AS MATERIALIZED (
        SELECT entry.{sort} AS lead, entry.album_title_sort_key, entry.created_at,
               entry.release_id,
               COUNT(*) OVER () AS count,
               ROW_NUMBER() OVER (
                   ORDER BY entry.{sort}, entry.album_title_sort_key,
                            entry.created_at, entry.release_id)
                   = iif(:upward, 1, COUNT(*) OVER ()) AS is_edge
        FROM @crate::reads::storage_list::reads::ListedByStorage(
             stored: :stored, search: :search) AS entry
        WHERE entry.release_id IN (SELECT id.value FROM json_each(:release_ids) AS id)),
    picked(release_id) AS MATERIALIZED (
        SELECT coalesce(
               iif(:upward,
                   (SELECT next.release_id
                    FROM (SELECT entry.{sort}, entry.album_title_sort_key, entry.created_at,
                                 entry.release_id
                          FROM @crate::reads::storage_list::reads::ListedByStorage(
                               stored: :stored, search: :search) AS entry
                          WHERE (entry.{sort}, entry.album_title_sort_key,
                                 entry.created_at, entry.release_id)
                                < (SELECT edge.lead, edge.album_title_sort_key,
                                          edge.created_at, edge.release_id
                                   FROM asked AS edge
                                   WHERE edge.is_edge)
                          ORDER BY entry.{sort} DESC, entry.album_title_sort_key DESC,
                                   entry.created_at DESC, entry.release_id DESC
                          LIMIT 1) AS next),
                   (SELECT next.release_id
                    FROM (SELECT entry.{sort}, entry.album_title_sort_key, entry.created_at,
                                 entry.release_id
                          FROM @crate::reads::storage_list::reads::ListedByStorage(
                               stored: :stored, search: :search) AS entry
                          WHERE (entry.{sort}, entry.album_title_sort_key,
                                 entry.created_at, entry.release_id)
                                > (SELECT edge.lead, edge.album_title_sort_key,
                                          edge.created_at, edge.release_id
                                   FROM asked AS edge
                                   WHERE edge.is_edge)
                          ORDER BY entry.{sort}, entry.album_title_sort_key,
                                   entry.created_at, entry.release_id
                          LIMIT 1) AS next)),
               (SELECT edge.release_id FROM asked AS edge WHERE edge.is_edge),
               (SELECT next.release_id
                FROM (SELECT entry.{sort}, entry.album_title_sort_key, entry.created_at,
                             entry.release_id
                      FROM @crate::reads::storage_list::reads::ListedByStorage(
                           stored: :stored, search: :search) AS entry
                      ORDER BY entry.{sort}, entry.album_title_sort_key,
                               entry.created_at, entry.release_id
                      LIMIT 1 OFFSET :top) AS next))),
    ends AS MATERIALIZED (
        SELECT entry.{sort} AS lead, entry.album_title_sort_key, entry.created_at,
               entry.release_id,
               MAX(entry.release_id = :anchor) OVER () AS shows_anchor,
               COUNT(*) OVER () AS count,
               ROW_NUMBER() OVER (
                   ORDER BY entry.{sort}, entry.album_title_sort_key,
                            entry.created_at, entry.release_id) AS number
        FROM @crate::reads::storage_list::reads::ListedByStorage(
             stored: :stored, search: :search) AS entry
        WHERE entry.release_id IN (
            SELECT id.value
            FROM picked
            CROSS JOIN json_each(json_array(picked.release_id, :anchor)) AS id
            WHERE picked.release_id IS NOT NULL)),
    ranged AS MATERIALIZED (
        SELECT shown.release_id,
               ROW_NUMBER() OVER (
                   ORDER BY shown.lead, shown.album_title_sort_key,
                            shown.created_at, shown.release_id) AS number
        FROM (SELECT entry.{sort} AS lead, entry.album_title_sort_key, entry.created_at,
                     entry.release_id
              FROM @crate::reads::storage_list::reads::ListedByStorage(
                   stored: :stored, search: :search) AS entry
              WHERE (entry.{sort}, entry.album_title_sort_key,
                     entry.created_at, entry.release_id)
                    >= (SELECT bound.lead, bound.album_title_sort_key,
                               bound.created_at, bound.release_id
                        FROM ends AS bound
                        WHERE bound.number = 1)
                AND (entry.{sort}, entry.album_title_sort_key,
                     entry.created_at, entry.release_id)
                    <= (SELECT bound.lead, bound.album_title_sort_key,
                               bound.created_at, bound.release_id
                        FROM ends AS bound
                        WHERE bound.number = bound.count)) AS shown),
    placed AS MATERIALIZED (
        SELECT at.release_id, at.left_behind,
               (SELECT COUNT(*)
                FROM (SELECT entry.release_id
                      FROM @crate::reads::storage_list::reads::ListedByStorage(
                           stored: :stored, search: :search) AS entry
                      WHERE (entry.{sort}, entry.album_title_sort_key,
                             entry.created_at, entry.release_id)
                            < (at.lead, at.album_title_sort_key,
                               at.created_at, at.release_id)) AS before) AS position
        FROM (SELECT low.lead, low.album_title_sort_key, low.created_at, low.release_id,
                     0 AS left_behind
              FROM ends AS low
              WHERE low.number = 1
              UNION ALL
              SELECT asked.lead, asked.album_title_sort_key, asked.created_at, asked.release_id,
                     1 AS left_behind
              FROM asked
              WHERE asked.count = 1
                AND 1 = (SELECT ends.shows_anchor FROM ends LIMIT 1)
                AND asked.release_id NOT IN (SELECT ranged.release_id FROM ranged)) AS at)
    SELECT ranged.release_id, first.position + ranged.number - 1 AS position,
           ranged.release_id = (SELECT picked.release_id FROM picked) AS is_picked,
           0 AS left_behind
    FROM ranged
    CROSS JOIN placed AS first ON first.left_behind = 0
    UNION ALL
    SELECT placed.release_id, placed.position, 0 AS is_picked, placed.left_behind
    FROM placed
    WHERE placed.left_behind = 1
    ORDER BY position
"#
);
