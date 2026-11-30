//! Public dump API controls for an owned normal-dependency wrapper.
//! All input is authored in memory or in an automatically removed directory.
use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

#[derive(Clone, Copy)]
enum Fault {
    Write,
    Zero,
    Flush,
}

#[derive(Default)]
struct Calls {
    writes: usize,
    flushes: usize,
}

struct Sink {
    fault: Fault,
    calls: Rc<RefCell<Calls>>,
}

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.calls.borrow_mut().writes += 1;
        match self.fault {
            Fault::Write => Err(io::Error::other("Authored write failure")),
            Fault::Zero => Ok(0),
            Fault::Flush => Ok(bytes.len()),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        self.calls.borrow_mut().flushes += 1;
        if matches!(self.fault, Fault::Flush) {
            Err(io::Error::other("Authored final flush failure"))
        } else {
            Ok(())
        }
    }
}

fn rejects(fault: Fault) {
    let calls = Rc::new(RefCell::new(Calls::default()));
    let result = syntect::dumps::dump_to_writer(
        &vec![7_u8; 32],
        Sink {
            fault,
            calls: calls.clone(),
        },
    );
    assert!(
        calls.borrow().writes > 0,
        "The output writer must be reached"
    );
    assert!(
        result.is_err(),
        "An incomplete dump must not report success"
    );
    if matches!(fault, Fault::Flush) {
        assert_eq!(calls.borrow().flushes, 1);
    }
}

#[test]
fn writer_returns_buffered_output_error() {
    rejects(Fault::Write);
}

#[test]
fn writer_returns_zero_write_error() {
    rejects(Fault::Zero);
}

#[test]
fn writer_returns_final_flush_error() {
    rejects(Fault::Flush);
}

#[test]
fn reader_rejects_empty_unit_dump() {
    let result: bincode::Result<()> = syntect::dumps::from_reader(&[][..]);
    assert!(
        result.is_err(),
        "A unit value still needs a complete zlib stream"
    );
}

#[test]
fn reader_rejects_missing_checksum_after_complete_value() {
    let compressed = syntect::dumps::dump_binary(&42_u8);
    assert!(compressed.len() > 4);
    let result: bincode::Result<u8> =
        syntect::dumps::from_reader(&compressed[..compressed.len() - 4]);
    assert!(
        result.is_err(),
        "Decoded bytes do not replace a complete checksum"
    );
}

#[test]
fn complete_empty_small_and_large_values_roundtrip() {
    let unit = syntect::dumps::dump_binary(&());
    syntect::dumps::from_reader::<(), _>(unit.as_slice()).unwrap();
    for size in [0, 32, 50_000] {
        let original: Vec<u8> = (0_u8..=255).cycle().take(size).collect();
        let compressed = syntect::dumps::dump_binary(&original);
        let decoded: Vec<u8> = syntect::dumps::from_reader(compressed.as_slice()).unwrap();
        assert_eq!(decoded, original);
    }
}

#[test]
fn complete_bytes_match_explicit_existing_format() {
    let original = vec!["Saved syntax resource".to_owned(), "second value".into()];
    let plain = bincode::serialize(&original).unwrap();
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(&plain).unwrap();
    let expected = encoder.finish().unwrap();
    assert_eq!(syntect::dumps::dump_binary(&original), expected);
}

#[test]
fn uncompressed_reader_keeps_existing_value_and_trailing_data_policy() {
    let original = vec!["Uncompressed resource".to_owned()];
    let mut plain = bincode::serialize(&original).unwrap();
    plain.extend_from_slice(b"retained trailing bytes");
    let decoded: Vec<String> = syntect::dumps::from_uncompressed_data(&plain).unwrap();
    assert_eq!(decoded, original);
}

#[cfg(target_os = "linux")]
#[test]
fn uncompressed_file_returns_delayed_output_error() {
    use std::path::PathBuf;
    use std::process::Command;

    const CHILD_PATH: &str = "PHOTOSORTER_SYNTECT_LIMITED_FILE";
    if let Some(path) = std::env::var_os(CHILD_PATH) {
        let path = PathBuf::from(path);
        let result = syntect::dumps::dump_to_uncompressed_file(&[1_u8, 2, 3], &path);
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 0);
        assert!(
            result.is_err(),
            "A failed buffered file write must be returned"
        );
        return;
    }

    struct Temporary(PathBuf);
    impl Drop for Temporary {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let path = std::env::temp_dir().join(format!(
        "photosorter-syntect-file-limit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&path).unwrap();
    let temporary = Temporary(path);
    let output = Command::new("/usr/bin/python3")
        .args([
            "-B",
            "-c",
            "import os,resource,signal,sys;signal.signal(signal.SIGXFSZ,signal.SIG_IGN);resource.setrlimit(resource.RLIMIT_FSIZE,(0,0));os.execv(sys.argv[1],sys.argv[1:])",
        ])
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "contracts::uncompressed_file_returns_delayed_output_error",
            "--test-threads=1",
        ])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C.UTF-8")
        .env(CHILD_PATH, temporary.0.join("resource.packdump"))
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success() && text.contains("test result: ok. 1 passed; 0 failed; 0 ignored;"),
        "The one-case file-limit child must pass: {text} {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
