//! Neutral filesystem traversal regressions over automatically cleaned owned fixtures.
#![cfg(unix)]
use std::{
    ffi::OsString,
    fs,
    os::unix::{
        ffi::OsStringExt,
        fs::{MetadataExt, symlink},
    },
    path::{Path, PathBuf},
};
use walkdir::{DirEntry, DirEntryExt, WalkDir};
#[derive(Debug)]
struct Fixture(PathBuf);
impl Fixture {
    fn path(&self) -> &Path {
        &self.0
    }
    fn within(parent: &Path, name: &str) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        for _ in 0..100 {
            let path = parent.join(format!(
                "agent-traversal-{}-{}-{name}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create owned test fixture: {error}"),
            }
        }
        panic!("could not create unique owned test fixture");
    }
}
impl std::ops::Deref for Fixture {
    type Target = Path;
    fn deref(&self) -> &Path {
        self.path()
    }
}
impl AsRef<Path> for Fixture {
    fn as_ref(&self) -> &Path {
        self.path()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0)
            && !std::thread::panicking()
        {
            panic!("clean owned test fixture: {error}");
        }
    }
}
fn root(name: &str) -> Fixture {
    Fixture::within(&std::env::temp_dir(), name)
}
fn names(p: &Path, walk: WalkDir) -> Vec<String> {
    walk.into_iter()
        .map(|e| {
            e.unwrap()
                .path()
                .strip_prefix(p)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}
#[test]
fn root_symlink_options() {
    let p = root("root_links");
    fs::create_dir(p.join("target")).unwrap();
    fs::write(p.join("target/item"), b"x").unwrap();
    symlink("target", p.join("link")).unwrap();
    let link = p.join("link");
    let entries: Vec<_> = WalkDir::new(&link)
        .sort_by_file_name()
        .into_iter()
        .map(Result::unwrap)
        .collect();
    assert_eq!(entries.len(), 2);
    assert!(entries[0].path_is_symlink());
    assert!(entries[0].file_type().is_symlink());
    assert!(entries[0].metadata().unwrap().file_type().is_symlink());
    assert_eq!(entries[1].path(), link.join("item"));
    assert_eq!(
        WalkDir::new(&link)
            .follow_root_links(false)
            .into_iter()
            .count(),
        1
    );
    let e: Vec<_> = WalkDir::new(&link)
        .follow_links(true)
        .follow_root_links(false)
        .into_iter()
        .map(Result::unwrap)
        .collect();
    assert_eq!(e.len(), 2);
    assert!(e[0].path_is_symlink());
    assert!(e[0].file_type().is_dir());
    assert!(e[0].metadata().unwrap().is_dir());
}
#[test]
fn depth_setters_clamp_in_call_order() {
    let p = root("depth");
    fs::create_dir_all(p.join("a/b/c")).unwrap();
    let depths = |w: WalkDir| {
        w.into_iter()
            .map(|e| e.unwrap().depth())
            .collect::<Vec<_>>()
    };
    assert_eq!(depths(WalkDir::new(&p).min_depth(3).max_depth(1)), vec![3]);
    assert_eq!(depths(WalkDir::new(&p).max_depth(1).min_depth(3)), vec![1]);
}
#[test]
fn pre_order_filter_prunes() {
    let p = root("pre");
    fs::create_dir(p.join("a")).unwrap();
    fs::write(p.join("a/inside"), b"x").unwrap();
    fs::write(p.join("z"), b"z").unwrap();
    let got: Vec<_> = WalkDir::new(&p)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| e.file_name() != "a")
        .map(|e| {
            e.unwrap()
                .path()
                .strip_prefix(&p)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(got, vec!["", "z"]);
}
#[test]
fn post_order_filter_keeps_later_sibling() {
    let p = root("post");
    fs::create_dir(p.join("a")).unwrap();
    fs::write(p.join("a/inside"), b"x").unwrap();
    fs::write(p.join("z"), b"z").unwrap();
    let got: Vec<_> = WalkDir::new(&p)
        .sort_by_file_name()
        .contents_first(true)
        .into_iter()
        .filter_entry(|e| e.file_name() != "a")
        .map(|e| {
            e.unwrap()
                .path()
                .strip_prefix(&p)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(got, vec!["a/inside", "z", ""]);
}
#[test]
fn min_depth_entries_bypass_predicate() {
    let p = root("min_filter");
    fs::create_dir(p.join("a")).unwrap();
    fs::write(p.join("a/item"), b"x").unwrap();
    let mut depths = Vec::new();
    let entries: Vec<_> = WalkDir::new(&p)
        .min_depth(1)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            depths.push(e.depth());
            false
        })
        .collect();
    assert!(entries.is_empty());
    assert_eq!(depths, vec![1]);
}
#[test]
fn tiny_descriptor_budget_keeps_finite_entries() {
    let p = root("budget");
    for i in 0..8 {
        let dir = p.join((0..=i).map(|_| "d").collect::<Vec<_>>().join("/"));
        fs::create_dir_all(&dir).unwrap();
        for n in ["a", "b", "c"] {
            fs::write(dir.join(n), b"x").unwrap();
        }
    }
    let normal = names(&p, WalkDir::new(&p).sort_by_file_name());
    let tiny = names(&p, WalkDir::new(&p).max_open(0).sort_by_file_name());
    assert_eq!(normal.len(), 33);
    assert_eq!(normal, tiny);
}
#[test]
fn sorted_and_contents_first_orders() {
    let p = root("sort");
    fs::create_dir(p.join("b")).unwrap();
    fs::write(p.join("b/inside"), b"x").unwrap();
    fs::write(p.join("a"), b"x").unwrap();
    assert_eq!(
        names(&p, WalkDir::new(&p).sort_by_file_name()),
        vec!["", "a", "b", "b/inside"]
    );
    assert_eq!(
        names(
            &p,
            WalkDir::new(&p)
                .sort_by_key(|e| std::cmp::Reverse(e.file_name().to_owned()))
                .contents_first(true)
        ),
        vec!["b/inside", "b", "a", ""]
    );
}
#[test]
fn broken_link_context_and_original_io_error() {
    let p = root("broken");
    symlink("missing", p.join("link")).unwrap();
    let mut items = WalkDir::new(&p)
        .follow_links(true)
        .sort_by_file_name()
        .into_iter();
    assert_eq!(items.next().unwrap().unwrap().path(), p.path());
    let err = items.next().unwrap().unwrap_err();
    assert_eq!(err.path(), Some(p.join("link").as_path()));
    assert_eq!(err.depth(), 1);
    assert!(err.loop_ancestor().is_none());
    assert_eq!(err.io_error().unwrap().kind(), std::io::ErrorKind::NotFound);
    assert_eq!(
        err.into_io_error().unwrap().kind(),
        std::io::ErrorKind::NotFound
    );
    assert!(items.next().is_none());
    assert!(items.next().is_none());
}
#[test]
fn ancestor_loop_context_survives_conversion() {
    let p = root("loop");
    fs::create_dir(p.join("a")).unwrap();
    symlink("..", p.join("a/back")).unwrap();
    let err = WalkDir::new(&p)
        .follow_links(true)
        .into_iter()
        .find_map(Result::err)
        .unwrap();
    assert_eq!(err.path(), Some(p.join("a/back").as_path()));
    assert_eq!(err.loop_ancestor(), Some(p.path()));
    assert_eq!(err.depth(), 2);
    assert!(err.io_error().is_none());
    let wrapped: std::io::Error = err.into();
    assert_eq!(wrapped.kind(), std::io::ErrorKind::Other);
    let inner = wrapped
        .get_ref()
        .unwrap()
        .downcast_ref::<walkdir::Error>()
        .unwrap();
    assert_eq!(inner.loop_ancestor(), Some(p.path()));
}
#[test]
fn cached_entry_type_and_inode_are_not_fresh_metadata() {
    let p = root("metadata");
    let path = p.join("a");
    fs::write(&path, b"old").unwrap();
    let held = fs::File::open(&path).unwrap();
    let old = held.metadata().unwrap();
    let entry = WalkDir::new(&path).into_iter().next().unwrap().unwrap();
    assert_eq!(entry.ino(), old.ino());
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(entry.file_type().is_file());
    assert!(entry.metadata().unwrap().is_dir());
    assert_eq!(entry.ino(), old.ino());
    assert_ne!(entry.ino(), entry.metadata().unwrap().ino());
    assert_eq!(entry.clone().into_path(), path);
    drop(held);
}
#[test]
fn non_utf8_names_round_trip() {
    let p = root("bytes");
    let name = OsString::from_vec(vec![b'x', 0xff]);
    fs::write(p.join(&name), b"x").unwrap();
    let e = WalkDir::new(&p)
        .min_depth(1)
        .into_iter()
        .next()
        .unwrap()
        .unwrap();
    assert_eq!(e.file_name(), name.as_os_str());
    assert!(e.file_name().to_str().is_none());
    assert_eq!(e.path(), p.join(&name));
    assert!(e.metadata().unwrap().is_file());
}
#[test]
#[ignore = "requires an explicitly supplied owned foreign tmpfs fixture"]
fn owned_foreign_device_boundary() {
    let p = root("device");
    let parent = PathBuf::from(
        std::env::var_os("WALKDIR_FOREIGN_FIXTURE").expect("owned foreign tmpfs fixture required"),
    );
    let foreign = Fixture::within(&parent, "foreign");
    assert_ne!(
        fs::metadata(&p).unwrap().dev(),
        fs::metadata(&foreign).unwrap().dev()
    );
    fs::write(foreign.join("foreign-item"), b"owned synthetic fixture").unwrap();
    symlink(foreign.path(), p.join("link")).unwrap();
    let limited = names(
        &p,
        WalkDir::new(&p)
            .follow_links(true)
            .same_file_system(true)
            .sort_by_file_name(),
    );
    let unrestricted = names(&p, WalkDir::new(&p).follow_links(true).sort_by_file_name());
    assert_eq!(limited, vec!["", "link"]);
    assert_eq!(unrestricted, vec!["", "link", "link/foreign-item"]);
}
fn _type_marker(_: &DirEntry) {}

#[test]
fn distinct_predicate_chains_prune_both() {
    let p = root("chain_distinct");
    fs::create_dir(p.join("skip")).unwrap();
    fs::write(p.join("skip/inside"), b"x").unwrap();
    fs::create_dir(p.join("keep")).unwrap();
    fs::write(p.join("keep/item"), b"x").unwrap();
    fs::write(p.join(".hidden"), b"x").unwrap();
    let got: Vec<_> = WalkDir::new(&p)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| e.file_name() != "skip")
        .filter_entry(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .filter_entry(|e| e.depth() < 3)
        .map(|e| {
            e.unwrap()
                .path()
                .strip_prefix(&p)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(got, vec!["", "keep", "keep/item"]);
}
#[test]
fn same_predicate_three_chains_are_fused() {
    let p = root("chain_same");
    fs::write(p.join("item"), b"x").unwrap();
    fn accept(_: &DirEntry) -> bool {
        true
    }
    let f: fn(&DirEntry) -> bool = accept;
    let mut it = WalkDir::new(&p)
        .into_iter()
        .filter_entry(f)
        .filter_entry(f)
        .filter_entry(f);
    fn fused<I: std::iter::FusedIterator>(_: &I) {}
    fused(&it);
    assert!(it.next().unwrap().is_ok());
    assert!(it.next().unwrap().is_ok());
    assert!(it.next().is_none());
    assert!(it.next().is_none());
}
#[test]
fn nested_manual_skip_delegates() {
    let p = root("chain_skip");
    fs::create_dir(p.join("a")).unwrap();
    fs::write(p.join("a/inside"), b"x").unwrap();
    fs::write(p.join("z"), b"x").unwrap();
    let mut it = WalkDir::new(&p)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|_| true)
        .filter_entry(|_| true);
    assert_eq!(it.next().unwrap().unwrap().depth(), 0);
    assert_eq!(it.next().unwrap().unwrap().file_name(), "a");
    it.skip_current_dir();
    assert_eq!(it.next().unwrap().unwrap().file_name(), "z");
    assert!(it.next().is_none());
    it.skip_current_dir();
    assert!(it.next().is_none());
}
#[test]
fn post_order_chains_keep_siblings() {
    let p = root("chain_post");
    fs::create_dir(p.join("a")).unwrap();
    fs::write(p.join("a/inside"), b"x").unwrap();
    fs::write(p.join("z"), b"x").unwrap();
    let got: Vec<_> = WalkDir::new(&p)
        .sort_by_file_name()
        .contents_first(true)
        .into_iter()
        .filter_entry(|e| e.file_name() != "a")
        .filter_entry(|_| true)
        .map(|e| {
            e.unwrap()
                .path()
                .strip_prefix(&p)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(got, vec!["a/inside", "z", ""]);
}
#[test]
fn nested_errors_bypass_predicates() {
    let p = root("chain_errors");
    symlink("missing", p.join("broken")).unwrap();
    let (mut first, mut second) = (0, 0);
    let got: Vec<_> = WalkDir::new(&p)
        .follow_links(true)
        .into_iter()
        .filter_entry(|_| {
            first += 1;
            true
        })
        .filter_entry(|_| {
            second += 1;
            true
        })
        .collect();
    assert_eq!((first, second), (1, 1));
    assert_eq!(got.len(), 2);
    assert!(got[0].is_ok());
    assert_eq!(
        got[1].as_ref().unwrap_err().io_error().unwrap().kind(),
        std::io::ErrorKind::NotFound
    );
}
#[test]
fn nested_min_depth_keeps_predicate_contract() {
    let p = root("chain_depth");
    fs::create_dir(p.join("a")).unwrap();
    fs::write(p.join("a/item"), b"x").unwrap();
    let got: Vec<_> = WalkDir::new(&p)
        .min_depth(1)
        .into_iter()
        .filter_entry(|e| {
            assert!(e.depth() > 0);
            true
        })
        .filter_entry(|e| {
            assert!(e.depth() > 0);
            true
        })
        .collect();
    assert_eq!(got.len(), 2);
    assert!(got.into_iter().all(|e| e.is_ok()));
}

#[test]
fn selected_syntect_theme_discovery_keeps_paths_and_propagates_walk_errors() {
    let p = root("syntect-parent");
    fs::create_dir(p.join("a")).unwrap();
    for name in [
        "a/item.tmTheme",
        "a/.hidden.tmTheme",
        "z.TMTHEME",
        "a/ignore.txt",
    ] {
        fs::write(p.join(name), b"discovery-only fixture").unwrap();
    }
    symlink("a", p.join("alias")).unwrap();
    let mut found = syntect::highlighting::ThemeSet::discover_theme_paths(p.path())
        .unwrap()
        .into_iter()
        .map(|path| path.strip_prefix(p.path()).unwrap().to_path_buf())
        .collect::<Vec<_>>();
    found.sort();
    let expected = [
        "a/.hidden.tmTheme",
        "a/item.tmTheme",
        "alias/.hidden.tmTheme",
        "alias/item.tmTheme",
        "z.TMTHEME",
    ]
    .map(PathBuf::from);
    assert_eq!(found, expected);

    symlink("missing", p.join("dangling")).unwrap();
    let error = syntect::highlighting::ThemeSet::discover_theme_paths(p.path()).unwrap_err();
    assert!(matches!(error, syntect::LoadingError::WalkDir(_)));
}
