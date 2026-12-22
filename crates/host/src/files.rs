//! Hosted, the open-file limit (detailed design 13, file `files.rs`; section 6, "Open files"): raised at start,
//! checked against the designs that may be open at once, and read for `/readyz`.
//!
//! Drawn from reflow2 0.105.0's `file_handles.rs`, with its numbers and its words, `flo2-core` where reflow2 names
//! itself. Three bounds meet in one process, and nothing else compares them: the designs open at once
//! (`--registry-max-open`), chosen for memory; the table files one store may keep open
//! ([`store::MAX_OPEN_FILES_PER_STORE`], detailed design 1, choice C6); and the process's soft open-file limit,
//! whatever the host gives. Docker's soft limit is 1024 unless set, under a hard limit of 524288: on 2026-10-28
//! flo2.io opened all 64 of its designs under it, and the last two failed with "Too many open files".
//!
//! 1. [`raise_to_hard_limit`]: hosted, the soft limit is raised to the hard one before anything is opened.
//! 2. [`Budget::warning`]: then `designs × (64 + 12) + 32` is checked against the soft limit, and when it does not
//!    fit, the operator is warned with the three numbers and which to change. It never refuses to start: designs
//!    with few table files use far fewer than the worst case.
//! 3. [`headroom`] and [`headroom_line`]: `/readyz` says the files open now against the limit (`probes.rs`), so the
//!    shortfall shows before a design is refused. Counted from `/proc/self/fd` on Linux; anywhere else the count is
//!    said to be unknown rather than guessed.

/// Files one open design keeps open besides its table files, with an allowance for those it opens for a moment
/// (reflow2's `FIXED_FILES_PER_DESIGN`, measured on 2026-10-28: the write-ahead log, the manifest, the lock, the
/// store's own log, two handles on its folder and the text index's lock, and five more for a moment).
pub const FIXED_FILES_PER_DESIGN: u64 = 12;

/// Files the program keeps open whatever it serves, with room for the connections it is answering (reflow2's
/// `PROCESS_OWN_FILES`).
pub const PROCESS_OWN_FILES: u64 = 32;

/// The table files one store may keep open: the number the store is opened with, read from `store`, so the two
/// cannot drift.
fn per_store_cap() -> u64 {
    u64::try_from(store::MAX_OPEN_FILES_PER_STORE).unwrap_or(0)
}

/// The process's open-file limit. `u64::MAX` stands for unlimited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileLimit {
    /// The limit in force: no file can be opened past it.
    pub soft: u64,
    /// How far the process may raise `soft` on its own.
    pub hard: u64,
}

/// The process's open-file limit, or `None` where there is none to read (not Unix).
fn file_limit() -> Option<FileLimit> {
    #[cfg(unix)]
    {
        let limit = rustix::process::getrlimit(rustix::process::Resource::Nofile);
        Some(FileLimit {
            soft: limit.current.unwrap_or(u64::MAX),
            hard: limit.maximum.unwrap_or(u64::MAX),
        })
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// What [`raise_to_hard_limit`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Raise {
    /// The soft limit already stood at the hard one.
    AlreadyAtHard(FileLimit),
    /// Raised from `before` to `after`.
    Raised { before: FileLimit, after: FileLimit },
    /// It could not be raised; the sentence says what was tried and why not.
    Failed { before: FileLimit, why: String },
    /// This platform has no open-file limit to raise (not Unix).
    #[cfg_attr(unix, allow(dead_code))] // made only where there is no limit
    NoLimitHere,
}

impl Raise {
    /// The limit in force after the attempt, if there is one.
    pub fn limit(&self) -> Option<FileLimit> {
        match self {
            Raise::AlreadyAtHard(l) => Some(*l),
            Raise::Raised { after, .. } => Some(*after),
            Raise::Failed { before, .. } => Some(*before),
            Raise::NoLimitHere => None,
        }
    }

    /// The line for the operator, in reflow2's words, or `None` when there is nothing worth saying.
    pub fn sentence(&self) -> Option<String> {
        match self {
            Raise::Raised { before, after } => Some(format!(
                "flo2-core: raised this server's open-file limit from {} to {} (the hard limit this host allows), so \
                 the designs it holds open have room for their files.",
                count(before.soft),
                count(after.soft)
            )),
            Raise::Failed { before, why } => Some(format!(
                "flo2-core: could not raise this server's open-file limit from {} toward its hard limit {}: {why}. It \
                 keeps {}.",
                count(before.soft),
                count(before.hard),
                count(before.soft)
            )),
            Raise::AlreadyAtHard(_) | Raise::NoLimitHere => None,
        }
    }
}

/// Raise the soft open-file limit as far as the host allows, as reflow2 does: to the hard limit, or on macOS, where
/// a hard limit of "unlimited" cannot be taken literally, to `kern.maxfilesperproc` and then to `OPEN_MAX` (10240).
pub fn raise_to_hard_limit() -> Raise {
    #[cfg(unix)]
    {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        let now = getrlimit(Resource::Nofile);
        let before = FileLimit {
            soft: now.current.unwrap_or(u64::MAX),
            hard: now.maximum.unwrap_or(u64::MAX),
        };
        if before.soft == before.hard {
            return Raise::AlreadyAtHard(before);
        }
        let mut tried = Vec::new();
        for target in raise_targets(before.hard) {
            if target <= before.soft {
                continue;
            }
            let wanted = Rlimit {
                current: (target != u64::MAX).then_some(target),
                maximum: now.maximum,
            };
            match setrlimit(Resource::Nofile, wanted) {
                Ok(()) => {
                    let after = file_limit().unwrap_or(FileLimit {
                        soft: target,
                        hard: before.hard,
                    });
                    return Raise::Raised { before, after };
                }
                Err(e) => tried.push(format!("{} ({})", count(target), std::io::Error::from(e))),
            }
        }
        if tried.is_empty() {
            return Raise::AlreadyAtHard(before);
        }
        Raise::Failed {
            before,
            why: format!("setrlimit refused {}", tried.join(", then ")),
        }
    }
    #[cfg(not(unix))]
    {
        Raise::NoLimitHere
    }
}

/// The soft limits to try, best first (reflow2's `raise_targets`).
#[cfg(unix)]
fn raise_targets(hard: u64) -> Vec<u64> {
    #[allow(unused_mut)] // pushed to on macOS only
    let mut targets = vec![hard];
    #[cfg(target_os = "macos")]
    {
        // `<sys/syslimits.h>`.
        const OPEN_MAX: u64 = 10240;
        if let Some(per_process) = macos_files_per_process() {
            targets.push(hard.min(per_process));
        }
        targets.push(hard.min(OPEN_MAX));
    }
    targets
}

/// macOS's `kern.maxfilesperproc`, read as reflow2 reads it with `sysctlbyname`. This code may not call the system
/// directly (`unsafe_code` is forbidden in the workspace), so it asks the system's own `sysctl` program.
#[cfg(target_os = "macos")]
fn macos_files_per_process() -> Option<u64> {
    let read = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "kern.maxfilesperproc"])
        .output()
        .ok()?;
    let value: u64 = String::from_utf8(read.stdout).ok()?.trim().parse().ok()?;
    (read.status.success() && value > 0).then_some(value)
}

/// The three numbers a program holding many designs must keep consistent (reflow2's `Budget`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// `--registry-max-open`: the designs it may hold open at once.
    pub max_open: u64,
    /// The table files one store may keep open.
    pub per_store_cap: u64,
    /// The files a design keeps besides its table files.
    pub fixed_per_design: u64,
    /// The program's own files.
    pub process_own: u64,
}

impl Budget {
    /// The budget of a program that may hold `max_open` designs open.
    pub fn for_designs(max_open: usize) -> Budget {
        Budget {
            max_open: u64::try_from(max_open).unwrap_or(u64::MAX),
            per_store_cap: per_store_cap(),
            fixed_per_design: FIXED_FILES_PER_DESIGN,
            process_own: PROCESS_OWN_FILES,
        }
    }

    /// The most files one open design may keep.
    pub fn per_design(&self) -> u64 {
        self.per_store_cap.saturating_add(self.fixed_per_design)
    }

    /// The most files the program may need with every design it may hold open.
    pub fn needed(&self) -> u64 {
        self.max_open
            .saturating_mul(self.per_design())
            .saturating_add(self.process_own)
    }

    /// How many designs fit under `limit` at their worst.
    pub fn designs_that_fit(&self, limit: u64) -> u64 {
        limit.saturating_sub(self.process_own) / self.per_design().max(1)
    }

    /// The warning, in reflow2's words, when the designs this program may hold open could need more files than
    /// `limit.soft` allows; `None` when they fit. The remedy it names depends on whether `limit.hard` leaves room
    /// to raise.
    pub fn warning(&self, limit: FileLimit) -> Option<String> {
        let needed = self.needed();
        if needed <= limit.soft {
            return None;
        }
        let fit = self.designs_that_fit(limit.soft);
        let raise = if limit.hard >= needed {
            format!(
                "Raise the open-file limit to at least {needed} — its hard limit here is {}, so whatever starts this \
                 server can (`ulimit -n {needed}`, Docker's `--ulimit nofile={needed}:{needed}`, or \
                 LimitNOFILE={needed} in a systemd unit)",
                count(limit.hard)
            )
        } else {
            format!(
                "Raise the open-file limit to at least {needed} — its hard limit here is {}, which only whoever runs \
                 the host can raise (Docker's `--ulimit nofile={needed}:{needed}`, LimitNOFILE={needed} in a systemd \
                 unit, or /etc/security/limits.conf)",
                count(limit.hard)
            )
        };
        Some(format!(
            "flo2-core: WARNING — this server may run out of file handles before it runs out of designs to open. It \
             may hold {max_open} designs open at once (--registry-max-open {max_open}); each may keep up to \
             {per_design} files open ({cap} table files, the per-store cap, plus {fixed} for its write-ahead log, \
             manifest, locks and full-text index); and the server keeps about {own} of its own. That is up to \
             {needed} files against an open-file limit of {soft}. Past the limit a design fails to open with \"Too \
             many open files\" and its requests are answered 503. {raise}; or lower --registry-max-open to {fit} or \
             fewer. It keeps running: designs with few table files use far fewer than the worst case (about 16 each \
             on flo2.io on 2026-10-28), and GET /readyz reports the files open now against the limit.",
            max_open = self.max_open,
            per_design = self.per_design(),
            cap = self.per_store_cap,
            fixed = self.fixed_per_design,
            own = self.process_own,
            soft = count(limit.soft),
        ))
    }
}

/// What the operator is told at start, hosted, before anything is opened: the soft limit raised, and the warning
/// when `max_open` designs may not fit under it (reflow2's `main.rs`, the `--registry-root` way, lines 1997-2008).
pub fn at_start(max_open: usize) -> Vec<String> {
    let raised = raise_to_hard_limit();
    let mut lines: Vec<String> = raised.sentence().into_iter().collect();
    if let Some(limit) = raised.limit() {
        lines.extend(Budget::for_designs(max_open).warning(limit));
    }
    lines
}

/// A limit as a person reads it.
fn count(n: u64) -> String {
    if n == u64::MAX {
        "unlimited".to_string()
    } else {
        n.to_string()
    }
}

/// How many files this process has open now, or `None` where that cannot be counted without guessing (anywhere
/// but Linux), as reflow2 counts them.
fn open_file_count() -> Option<u64> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // The listing holds one handle of its own while it is read; it is not one the program keeps.
        let n = std::fs::read_dir("/proc/self/fd").ok()?.count() as u64;
        Some(n.saturating_sub(1))
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        None
    }
}

/// The files this process has open now, and its soft open-file limit, each `None` where it is not known here.
pub fn headroom() -> (Option<u64>, Option<u64>) {
    (open_file_count(), file_limit().map(|l| l.soft))
}

/// The line `/readyz` adds: the files open now against the limit (reflow2's `headroom_line`).
pub fn headroom_line(open: Option<u64>, limit: Option<u64>) -> String {
    match (open, limit) {
        (Some(open), Some(limit)) if limit != u64::MAX => format!(
            "open files: {open} of {limit} allowed ({} left)",
            limit.saturating_sub(open)
        ),
        (Some(open), _) => format!("open files: {open}, with no open-file limit"),
        (None, Some(limit)) => format!(
            "open files: unknown on this platform (the open-file limit is {})",
            count(limit)
        ),
        (None, None) => {
            "open files: unknown on this platform, and there is no open-file limit to read"
                .to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limit(soft: u64, hard: u64) -> FileLimit {
        FileLimit { soft, hard }
    }

    /// reflow2's own test, with flo2.io's numbers on 2026-10-28 before the raise: 64 designs, the per-store cap of
    /// 64, Docker's soft 1024 under a hard 524288.
    #[test]
    fn flo2_ios_numbers_do_not_fit_under_dockers_default_and_the_warning_says_so() {
        let b = Budget::for_designs(64);
        assert_eq!(b.per_store_cap, 64, "the cap the store is opened with");
        assert_eq!(b.per_design(), 64 + FIXED_FILES_PER_DESIGN);
        assert_eq!(b.needed(), 4896);
        assert_eq!(b.designs_that_fit(1024), 13);
        let w = b
            .warning(limit(1024, 524_288))
            .expect("4896 files cannot fit under 1024");
        assert_eq!(
            w,
            "flo2-core: WARNING — this server may run out of file handles before it runs out of designs to open. It \
             may hold 64 designs open at once (--registry-max-open 64); each may keep up to 76 files open (64 table \
             files, the per-store cap, plus 12 for its write-ahead log, manifest, locks and full-text index); and \
             the server keeps about 32 of its own. That is up to 4896 files against an open-file limit of 1024. \
             Past the limit a design fails to open with \"Too many open files\" and its requests are answered 503. \
             Raise the open-file limit to at least 4896 — its hard limit here is 524288, so whatever starts this \
             server can (`ulimit -n 4896`, Docker's `--ulimit nofile=4896:4896`, or LimitNOFILE=4896 in a systemd \
             unit); or lower --registry-max-open to 13 or fewer. It keeps running: designs with few table files use \
             far fewer than the worst case (about 16 each on flo2.io on 2026-10-28), and GET /readyz reports the \
             files open now against the limit."
        );
    }

    #[test]
    fn after_the_raise_the_same_numbers_fit_and_nothing_is_said() {
        let b = Budget::for_designs(64);
        assert_eq!(b.warning(limit(524_288, 524_288)), None);
        assert_eq!(b.warning(limit(4896, 4896)), None, "exactly enough fits");
        assert!(b.warning(limit(4895, 4895)).is_some(), "one short does not");
        assert_eq!(b.warning(limit(u64::MAX, u64::MAX)), None, "unlimited");
    }

    #[test]
    fn a_hard_limit_too_low_to_raise_names_who_can_raise_it() {
        let b = Budget::for_designs(8);
        assert_eq!(b.needed(), 8 * 76 + 32);
        let w = b
            .warning(limit(256, 256))
            .expect("640 cannot fit under 256");
        assert!(
            w.contains("up to 640 files against an open-file limit of 256"),
            "{w}"
        );
        assert!(
            w.contains("hard limit here is 256, which only whoever runs the host can raise"),
            "{w}"
        );
        assert!(w.contains("lower --registry-max-open to 2 or fewer"), "{w}");
        // A limit too small for one design says zero rather than underflowing.
        let one = Budget::for_designs(1);
        assert_eq!(one.designs_that_fit(16), 0);
        assert!(
            one.warning(limit(16, 16))
                .unwrap()
                .contains("lower --registry-max-open to 0 or fewer")
        );
    }

    #[test]
    fn the_raise_is_said_in_reflow2s_words_and_only_when_something_changed() {
        let before = limit(1024, 524_288);
        assert_eq!(
            Raise::Raised {
                before,
                after: limit(524_288, 524_288)
            }
            .sentence()
            .unwrap(),
            "flo2-core: raised this server's open-file limit from 1024 to 524288 (the hard limit this host allows), \
             so the designs it holds open have room for their files."
        );
        let failed = Raise::Failed {
            before,
            why: "setrlimit refused 524288 (Operation not permitted (os error 1))".to_string(),
        };
        assert_eq!(
            failed.sentence().unwrap(),
            "flo2-core: could not raise this server's open-file limit from 1024 toward its hard limit 524288: \
             setrlimit refused 524288 (Operation not permitted (os error 1)). It keeps 1024."
        );
        assert_eq!(failed.limit(), Some(before), "the limit kept is checked");
        assert_eq!(Raise::AlreadyAtHard(before).sentence(), None);
        assert_eq!(Raise::NoLimitHere.limit(), None);
    }

    /// The raise run in this test's own process: afterwards the soft limit is the hard one, and the start's lines
    /// say no more than the raise and, for a number of designs that cannot fit, the warning.
    #[cfg(target_os = "linux")]
    #[test]
    fn on_linux_the_soft_limit_is_raised_to_the_hard_one() {
        let raised = raise_to_hard_limit();
        let after = raised.limit().expect("Linux has an open-file limit");
        assert_eq!(after.soft, after.hard, "{raised:?}");
        assert_eq!(raise_to_hard_limit(), Raise::AlreadyAtHard(after));
        if after.soft >= Budget::for_designs(1).needed() {
            assert!(at_start(1).is_empty(), "nothing to say: {:?}", at_start(1));
        }
    }

    #[test]
    fn the_headroom_line_says_unknown_rather_than_guessing() {
        assert_eq!(
            headroom_line(Some(1013), Some(1024)),
            "open files: 1013 of 1024 allowed (11 left)"
        );
        assert_eq!(
            headroom_line(None, Some(1024)),
            "open files: unknown on this platform (the open-file limit is 1024)"
        );
        assert_eq!(
            headroom_line(Some(7), Some(u64::MAX)),
            "open files: 7, with no open-file limit"
        );
        assert_eq!(
            headroom_line(None, None),
            "open files: unknown on this platform, and there is no open-file limit to read"
        );
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn on_linux_the_files_this_process_holds_are_counted_against_its_limit() {
        let (open, limit) = headroom();
        let open = open.expect("Linux counts /proc/self/fd");
        let limit = limit.expect("Linux has an open-file limit");
        assert!(open > 0 && open <= limit, "{open} of {limit}");
    }
}
