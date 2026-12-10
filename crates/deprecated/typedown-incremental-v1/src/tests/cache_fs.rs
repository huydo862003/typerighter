// Filesystem-level cache tests: CacheSession open/finalize, disk roundtrip,
// multi-session chains, stale dir cleanup, corrupt-file fallback

#![cfg(feature = "session")]

use std::fs;
use std::path::PathBuf;

use crate::serial::format::fs::{CacheSession, session_sort_key};
use crate::tests::fixtures::identity::VersionConfig;

use super::fixtures::identity;
use super::utils::{finalize, make_db, open_session};
use identity::{Database as IdDb, InputId, InternedId};

// Basic open/finalize roundtrip through real files: cached entry must not recompute
#[test]
fn cache_session_should_serve_cached_query_after_disk_roundtrip() {
  let dir = tempfile::tempdir().unwrap();

  // Session 1: compute identity(7), finalize
  {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    let input = identity::IdInput::new(&db, 7);
    identity::identity(&db, input);
    finalize(session, &db);
  }

  // Session 2: load from disk, must serve identity(7) from cache
  {
    let (session, db) = open_session(dir.path());
    let db = db.expect("session 2 must load previous session");
    let input = identity::find_entry(
      identity::IdInput::iter(&db),
      |input| input.n(&db) == 7,
      "IdInput(7)",
    );
    identity::take_log();
    identity::identity(&db, input);
    let log = identity::take_log();
    assert!(
      log.is_empty(),
      "identity(7) must be cached after disk roundtrip: {log:?}"
    );
    finalize(session, &db);
  }
}

// Three disk sessions with no mutations must never recompute
#[test]
fn cache_session_should_not_recompute_across_three_unchanged_sessions() {
  let dir = tempfile::tempdir().unwrap();

  {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    let config = VersionConfig::new(&db, 1);
    identity::root_query_versioned_result(&db, config);
    finalize(session, &db);
  }

  for session_num in 2..=3 {
    let (session, db) = open_session(dir.path());
    let db = db.unwrap_or_else(|| panic!("session {session_num} must load previous"));
    let config = identity::find_entry(
      VersionConfig::iter(&db),
      |config| config.version(&db) == 1,
      "VersionConfig(1)",
    );
    identity::take_log();
    identity::root_query_versioned_result(&db, config);
    let log = identity::take_log();
    assert!(
      log.is_empty(),
      "session {session_num}: must not recompute when deps unchanged: {log:?}"
    );
    finalize(session, &db);
  }
}

// Mutation in session 2 must recompute and be cached in session 3
#[test]
fn cache_session_should_cache_recomputed_mutation_for_next_session() {
  let dir = tempfile::tempdir().unwrap();

  {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    let config = identity::VersionConfig::new(&db, 1);
    identity::root_query_versioned_result(&db, config);
    finalize(session, &db);
  }

  {
    let (session, db) = open_session(dir.path());
    let mut db = db.expect("session 2 must load");
    let config = identity::find_entry(
      VersionConfig::iter(&db),
      |config| config.version(&db) == 1,
      "VersionConfig(1)",
    );
    config.set_version(&mut db, 42);
    let result = identity::root_query_versioned_result(&db, config);
    assert_eq!(result.value(&db), 42);
    finalize(session, &db);
  }

  {
    let (session, db) = open_session(dir.path());
    let db = db.expect("session 3 must load");
    let config = identity::find_entry(
      VersionConfig::iter(&db),
      |config| config.version(&db) == 42,
      "VersionConfig(42)",
    );
    identity::take_log();
    let result = identity::root_query_versioned_result(&db, config);
    let log = identity::take_log();
    assert_eq!(result.value(&db), 42);
    assert!(
      log.is_empty(),
      "mutated result must be cached in session 3: {log:?}"
    );
    finalize(session, &db);
  }
}

// A stale working directory (no owner) must be cleaned up on the next open
#[test]
fn cache_session_should_remove_stale_working_directory_on_open() {
  let dir = tempfile::tempdir().unwrap();
  fs::create_dir_all(dir.path()).unwrap();

  // Create a fake stale working directory with no lock file
  let stale = dir.path().join("s-0000000000000-deadbeef-working");
  fs::create_dir_all(&stale).unwrap();
  // No lock file means no owner process

  let (session, _) = open_session(dir.path());
  drop(session);

  assert!(!stale.exists(), "stale working dir must be removed on open");
}

// Corrupt dep-graph file must cause open to start a clean session instead of panicking
#[test]
fn cache_session_should_start_clean_when_dependency_graph_is_corrupted() {
  let dir = tempfile::tempdir().unwrap();

  // Session 1: write a valid cache
  {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    identity::identity(&db, identity::IdInput::new(&db, 1));
    finalize(session, &db);
  }

  // Corrupt the dep-graph file in the finalized session dir
  let session_dir = fs::read_dir(dir.path())
    .unwrap()
    .filter_map(|entry| entry.ok())
    .find(|entry| {
      entry
        .file_name()
        .to_str()
        .is_some_and(|name| name.starts_with("s-") && !name.ends_with("-working"))
    })
    .expect("finalized session dir")
    .path();
  fs::write(session_dir.join("dep-graph.bin"), b"garbage data").unwrap();

  // Session 2 must open cleanly without panicking, returning no prior data
  let (session, prior) = open_session(dir.path());
  assert!(
    prior.is_none(),
    "corrupt cache must be ignored, got prior data"
  );
  drop(session);
}

// Old finalized session directories must be removed when a newer one exists
// GC keeps only the most recent and deletes the rest
#[test]
fn cache_session_should_remove_older_finalized_directories_on_open() {
  let dir = tempfile::tempdir().unwrap();

  // Run three sessions so three finalized dirs accumulate
  for index in 0u8..3 {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    identity::identity(&db, identity::IdInput::new(&db, index as usize));
    finalize(session, &db);
  }

  // Determine the expected survivor using the same sort key as GC
  let expected_survivor = {
    let mut dirs: Vec<PathBuf> = fs::read_dir(dir.path())
      .unwrap()
      .filter_map(|entry| entry.ok())
      .map(|entry| entry.path())
      .filter(|path| {
        path.is_dir()
          && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("s-") && !name.ends_with("-working"))
      })
      .collect();
    dirs.sort_unstable_by_key(|path| std::cmp::Reverse(session_sort_key(path)));
    dirs.into_iter().next().unwrap()
  };

  // Opening a 4th session triggers GC, which must remove all but the most recent
  let (session, _) = open_session(dir.path());
  drop(session);

  let finalized_dirs: Vec<_> = fs::read_dir(dir.path())
    .unwrap()
    .filter_map(|entry| entry.ok())
    .map(|entry| entry.path())
    .filter(|path| {
      path.is_dir()
        && path
          .file_name()
          .and_then(|name| name.to_str())
          .is_some_and(|name| name.starts_with("s-") && !name.ends_with("-working"))
    })
    .collect();

  assert_eq!(
    finalized_dirs.len(),
    1,
    "GC must keep only the most recent finalized session, found: {finalized_dirs:?}"
  );
  assert_eq!(
    finalized_dirs[0], expected_survivor,
    "GC must keep the most recent session dir"
  );
}

// A non-directory file named like a session dir must not be mistaken for a session
// Must not cause GC or loading to crash
#[test]
fn cache_session_should_ignore_non_directory_session_lookalike_file() {
  let dir = tempfile::tempdir().unwrap();

  // Place a regular file with a session-like name in the cache dir
  fs::write(dir.path().join("s-0000000000000-deadbeef-99"), b"not a dir").unwrap();

  // Open must not panic and must not load the file as a prior session
  let (session, prior) = open_session(dir.path());
  assert!(
    prior.is_none(),
    "a regular file with a session name must not be loaded as a session"
  );
  drop(session);
}

// Gitignore written on first open must not be overwritten if it already has custom content
#[test]
fn cache_session_should_preserve_existing_gitignore_on_open() {
  let parent = tempfile::tempdir().unwrap();
  let cache_dir = parent.path().join("cache");
  fs::create_dir_all(&cache_dir).unwrap();

  let gitignore = parent.path().join(".gitignore");
  fs::write(
    &gitignore,
    r"custom content
",
  )
  .unwrap();

  let (session, _) = CacheSession::open(&cache_dir).expect("open failed");
  drop(session);

  let content = fs::read_to_string(&gitignore).unwrap();
  assert_eq!(
    content,
    r"custom content
",
    "existing .gitignore must not be overwritten by CacheSession::open"
  );
}

// Values inside interned blobs must survive a disk roundtrip exactly
// Catches parser offset bugs in read_interned_blobs / write_interned_blobs
#[test]
fn cache_session_should_preserve_interned_blob_values_across_disk_roundtrip() {
  let dir = tempfile::tempdir().unwrap();

  // Session 1: intern several distinct values
  {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    for number in [0usize, 1, 100, 999] {
      identity::IdInput::new(&db, number);
    }
    finalize(session, &db);
  }

  // Session 2: all interned values must be present and have correct content
  {
    let (session, db) = open_session(dir.path());
    let db = db.expect("session 2 must load previous session");
    for number in [0usize, 1, 100, 999] {
      let found = identity::IdInput::iter(&db)
        .into_iter()
        .any(|input| input.n(&db) == number);
      assert!(found, "IdInput(n={number}) must survive disk roundtrip");
    }
    finalize(session, &db);
  }
}

// Corrupt interned-blobs file must cause open to start a clean session
#[test]
fn cache_session_should_start_clean_when_interned_blobs_are_corrupted() {
  let dir = tempfile::tempdir().unwrap();

  {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    identity::identity(&db, identity::IdInput::new(&db, 42));
    finalize(session, &db);
  }

  let session_dir = fs::read_dir(dir.path())
    .unwrap()
    .filter_map(|entry| entry.ok())
    .find(|entry| {
      entry
        .file_name()
        .to_str()
        .is_some_and(|name| name.starts_with("s-") && !name.ends_with("-working"))
    })
    .expect("finalized session dir")
    .path();
  fs::write(session_dir.join("interned-blobs.bin"), b"corrupt").unwrap();

  let (session, prior) = open_session(dir.path());
  assert!(
    prior.is_none(),
    "corrupt interned-blobs must be ignored, got prior data"
  );
  drop(session);
}

// Two sessions can open concurrently: reader gets shared lock while writer holds working dir
#[test]
fn cache_session_should_allow_concurrent_read_sessions() {
  let dir = tempfile::tempdir().unwrap();

  // Write a valid session first
  {
    let (session, _) = open_session(dir.path());
    let db: IdDb = make_db();
    identity::identity(&db, identity::IdInput::new(&db, 5));
    finalize(session, &db);
  }

  // Open two sessions simultaneously without finalizing either
  let (session_a, db_a) = open_session(dir.path());
  let (session_b, db_b) = open_session(dir.path());

  // Both must see the previous session's data
  assert!(db_a.is_some(), "session A must load previous session");
  assert!(db_b.is_some(), "session B must load previous session");

  drop(session_a);
  drop(session_b);
}
