//! `--recursive` directory filter: matches the directory itself and its
//! descendants only — never prefix-sharing siblings, never LIKE wildcards.

use omniscient::{CommandRecord, SearchQuery, Storage};

fn tmp_db(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omniscient-rec-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("history.db")
}

/// Stores one command per directory; each command is `echo <dir>`.
fn storage_with(name: &str, dirs: &[&str]) -> (Storage, std::path::PathBuf) {
    let db = tmp_db(name);
    let storage = Storage::new(&db).expect("storage");
    for dir in dirs {
        let rec = CommandRecord::new(
            format!("echo {dir}"),
            chrono::Utc::now(),
            0,
            1,
            dir.to_string(),
            String::from("other"),
        );
        storage.insert(&rec).expect("insert");
    }
    (storage, db)
}

/// Replaces the FTS5 table (after inserts) with a dangling view, then reopens
/// storage, so the FTS5 text query fails to prepare and `Storage::search` must
/// take its `search_with_like` fallback.
fn break_fts(storage: Storage, db: &std::path::Path) -> Storage {
    drop(storage);
    let conn = rusqlite::Connection::open(db).expect("open raw");
    conn.execute_batch(
        "DROP TRIGGER commands_ai; DROP TRIGGER commands_ad; DROP TRIGGER commands_au;
         DROP TABLE commands_fts;
         CREATE TABLE gone(command TEXT);
         CREATE VIEW commands_fts AS SELECT rowid, command FROM gone;
         DROP TABLE gone;",
    )
    .expect("replace fts");
    drop(conn);
    Storage::new(db).expect("reopen storage")
}

fn search_dirs(storage: &Storage, dir: &str, recursive: bool, text: Option<&str>) -> Vec<String> {
    let query = SearchQuery {
        text: text.map(String::from),
        working_dir: Some(dir.to_string()),
        recursive,
        limit: 100,
        ..SearchQuery::default()
    };
    let mut dirs: Vec<String> = storage
        .search(&query)
        .expect("search")
        .into_iter()
        .map(|r| r.working_dir)
        .collect();
    dirs.sort();
    dirs
}

#[test]
fn recursive_search_excludes_sibling_sharing_prefix() {
    let (s, _) = storage_with(
        "sibling",
        &["/work/app", "/work/app/sub/deep", "/work/app2"],
    );
    let got = search_dirs(&s, "/work/app", true, None);
    assert_eq!(got, vec!["/work/app", "/work/app/sub/deep"]);
}

#[test]
fn recursive_search_treats_underscore_literally() {
    let (s, _) = storage_with("underscore", &["/work/a_b", "/work/axb/s"]);
    let got = search_dirs(&s, "/work/a_b", true, None);
    assert_eq!(got, vec!["/work/a_b"]);
}

#[test]
fn recursive_search_treats_percent_literally() {
    let (s, _) = storage_with("percent", &["/w/a%b/x", "/w/aZZb/x"]);
    let got = search_dirs(&s, "/w/a%b", true, None);
    assert_eq!(got, vec!["/w/a%b/x"]);
}

#[test]
fn recursive_search_is_case_sensitive() {
    let (s, _) = storage_with("case", &["/work/app/x", "/work/APP/x"]);
    let got = search_dirs(&s, "/work/app", true, None);
    assert_eq!(got, vec!["/work/app/x"]);
}

#[test]
fn recursive_search_from_root_returns_everything() {
    let (s, _) = storage_with(
        "root",
        &["/work/app", "/work/app2", "/w/a%b/x", "/work/APP/x"],
    );
    let got = search_dirs(&s, "/", true, None);
    assert_eq!(
        got,
        vec!["/w/a%b/x", "/work/APP/x", "/work/app", "/work/app2"]
    );
}

#[test]
fn non_recursive_search_matches_exact_directory_only() {
    let (s, _) = storage_with("exact", &["/work/app", "/work/app/sub/deep", "/work/app2"]);
    let got = search_dirs(&s, "/work/app", false, None);
    assert_eq!(got, vec!["/work/app"]);
}

const FALLBACK_DIRS: &[&str] = &[
    "/work/app",
    "/work/app/sub/deep",
    "/work/app2",
    "/work/a_b",
    "/work/axb/s",
    "/work/APP/x",
];

#[test]
fn like_fallback_recursive_excludes_siblings_and_other_case() {
    let (s, db) = storage_with("fallback-app", FALLBACK_DIRS);
    let s = break_fts(s, &db);
    let got = search_dirs(&s, "/work/app", true, Some("echo"));
    assert_eq!(got, vec!["/work/app", "/work/app/sub/deep"]);
}

#[test]
fn like_fallback_recursive_treats_underscore_literally() {
    let (s, db) = storage_with("fallback-underscore", FALLBACK_DIRS);
    let s = break_fts(s, &db);
    let got = search_dirs(&s, "/work/a_b", true, Some("echo"));
    assert_eq!(got, vec!["/work/a_b"]);
}
