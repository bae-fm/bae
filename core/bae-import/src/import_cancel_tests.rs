use super::*;

/// What an import's work ended with, in a word.
fn ended(end: &Result<&str, ImportStop>) -> &'static str {
    match end {
        Ok(_) => "ran",
        Err(ImportStop::Dropped) => "dropped",
        Err(ImportStop::Failed(_)) => "failed",
    }
}

#[tokio::test]
async fn the_running_import_s_work_is_dropped() {
    let cancels = ImportCancels::new();
    let dropping = cancels.clone();
    let end = cancels
        .run("import-1", async move {
            dropping.drop_work("import-1");
            std::future::pending().await
        })
        .await;

    assert_eq!(ended(&end), "dropped");
}

/// A cancel of an import that the worker has not reached leaves the one it
/// runs alone.
#[tokio::test]
async fn a_cancel_of_another_import_leaves_the_running_one() {
    let cancels = ImportCancels::new();
    let dropping = cancels.clone();
    let end = cancels
        .run("import-1", async move {
            dropping.drop_work("import-2");
            Ok("ran")
        })
        .await;

    assert_eq!(ended(&end), "ran");
}

/// A cancel that lands between the work's last await and its write is refused
/// at the write.
#[tokio::test]
async fn dropped_work_cannot_begin_writing() {
    let cancels = ImportCancels::new();
    let writing = cancels.clone();
    let end = cancels
        .run("import-1", async move {
            writing.drop_work("import-1");
            writing.begin_writing()?;
            Ok("written")
        })
        .await;

    assert_eq!(ended(&end), "dropped");
}

/// An import whose command the worker takes after its stop never runs.
#[tokio::test]
async fn no_import_runs_after_a_stop() {
    let cancels = ImportCancels::new();
    cancels.cancel_for_stop();

    let end =
        cancels.run("import-1", async { panic!("an import taken after a stop never runs") }).await;

    assert_eq!(ended(&end), "dropped");
}

#[tokio::test]
async fn a_stop_leaves_an_import_that_is_writing_its_release() {
    let cancels = ImportCancels::new();
    let writing = cancels.clone();
    let end = cancels
        .run("import-1", async move {
            writing.begin_writing()?;
            writing.cancel_for_stop();
            Ok("written")
        })
        .await;

    assert_eq!(ended(&end), "ran");
}
