//! SQLite's plan for a generated statement, for a test that checks how a read
//! or a write finds its rows: by an index, or by reading a whole table; and
//! the statistics a test plants for SQLite's planner to plan by.

use crate::ReadContext;

/// The detail of each step of SQLite's plan for `statement` on `store`, run
/// with the statement's parameters, in plan order.
pub async fn query_plan<Q>(store: &crate::Store, statement: Q) -> Vec<String>
where
    Q: coven::Read + Send + 'static,
{
    store.read(move |sql| Ok(plan_of(&sql, &statement)?)).await.expect("SQLite plans the statement")
}

/// The steps of the plan SQLite reads `statement` by on `sql`, one line per
/// step, with the values `statement` binds.
pub fn plan_of<S: coven::Statement>(
    sql: &ReadContext<'_>,
    statement: &S,
) -> rusqlite::Result<Vec<String>> {
    Ok(plan_steps_of(sql, statement)?.into_iter().map(|step| step.detail).collect())
}

/// One step of a plan: its id, the id of the step it runs under, and what
/// it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    pub id: i64,
    pub parent: i64,
    pub detail: String,
}

/// The steps of the plan SQLite reads `statement` by on `sql`, with the tree
/// they make.
pub fn plan_steps_of<S: coven::Statement>(
    sql: &ReadContext<'_>,
    statement: &S,
) -> rusqlite::Result<Vec<PlanStep>> {
    sql.sql.query(
        &format!("EXPLAIN QUERY PLAN {}", coven::Statement::sql(statement)),
        statement.params().as_slice(),
        plan_step,
    )
}

/// The step a row of `EXPLAIN QUERY PLAN` names.
fn plan_step(row: &rusqlite::Row<'_>) -> rusqlite::Result<PlanStep> {
    Ok(PlanStep { id: row.get(0)?, parent: row.get(1)?, detail: row.get(3)? })
}

impl PlanStep {
    /// Whether the statement's own SELECT takes the step, rather than a
    /// subquery or a table the statement builds first.
    pub fn own(&self) -> bool {
        self.parent == 0
    }
}

/// Each step of SQLite's plan for `statement` on `store`, run with the
/// statement's parameters, in plan order.
pub async fn query_plan_steps<Q>(store: &crate::Store, statement: Q) -> Vec<PlanStep>
where
    Q: coven::Read + Send + 'static,
{
    store
        .read(move |sql| Ok(plan_steps_of(&sql, &statement)?))
        .await
        .expect("SQLite plans the statement")
}

/// The steps of SQLite's plan for the generated statement `plan_of` on
/// `sql`, in plan order, with its parameters unbound, for a statement whose
/// plan no bound value changes.
fn plan_steps(sql: &ReadContext<'_>, plan_of: PlanOf) -> rusqlite::Result<Vec<PlanStep>> {
    let explain = format!("EXPLAIN QUERY PLAN {plan_of}");
    let unbound: &[(&str, &dyn rusqlite::ToSql)] = &[];
    sql.sql.query(&explain, unbound, plan_step)
}

/// The detail of each step of SQLite's plan for the statement `plan_of`
/// names, on `store`, with its parameters unbound, in plan order.
pub async fn unbound_plan(store: &crate::Store, plan_of: PlanOf) -> Vec<String> {
    unbound_plan_steps(store, plan_of).await.into_iter().map(|step| step.detail).collect()
}

/// Each step of SQLite's plan for the statement `plan_of` names, on `store`,
/// with its parameters unbound, in plan order.
pub async fn unbound_plan_steps(store: &crate::Store, plan_of: PlanOf) -> Vec<PlanStep> {
    store.read(move |sql| Ok(plan_steps(&sql, plan_of)?)).await.expect("SQLite plans the statement")
}

/// The SQL of a generated statement with one SQL text, `Foo::SQL` for the
/// statement `Foo`, whose plan a test reads with its parameters unbound.
pub type PlanOf = &'static str;

/// The SQL `statement` runs, for a read whose choice picks its SQL text, so it
/// has no `SQL` constant: its parameters' values pick no other text.
pub fn sql_of<S: coven::Statement>(statement: &S) -> PlanOf {
    statement.sql()
}

/// Each step of SQLite's plan for the statement `plan_of` names on `conn`, a
/// bare library a test opened (`Schema::open_bare_library`), with its
/// parameters unbound, in plan order.
pub fn unbound_plan_steps_on(conn: &rusqlite::Connection, plan_of: PlanOf) -> Vec<PlanStep> {
    let mut explain = conn.prepare(&format!("EXPLAIN QUERY PLAN {plan_of}")).unwrap();
    let mut rows = explain.raw_query();
    let mut steps = Vec::new();
    while let Some(row) = rows.next().unwrap() {
        steps.push(plan_step(row).unwrap());
    }
    steps
}

/// [`plan_of`] on a bare library a test opened on `conn`
/// (`Schema::open_bare_library`).
pub fn plan_on<S: coven::Statement>(conn: &rusqlite::Connection, statement: &S) -> Vec<String> {
    let mut explain =
        conn.prepare(&format!("EXPLAIN QUERY PLAN {}", coven::Statement::sql(statement))).unwrap();
    explain
        .query_map(statement.params().as_slice(), |row| row.get(3))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// The detail of each step of SQLite's plan for the statement `sql` on
/// `conn`, a bare library a test opened (`Schema::open_bare_library`), with
/// the steps of each trigger the statement fires, in plan order. Explaining
/// the statement runs none of it.
pub fn plan_with_triggers_on(conn: &rusqlite::Connection, sql: &str) -> Vec<String> {
    use rusqlite::config::DbConfig::SQLITE_DBCONFIG_TRIGGER_EQP;
    let before = conn.db_config(SQLITE_DBCONFIG_TRIGGER_EQP).unwrap();
    conn.set_db_config(SQLITE_DBCONFIG_TRIGGER_EQP, true).unwrap();
    let plan = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap()
        .query_map([], |row| row.get(3))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    conn.set_db_config(SQLITE_DBCONFIG_TRIGGER_EQP, before).unwrap();
    plan
}

/// Whether the program SQLite runs `statement` by on `conn`, a bare library a
/// test opened (`Schema::open_bare_library`), opens the index `index` to
/// read it. Explaining the statement runs none of it.
pub fn opens_index<S: coven::Statement>(
    conn: &rusqlite::Connection,
    statement: &S,
    index: &str,
) -> bool {
    let root: i64 = conn
        .query_row("SELECT rootpage FROM sqlite_schema WHERE name = ?", [index], |row| row.get(0))
        .unwrap();
    let mut explain =
        conn.prepare(&format!("EXPLAIN {}", coven::Statement::sql(statement))).unwrap();
    let program: Vec<(String, i64)> = explain
        .query_map(statement.params().as_slice(), |row| Ok((row.get(1)?, row.get(3)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    program.iter().any(|(opcode, page)| opcode == "OpenRead" && *page == root)
}

/// Plant on `conn` the planner's statistics of `table` holding `rows` rows,
/// in place of any it holds: each of the table's indexes picks out, by its
/// columns up to each one, the fewest rows `per_value` gives any of those
/// columns. SQLite plans every statement prepared after this by them.
pub fn plant_table_statistics(
    conn: &rusqlite::Connection,
    table: &str,
    rows: u64,
    per_value: impl Fn(&str) -> u64,
) {
    conn.execute_batch("ANALYZE").unwrap();
    conn.execute("DELETE FROM sqlite_stat1 WHERE tbl = ?", [table]).unwrap();
    let indexes: Vec<String> = conn
        .prepare("SELECT name FROM pragma_index_list(?)")
        .unwrap()
        .query_map([table], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for index in indexes {
        let columns: Vec<String> = conn
            .prepare("SELECT name FROM pragma_index_info(?) ORDER BY seqno")
            .unwrap()
            .query_map([&index], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let mut stat = rows.to_string();
        let mut picked = rows;
        for column in &columns {
            picked = picked.min(per_value(column));
            stat.push_str(&format!(" {picked}"));
        }
        conn.execute(
            "INSERT INTO sqlite_stat1 (tbl, idx, stat) VALUES (?, ?, ?)",
            [table, &index, &stat],
        )
        .unwrap();
    }
    conn.execute_batch("ANALYZE sqlite_schema").unwrap();
}
