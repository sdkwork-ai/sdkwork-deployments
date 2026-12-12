//! Local staging for certificate archive uploads.
//!
//! The archive's public files are produced in memory from the sealed material.
//! Before each file is handed to Drive it is spooled to a private local file and
//! uploaded from that path:
//!
//! * the Drive uploader reads from the file, so the worker does not need a second
//!   copy of the bytes in memory while the object store write is in flight;
//! * a crash leaves a file the sweeper can identify and remove, instead of only
//!   an in-memory buffer nobody can audit;
//! * the lifecycle is one guard: [`StagedArchiveFile`] deletes its file on drop,
//!   so success, a Drive error and a panic all clean up the same way.
//!
//! The staged content is public certificate material only —
//! [`crate::bundle_policy`] refuses a private key before this module is reached —
//! and the file is created owner-only (`0600`) in a `0700` directory.
//!
//! # Crash recovery
//!
//! A `kill -9` cannot run `Drop`. [`ArchiveStaging::sweep_stale`] removes files
//! older than a bounded age; it runs at the start of every archive pass, which is
//! frequent enough that a leftover never accumulates for long.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

/// Environment variable that overrides the staging directory.
pub const STAGING_DIR_ENV: &str = "SDKWORK_DEPLOY_CERT_ARCHIVE_STAGING_DIR";

/// Directory name used under the system temp directory by default.
pub const DEFAULT_STAGING_DIR_NAME: &str = "sdkwork-cert-archive";

/// Age after which a staged file is considered a crash leftover.
pub const DEFAULT_STALE_AFTER: Duration = Duration::from_secs(60 * 60);

/// Upper bound on entries inspected by one sweep, so a pathological directory
/// cannot make an archive pass unbounded.
const MAX_SWEEP_ENTRIES: usize = 512;

static STAGE_SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// The directory staged archive files are written to.
#[derive(Clone, Debug)]
pub struct ArchiveStaging {
    root: PathBuf,
}

impl ArchiveStaging {
    /// Resolves the staging directory from the environment.
    ///
    /// `SDKWORK_DEPLOY_CERT_ARCHIVE_STAGING_DIR` wins when set; otherwise the
    /// system temp directory is used. The directory is created owner-only.
    pub fn from_env() -> std::io::Result<Self> {
        let root = match std::env::var(STAGING_DIR_ENV) {
            Ok(value) if !value.trim().is_empty() => PathBuf::from(value),
            _ => std::env::temp_dir().join(DEFAULT_STAGING_DIR_NAME),
        };
        Self::at(root)
    }

    /// Creates (or reuses) a staging directory at `root`.
    pub fn at(root: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&root)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // The files are public certificate material, but the directory is
            // still owner-only: nothing else on the host has business reading a
            // certificate bundle before it is stored in Drive.
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
        }
        Ok(Self { root })
    }

    /// The directory staged files are written to.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes `content` to a new owner-only file and returns its guard.
    pub fn stage(&self, hint: &str, content: &[u8]) -> std::io::Result<StagedArchiveFile> {
        let sequence = STAGE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let path = self.root.join(format!(
            "cert-archive-{}-{nanos}-{sequence}.stage",
            std::process::id()
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = match options.open(&path) {
            Ok(file) => file,
            Err(error) => {
                let _ = fs::remove_file(&path);
                return Err(error);
            }
        };
        // The hint is deliberately not part of the name: a certificate name is
        // operator text, and a path built from it would be a traversal surface.
        let _ = hint;
        if let Err(error) = file.write_all(content).and_then(|()| file.sync_all()) {
            let _ = fs::remove_file(&path);
            return Err(error);
        }
        Ok(StagedArchiveFile { path })
    }

    /// Removes staged files older than `max_age` and reports how many went.
    ///
    /// This is the crash recovery path: a process that died before `Drop` ran
    /// leaves one file per in-flight upload, and the next pass clears them.
    pub fn sweep_stale(&self, max_age: Duration) -> std::io::Result<usize> {
        let entries = match fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(error) => return Err(error),
        };
        let mut removed = 0;
        for (index, entry) in entries.enumerate() {
            if index >= MAX_SWEEP_ENTRIES {
                break;
            }
            let Ok(entry) = entry else { continue };
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(_) => continue,
            };
            if !metadata.is_file() {
                continue;
            }
            let Ok(modified) = metadata.modified() else {
                continue;
            };
            let age = SystemTime::now()
                .duration_since(modified)
                .unwrap_or(Duration::ZERO);
            if age >= max_age && fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
        Ok(removed)
    }
}

/// A staged file that deletes itself when it goes out of scope.
#[derive(Debug)]
pub struct StagedArchiveFile {
    path: PathBuf,
}

impl StagedArchiveFile {
    /// The local path to upload from.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for StagedArchiveFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "sdkwork-cert-staging-test-{label}-{}-{}",
            std::process::id(),
            STAGE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn a_staged_file_is_owner_only_and_removed_on_drop() {
        let staging = ArchiveStaging::at(temp_root("drop")).expect("staging");
        let path = {
            let staged = staging
                .stage("cert.pem", b"public certificate")
                .expect("stage");
            let path = staged.path().to_path_buf();
            assert!(path.exists());
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::metadata(&path).expect("metadata").permissions().mode();
                assert_eq!(mode & 0o777, 0o600, "staged files must be owner-only");
            }
            path
        };
        assert!(!path.exists(), "dropping the guard removes the staged file");
        let _ = fs::remove_dir_all(staging.root());
    }

    #[test]
    fn the_sweeper_removes_crash_leftovers_and_keeps_fresh_files() {
        let staging = ArchiveStaging::at(temp_root("sweep")).expect("staging");
        let stale_path = staging.root().join("cert-archive-stale.stage");
        fs::write(&stale_path, b"left behind").expect("write stale");
        // Age the leftover past the sweep window; a freshly written file is what
        // a live upload looks like and must survive.
        let two_hours_ago = SystemTime::now()
            .checked_sub(Duration::from_secs(2 * 60 * 60))
            .expect("time arithmetic");
        fs::File::options()
            .write(true)
            .open(&stale_path)
            .expect("open stale")
            .set_modified(two_hours_ago)
            .expect("age stale");
        let fresh = staging.stage("fresh.pem", b"fresh").expect("stage");
        let removed = staging
            .sweep_stale(Duration::from_secs(60 * 60))
            .expect("sweep");
        assert_eq!(removed, 1);
        assert!(!stale_path.exists(), "an aged leftover is removed");
        assert!(
            fresh.path().exists(),
            "a file just staged is not a leftover"
        );
        drop(fresh);
        let _ = fs::remove_dir_all(staging.root());
    }
}
