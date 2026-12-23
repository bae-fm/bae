//! bae's store as every handle opens it: its page cache, the schema it
//! migrates to, and the synced tables, host tables, collations and SQL
//! functions the schema's parts declare.

pub(crate) mod text;

/// The most each connection to a library keeps in its page cache. A cache
/// holds only pages its connection has read, so a small library stays below
/// it; a large one keeps more of its indexes in memory, which a library-sized
/// play's fill writes to across their whole width. Phones get less: coven
/// opens six connections to a library, each of which may fill its cache.
#[cfg(desktop)]
const PAGE_CACHE_KIB: u32 = 64 * 1024;
#[cfg(not(desktop))]
const PAGE_CACHE_KIB: u32 = 16 * 1024;

/// A domain's write for a member's device as its registration applies: coven
/// runs it as a local write, in the transaction that first applies the
/// registration, with the facts of the member's latest admission.
pub type JoiningWrite =
    fn(&crate::JoiningContext<'_>, &coven::Joining) -> Result<(), coven::DbError>;

/// A domain's write in the library's first write: coven runs it as the
/// library's creator, inside the library's creation, after the creator and
/// this device are registered and before the library is visible, so the rows
/// it writes are there on every device that ever reads the library.
pub type FirstWrite = fn(&crate::MemberContext<'_>) -> rusqlite::Result<()>;

/// A domain's function that coven runs last in each transaction where a
/// statement may write one of the tables the function follows, this device's
/// write or one applied from another device alike, to store in the domain's
/// device-local tables what its Rust rules compute from the transaction's
/// rows. Its error rolls the transaction back.
pub type BeforeCommit = fn(&crate::CommitContext<'_>) -> Result<(), coven::DbError>;

/// One domain's share of the schema: its SQL files, which run in the order
/// given, the declarations of its host tables, the SQL functions and collations those files name, the synced
/// tables and namespaces of its tables, its write in the library's first
/// write, its write for a member's device as it registers, and its function
/// before each commit.
#[derive(Clone, Copy)]
pub struct SchemaPart {
    sql: &'static [&'static str],
    fingerprint: &'static str,
    host_tables: &'static [&'static str],
    functions: &'static [&'static SchemaFunction],
    collations: &'static [&'static SchemaCollation],
    synced_tables: fn() -> Vec<coven::SyncedTable>,
    namespaces: fn() -> Vec<coven::Namespace>,
    first_write: Option<FirstWrite>,
    joining_write: Option<JoiningWrite>,
    before_commit: Option<(BeforeCommit, &'static [&'static str])>,
}

fn no_synced_tables() -> Vec<coven::SyncedTable> {
    Vec::new()
}

fn no_namespaces() -> Vec<coven::Namespace> {
    Vec::new()
}

impl SchemaPart {
    /// A part that runs `sql`, with the fingerprint piece bae's build made of
    /// it: the objects whose last creation or change was this part's SQL, and
    /// the functions and collations it names.
    pub const fn new(sql: &'static [&'static str], fingerprint: &'static str) -> Self {
        Self {
            sql,
            fingerprint,
            host_tables: &[],
            functions: &[],
            collations: &[],
            synced_tables: no_synced_tables,
            namespaces: no_namespaces,
            first_write: None,
            joining_write: None,
            before_commit: None,
        }
    }

    /// This part's host tables, each declared by one `CREATE TABLE`: tables
    /// whose rows the process keeps in memory for facts that last only as
    /// long as it does, which every connection reads and no SQL writes.
    pub const fn host_tables(mut self, declarations: &'static [&'static str]) -> Self {
        self.host_tables = declarations;
        self
    }

    /// The SQL functions this part's SQL names.
    pub const fn functions(mut self, functions: &'static [&'static SchemaFunction]) -> Self {
        self.functions = functions;
        self
    }

    /// The collations this part's SQL names.
    pub const fn collations(mut self, collations: &'static [&'static SchemaCollation]) -> Self {
        self.collations = collations;
        self
    }

    /// The synced tables and namespaces of this part's tables.
    pub const fn synced(
        mut self,
        tables: fn() -> Vec<coven::SyncedTable>,
        namespaces: fn() -> Vec<coven::Namespace>,
    ) -> Self {
        self.synced_tables = tables;
        self.namespaces = namespaces;
        self
    }

    /// This part's write in the library's first write.
    pub const fn first_write(mut self, write: FirstWrite) -> Self {
        self.first_write = Some(write);
        self
    }

    /// This part's write for a member's device as its registration applies.
    pub const fn joining_write(mut self, write: JoiningWrite) -> Self {
        self.joining_write = Some(write);
        self
    }

    /// This part's function before each commit, which coven runs in a
    /// transaction whose statements may write one of `tables`.
    pub const fn before_commit(
        mut self,
        function: BeforeCommit,
        tables: &'static [&'static str],
    ) -> Self {
        self.before_commit = Some((function, tables));
        self
    }
}

/// The arguments one call of a [`SchemaFunction`] reads: coven's on every
/// connection a store opens, and, for tests of SQL on a bare connection,
/// rusqlite's.
pub enum SqlArguments<'a> {
    Store(&'a coven::FunctionArguments<'a>),
    #[cfg(any(test, feature = "test-utils"))]
    Bare(&'a rusqlite::functions::Context<'a>),
}

impl SqlArguments<'_> {
    /// Argument `index`, counted from zero, converted as a row's column is.
    pub fn get<T: rusqlite::types::FromSql>(&self, index: usize) -> rusqlite::Result<T> {
        match self {
            Self::Store(arguments) => arguments.get(index),
            #[cfg(any(test, feature = "test-utils"))]
            Self::Bare(context) => context.get(index),
        }
    }
}

/// A scalar SQL function the schema names. A change to what it computes
/// takes a new `version`, and coven rebuilds the indexes that call it on the
/// next writable open. Declared as a `pub static`: a function is registered
/// once however many parts list it, which is told by its address.
pub struct SchemaFunction {
    pub name: &'static str,
    pub arguments: u8,
    pub version: u32,
    pub compute: fn(&SqlArguments<'_>) -> rusqlite::Result<rusqlite::types::Value>,
}

/// A collation the schema names. Declared as a `pub static`, as
/// [`SchemaFunction`] is.
pub struct SchemaCollation {
    pub name: &'static str,
    pub version: u32,
    pub compare: fn(&str, &str) -> std::cmp::Ordering,
}

/// The schema a store migrates to: each crate's parts, in crate order. They
/// run in that order as one migration, so a trigger's part runs after the
/// part creating the table it fires on; a view's or a trigger's body may name
/// a table a later part creates. A schema is one `static` of the process,
/// which every open of its libraries reads by reference. The `static` has a
/// name of its own, since Rust lends no unnamed value that contains a cell
/// for the rest of the process.
pub struct Schema {
    parts: &'static [&'static [SchemaPart]],
    /// The schema bae's build compiled its statements against, read from the
    /// parts' fingerprints as the first library opens. coven remembers in it
    /// what it checked of the schema alone, so later opens don't check that
    /// again.
    compiled: std::sync::OnceLock<coven::CompiledSchema>,
    /// Triggers of the parts that a test created again from their own
    /// definitions (`Schema::trigger_first`), which run after every part and
    /// leave the fingerprint as it is.
    #[cfg(any(test, feature = "test-utils"))]
    recreated: &'static [&'static str],
    /// A part that a breaking migration 2 runs after the parts, for a test of
    /// an update of the app that brings a new schema.
    #[cfg(any(test, feature = "test-utils"))]
    raised_by: Option<SchemaPart>,
}

/// What every library's fingerprint starts from: SQLite's builtins and
/// coven's own setup, as bae's build made them.
const BASE_FINGERPRINT: &str = include_str!(concat!(env!("OUT_DIR"), "/fingerprints/base.txt"));

impl Schema {
    pub const fn new(parts: &'static [&'static [SchemaPart]]) -> Self {
        Self {
            parts,
            compiled: std::sync::OnceLock::new(),
            #[cfg(any(test, feature = "test-utils"))]
            recreated: &[],
            #[cfg(any(test, feature = "test-utils"))]
            raised_by: None,
        }
    }

    /// The schema bae's build compiled its statements against: the base and
    /// the piece of each part the library creates, which coven merges and
    /// compares with the library's whole schema at each open.
    pub fn compiled(&self) -> &coven::CompiledSchema {
        self.compiled.get_or_init(|| {
            let mut texts = vec![BASE_FINGERPRINT];
            texts.extend(self.parts().map(|part| part.fingerprint));
            #[cfg(any(test, feature = "test-utils"))]
            texts.extend(self.raised_by.map(|part| part.fingerprint));
            coven::CompiledSchema::new(&texts).expect("bae's build writes each part's fingerprint")
        })
    }

    fn parts(&self) -> impl Iterator<Item = &'static SchemaPart> {
        self.parts.iter().flat_map(|parts| parts.iter())
    }

    /// Every SQL file of the schema, in the order they run.
    pub fn sql(&self) -> impl Iterator<Item = &'static str> {
        let parts = self.parts().flat_map(|part| part.sql.iter().copied());
        #[cfg(any(test, feature = "test-utils"))]
        let parts = parts.chain(self.recreated.iter().copied());
        parts
    }

    /// The declarations of the parts' host tables, in part order.
    pub fn host_tables(&self) -> Vec<&'static str> {
        self.parts().flat_map(|part| part.host_tables.iter().copied()).collect()
    }

    /// The SQL functions the parts name, each once however many parts list it.
    pub fn functions(&self) -> Vec<&'static SchemaFunction> {
        let mut functions: Vec<&'static SchemaFunction> = Vec::new();
        for function in self.parts().flat_map(|part| part.functions.iter().copied()) {
            if !functions.iter().any(|seen| std::ptr::eq(*seen, function)) {
                functions.push(function);
            }
        }
        functions
    }

    /// The collations the parts name, each once however many parts list it.
    pub fn collations(&self) -> Vec<&'static SchemaCollation> {
        let mut collations: Vec<&'static SchemaCollation> = Vec::new();
        for collation in self.parts().flat_map(|part| part.collations.iter().copied()) {
            if !collations.iter().any(|seen| std::ptr::eq(*seen, collation)) {
                collations.push(collation);
            }
        }
        collations
    }

    /// This schema with `part` run after every part, for a test that needs
    /// the schema changed in a way only SQL makes; coven makes no schema
    /// change outside a migration. The part's fingerprint joins the schema's.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn followed_by(&self, part: SchemaPart) -> &'static Self {
        let part: &'static [SchemaPart] = Box::leak(Box::new([part]));
        let mut parts = self.parts.to_vec();
        parts.push(part);
        Self::changed(Box::leak(parts.into_boxed_slice()), self.recreated, self.raised_by)
    }

    /// This schema with its trigger `name` created again from its own
    /// definition, which makes it the first of the triggers on its event that
    /// SQLite runs. The schema's fingerprint stays the same: an entry has no
    /// position.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn trigger_first(&self, name: &str) -> &'static Self {
        let opening = format!("CREATE TRIGGER IF NOT EXISTS {name} ");
        let created = self
            .sql()
            .find_map(|sql| {
                let start = sql.find(&opening)?;
                let end = start + sql[start..].find("\nEND;")? + "\nEND;".len();
                Some(sql[start..end].to_string())
            })
            .unwrap_or_else(|| panic!("the schema creates no trigger {name}"));
        let sql = format!("DROP TRIGGER {name};\n{created}\n");
        let mut recreated = self.recreated.to_vec();
        recreated.push(Box::leak(sql.into_boxed_str()));
        Self::changed(self.parts, Box::leak(recreated.into_boxed_slice()), self.raised_by)
    }

    /// This schema with `part` run as a breaking migration 2 after its own,
    /// as an update of the app that brings a new schema does. The part's
    /// fingerprint joins the schema's.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn raised_by(&self, part: SchemaPart) -> &'static Self {
        Self::changed(self.parts, self.recreated, Some(part))
    }

    /// A schema a test makes of another, which stays for the rest of the
    /// process, as the app's own schema does.
    #[cfg(any(test, feature = "test-utils"))]
    fn changed(
        parts: &'static [&'static [SchemaPart]],
        recreated: &'static [&'static str],
        raised_by: Option<SchemaPart>,
    ) -> &'static Self {
        let compiled = std::sync::OnceLock::new();
        Box::leak(Box::new(Self { parts, compiled, recreated, raised_by }))
    }

    /// The library's first write, which `coven::CovenBuilder::create_store`
    /// runs as it creates the library: each part's write in it, in part
    /// order. bae asks coven for no circles at creation, so the write names
    /// none.
    pub fn first_write(
        &self,
    ) -> impl FnOnce(&coven::MemberWrite<'_>, &[coven::CircleId]) -> coven::CovenResult<()>
           + Send
           + 'static {
        let writes: Vec<FirstWrite> = self.parts().filter_map(|part| part.first_write).collect();
        move |sql, _| {
            let sql = crate::MemberContext { sql };
            Ok(writes.iter().try_for_each(|write| write(&sql))?)
        }
    }

    /// The parts' writes for a member's device as its registration applies,
    /// in part order.
    pub fn joining_writes(&self) -> Vec<JoiningWrite> {
        self.parts().filter_map(|part| part.joining_write).collect()
    }

    /// The parts' functions before each commit with the tables each follows,
    /// in part order. coven runs them in this order, and fails a transaction
    /// where a function writes a table an earlier one follows, so a part
    /// that follows another part's output goes after it.
    pub fn before_commits(&self) -> Vec<(BeforeCommit, &'static [&'static str])> {
        self.parts().filter_map(|part| part.before_commit).collect()
    }

    /// The synced tables the parts declare, in part order.
    pub fn synced_tables(&self) -> Vec<coven::SyncedTable> {
        self.parts().flat_map(|part| (part.synced_tables)()).collect()
    }

    /// The namespaces the parts declare, in part order.
    pub fn namespaces(&self) -> Vec<coven::Namespace> {
        self.parts().flat_map(|part| (part.namespaces)()).collect()
    }

    /// The store's migrations: the schema as migration 1, each SQL file run in
    /// order inside coven's migration transaction.
    pub fn migrations(&'static self) -> Vec<coven::Migration> {
        let initial = coven::Migration::addition_with(1, "initial", move |context| {
            for sql in self.sql() {
                context.execute_batch(sql)?;
            }
            Ok(())
        });
        #[cfg(any(test, feature = "test-utils"))]
        if let Some(raised_by) = self.raised_by {
            let raise = coven::Migration::breaking_with(
                2,
                "raised by a test part",
                move |context| {
                    for sql in raised_by.sql {
                        context.execute_batch(sql)?;
                    }
                    Ok(())
                },
                coven::OldWrites::Drop,
                self.synced_tables(),
            );
            return vec![initial, raise];
        }
        vec![initial]
    }
}

/// bae's store as every handle opens it: its page cache size, and the synced
/// tables, host tables, namespaces, migrations, collations, SQL functions, writes for a
/// member's device and functions before each commit `schema`'s parts
/// declare.
pub fn configure_store(
    builder: coven::CovenBuilder,
    schema: &'static Schema,
) -> coven::CovenBuilder {
    let mut builder = builder
        .sqlite_settings(coven::SqliteSettings {
            cache_size: Some(coven::CacheSize::Kibibytes(PAGE_CACHE_KIB)),
            ..Default::default()
        })
        .synced_tables(schema.synced_tables())
        .host_tables(&schema.host_tables())
        .namespaces(schema.namespaces())
        .migrations(schema.migrations())
        .compiled_schema(schema.compiled());
    for collation in schema.collations() {
        builder = builder.collation(collation.name, collation.version, collation.compare);
    }
    let joining_writes = schema.joining_writes();
    if !joining_writes.is_empty() {
        builder = builder.joining_write(move |sql, joining| {
            let sql = crate::JoiningContext { sql };
            joining_writes.iter().try_for_each(|write| write(&sql, joining))
        });
    }
    for (function, tables) in schema.before_commits() {
        builder = builder.before_commit(tables, move |sql| function(&crate::CommitContext { sql }));
    }
    for function in schema.functions() {
        let compute = function.compute;
        builder = builder.function(
            function.name,
            function.arguments,
            coven::Determinism::Deterministic { version: function.version },
            move |arguments| compute(&SqlArguments::Store(arguments)),
        );
    }
    builder
}

#[cfg(any(test, feature = "test-utils"))]
impl Schema {
    /// Open the library on `conn`, a fresh connection the caller opened, in
    /// memory or on a database file of its own, outside coven. The function registers the schema's functions
    /// and collations, has coven make every object the app's SQL reads, the
    /// schema's host tables as ordinary tables among them, and register its
    /// own SQL functions there, with device 1 as this device, and runs the schema's statements in order. The function is a
    /// `test-utils` item, so every crate's tests open a bare library through
    /// this one place.
    pub fn open_bare_library(&self, conn: &rusqlite::Connection) {
        for function in self.functions() {
            register_bare_function(conn, function);
        }
        for collation in self.collations() {
            conn.create_collation(collation.name, collation.compare)
                .unwrap_or_else(|error| panic!("{} registers: {error}", collation.name));
        }
        coven::make_readable_objects(conn, coven::DeviceId(1), &self.host_tables())
            .expect("coven makes its readable objects on the bare library");
        for statement in self.sql() {
            conn.execute_batch(statement).expect("the bare library's schema applies");
        }
    }
}

/// `function` on `conn`, a bare connection.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn register_bare_function(conn: &rusqlite::Connection, function: &SchemaFunction) {
    let deterministic = rusqlite::functions::FunctionFlags::SQLITE_UTF8
        | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC
        | rusqlite::functions::FunctionFlags::SQLITE_INNOCUOUS;
    let compute = function.compute;
    conn.create_scalar_function(
        function.name,
        i32::from(function.arguments),
        deterministic,
        move |context| compute(&SqlArguments::Bare(context)),
    )
    .unwrap_or_else(|error| panic!("{} registers: {error}", function.name));
}
