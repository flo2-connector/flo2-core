//! Interface 1, section 8, RocksDB only: "a scan of far more keys than fit the memory limit completes in bounded
//! memory".
//!
//! Its own test program, because the memory limit is set once for the whole process.

use store::{
    Batch, Direction, Durability, KeyRange, KeySpace, OpenMode, Place, ReadBy, Store,
    memory_in_use, set_commit_durability, set_memory_limit,
};

const LIMIT: usize = 4 * 1024 * 1024;
const KEYS: usize = 128 * 1024;
const VALUE_BYTES: usize = 512;
/// 64 MiB of values: sixteen times the limit.
const SCANNED: usize = KEYS * VALUE_BYTES;

/// The process's resident memory, in bytes.
fn resident() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
    let line = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .expect("a VmRSS line");
    let kilobytes: usize = line
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .expect("a number of kB");
    kilobytes * 1024
}

#[test]
fn a_scan_of_far_more_keys_than_fit_the_memory_limit_completes_in_bounded_memory() {
    set_memory_limit(LIMIT).expect("set before any store opens");
    set_commit_durability(Durability::LeftToSystem);
    let folder = tempfile::tempdir().expect("a temporary folder");
    let place = Place::Folder(folder.path().join("store"));
    let spaces = [KeySpace::new("big", ReadBy::FixedPrefix(4))];

    let store = Store::open(&place, &spaces, OpenMode::MakeNew).unwrap();
    // Writing is not what this check is about, and the budget does not hold while writing under a limit this
    // small: RocksDB's write buffers, charged to the cache, outgrow it (the budget's use measured 9.3 MiB under
    // this 4 MiB limit, nearly all of it write buffers). `tests/shared_budget.rs` is the check of the budget itself. The peak is reported here.
    let mut peak_writing = 0;
    for chunk in 0..(KEYS / 2048) {
        let mut batch = Batch::new();
        for i in (chunk * 2048)..((chunk + 1) * 2048) {
            let mut value = vec![(i % 251) as u8; VALUE_BYTES];
            value[..8].copy_from_slice(&(i as u64).to_be_bytes());
            batch.put("big", format!("bigk{i:08}"), value);
        }
        store.commit(batch).unwrap();
        peak_writing = peak_writing.max(memory_in_use().in_use);
    }
    store.close().unwrap();
    eprintln!(
        "writing: the budget's use peaked at {} KiB under a {} KiB limit",
        peak_writing >> 10,
        LIMIT >> 10
    );

    // Read back from table files, not from the write buffers.
    let store = Store::open(&place, &spaces, OpenMode::OpenExisting).unwrap();
    let view = store.view().unwrap();
    let before = resident();
    let mut peak_resident = before;
    let mut peak_in_use = 0;
    let mut seen = 0usize;
    let mut bytes = 0usize;
    for direction in [Direction::Forwards, Direction::Backwards] {
        for (n, pair) in view
            .scan("big", KeyRange::prefix("bigk"), direction)
            .unwrap()
            .enumerate()
        {
            let (_, value) = pair.unwrap();
            let i = if direction == Direction::Forwards {
                n
            } else {
                KEYS - 1 - n
            };
            assert_eq!(
                value[..8],
                (i as u64).to_be_bytes(),
                "{direction:?} key {n} out of order"
            );
            seen += 1;
            bytes += value.len();
            if n % 4096 == 0 {
                peak_resident = peak_resident.max(resident());
                peak_in_use = peak_in_use.max(memory_in_use().in_use);
            }
        }
    }
    assert_eq!(seen, 2 * KEYS);
    assert_eq!(bytes, 2 * SCANNED);
    let grew = peak_resident.saturating_sub(before);
    eprintln!(
        "scanned {} MiB twice under a {} MiB limit: resident memory grew by {} KiB, the budget's use peaked at {} KiB",
        SCANNED >> 20,
        LIMIT >> 20,
        grew >> 10,
        peak_in_use >> 10
    );
    assert!(
        peak_in_use <= LIMIT,
        "the budget's use peaked at {peak_in_use} bytes, over {LIMIT}"
    );
    assert!(
        grew < SCANNED / 4,
        "resident memory grew by {grew} bytes while scanning {SCANNED}"
    );
    drop(view);
    store.close().unwrap();
}
