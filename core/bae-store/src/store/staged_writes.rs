//! Writes that put files in rows: coven stages the files first, then the
//! write's rows name them.
//!
//! A computer that comes to keep the library between the two holds no copy of
//! those files in the library's storage folder, and coven refuses the write.
//! Every staged write goes through here, which stages the files again and
//! runs the write once more.

use crate::contexts::WriteContext;
use crate::store::Store;
use coven::DbError;
use std::sync::{Arc, Mutex};

/// The person's own files that a write puts in rows, each read whole once,
/// with where it goes: on this device only, or to the cloud.
pub struct Originals {
    /// The coven namespace they go in.
    pub namespace: &'static str,
    pub files: Vec<(coven::PreparedUserFile, coven::Place)>,
    /// What a second read of them opens files within.
    pub budget: coven::FileBudget,
}

impl Originals {
    /// The same files read again, for a second staging: coven's hashes of an
    /// original go with the staging that took them. A file that changed since
    /// the first read fails.
    async fn read_again(
        namespace: &'static str,
        files: Vec<(coven::UserFile, coven::Place)>,
        budget: coven::FileBudget,
    ) -> Result<Self, DbError> {
        let mut again = Vec::with_capacity(files.len());
        let lease = crate::lease_one(&budget).await;
        for (read, place) in files {
            let prepared = coven::prepare_user_file(&read.path, &lease, |_| ()).await?;
            if prepared.original != read {
                return Err(DbError::UserFileChanged { path: read.path });
            }
            again.push((prepared, place));
        }
        drop(lease);
        Ok(Self { namespace, files: again, budget })
    }
}

/// How one staging and its write ended.
enum Staged<R, S> {
    Written(R),
    /// This computer came to keep the library after the staging, and the
    /// write, which did not run, comes back.
    BeforeSetup(S),
}

impl Store {
    /// Stage app bytes, then run a write that puts them in its rows: `stage`
    /// returns what the write needs, such as the ids staging gave the files,
    /// and `sql` gets it once the write has taken the staged files. `stage`
    /// runs twice when this computer comes to keep the library in between.
    pub async fn write_staged<T, R, E>(
        &self,
        stage: impl Fn(&mut coven::WriteBatch<'_>) -> Result<T, E> + Send + Sync + 'static,
        sql: impl for<'ctx> FnOnce(WriteContext<'ctx>, T) -> Result<R, E> + Send + 'static,
    ) -> Result<R, E>
    where
        T: Send + 'static,
        R: Send + 'static,
        E: coven::WriteFailure + Send + 'static,
    {
        let stage = Arc::new(stage);
        let first = Arc::clone(&stage);
        match self.stage_and_write(move |batch| first(batch), sql).await? {
            Staged::Written(written) => Ok(written),
            Staged::BeforeSetup(sql) => {
                finished(self.stage_and_write(move |batch| stage(batch), sql).await?)
            }
        }
    }

    /// [`Self::write_staged`] with the person's own files `originals`, whose
    /// ids `sql` gets after what `stage` returned, in their order. The files
    /// are read again when this computer comes to keep the library in
    /// between.
    pub async fn write_originals<T, R, E>(
        &self,
        originals: Originals,
        stage: impl Fn(&mut coven::WriteBatch<'_>) -> Result<T, E> + Send + Sync + 'static,
        sql: impl for<'ctx> FnOnce(WriteContext<'ctx>, T, Vec<coven::FileId>) -> Result<R, E>
            + Send
            + 'static,
    ) -> Result<R, E>
    where
        T: Send + 'static,
        R: Send + 'static,
        E: coven::WriteFailure + Send + 'static,
    {
        let namespace = originals.namespace;
        let budget = originals.budget.clone();
        let read = originals
            .files
            .iter()
            .map(|(prepared, place)| (prepared.original.clone(), *place))
            .collect();
        let stage = Arc::new(stage);
        let sql = move |write: WriteContext<'_>, (value, ids)| sql(write, value, ids);
        let first = staging_originals(Arc::clone(&stage), originals);
        match self.stage_and_write(first, sql).await? {
            Staged::Written(written) => Ok(written),
            Staged::BeforeSetup(sql) => {
                let again = Originals::read_again(namespace, read, budget).await?;
                finished(self.stage_and_write(staging_originals(stage, again), sql).await?)
            }
        }
    }

    /// Stage with `stage`, then run `sql` in a write that takes the staged
    /// files. The staging's future is boxed, as the write's is, to keep
    /// coven's buffers off the caller's async stack.
    async fn stage_and_write<T, R, E, S>(
        &self,
        stage: impl FnOnce(&mut coven::WriteBatch<'_>) -> Result<T, E> + Send + 'static,
        sql: S,
    ) -> Result<Staged<R, S>, E>
    where
        T: Send + 'static,
        R: Send + 'static,
        E: coven::WriteFailure + Send + 'static,
        S: for<'ctx> FnOnce(WriteContext<'ctx>, T) -> Result<R, E> + Send + 'static,
    {
        let staged = self.reported(Box::pin(self.inner.handle.stage_files(stage)).await)?;
        let refused = Arc::new(Mutex::new(None));
        let refusal = Arc::clone(&refused);
        let written = self
            .write(move |write| match write.sql.put_staged(staged) {
                Ok(value) => sql(write, value),
                Err(DbError::StagedBeforeSetup) => {
                    *refusal.lock().expect("no holder of a refused write panics") = Some(sql);
                    Err(DbError::StagedBeforeSetup.into())
                }
                Err(error) => Err(error.into()),
            })
            .await;
        let refused = refused.lock().expect("no holder of a refused write panics").take();
        match (written, refused) {
            (Ok(written), _) => Ok(Staged::Written(written)),
            (Err(_), Some(sql)) => Ok(Staged::BeforeSetup(sql)),
            (Err(error), None) => Err(error),
        }
    }
}

/// A staging of `originals` after what `stage` stages: what `stage` returned
/// and the originals' ids.
fn staging_originals<T, E>(
    stage: Arc<impl Fn(&mut coven::WriteBatch<'_>) -> Result<T, E> + Send + Sync + 'static>,
    originals: Originals,
) -> impl FnOnce(&mut coven::WriteBatch<'_>) -> Result<(T, Vec<coven::FileId>), E> + Send + 'static
{
    move |batch| {
        let value = stage(batch)?;
        let ids = originals
            .files
            .into_iter()
            .map(|(original, place)| batch.put_user_file(originals.namespace, original, place))
            .collect();
        Ok((value, ids))
    }
}

/// How a second staging's write ended. This computer keeps the library from
/// its setup on, so a second staging finds it keeping the library already.
fn finished<R, S, E: coven::WriteFailure>(staged: Staged<R, S>) -> Result<R, E> {
    match staged {
        Staged::Written(written) => Ok(written),
        Staged::BeforeSetup(_) => Err(DbError::StagedBeforeSetup.into()),
    }
}

#[cfg(test)]
#[path = "staged_writes_tests.rs"]
mod tests;
