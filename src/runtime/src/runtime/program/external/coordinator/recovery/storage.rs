//! A private directory for one coordinator. The rename is the decision
//! point. The old image remains authoritative until the new one is synced
//! and installed. A stale temporary file is never interpreted as a decision.
use super::{Image, error};
use mech_core::MResult;
use std::{
    cell::Cell,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
};

const MAGIC: &[u8; 8] = b"MECHTX01";
const HEADER: usize = MAGIC.len() + 32;

pub(crate) struct JournalLocation {
    path: PathBuf,
    limit: usize,
    create: bool,
}

impl crate::MechRuntime {
    /// Configure a new private directory for the next synchronous durable
    /// program. Its parent must already exist. A new program cannot replace a
    /// previous journal, even if no process holds it open.
    pub fn create_resident_journal(
        &mut self,
        path: impl Into<PathBuf>,
        max_image_bytes: usize,
    ) -> MResult<()> {
        self.configure_journal(path.into(), max_image_bytes, true)
    }
    /// Require the existing committed image. Missing or invalid data fails
    /// closed, so losing a journal can never initialize a replacement owner.
    pub fn resume_resident_journal(
        &mut self,
        path: impl Into<PathBuf>,
        max_image_bytes: usize,
    ) -> MResult<()> {
        self.configure_journal(path.into(), max_image_bytes, false)
    }
    fn configure_journal(&mut self, path: PathBuf, limit: usize, create: bool) -> MResult<()> {
        self.ensure_program_slot_available()?;
        self.resident_journal = Some(JournalLocation::new(path, limit, create)?);
        Ok(())
    }
}

pub(super) struct Store {
    path: PathBuf,
    directory: File,
    _lock: File,
    limit: usize,
    // After rename, a directory sync failure cannot justify an abort.
    // Require reopening before a single callback or new turn can proceed.
    pub(super) stopped: Cell<bool>,
}

impl JournalLocation {
    pub(super) fn new(path: PathBuf, limit: usize, create: bool) -> MResult<Self> {
        if !cfg!(unix) || limit <= HEADER || path.file_name().is_none() {
            return Err(error(
                "synchronous journals require a private Unix directory and a bounded image",
            ));
        }
        Ok(Self {
            path,
            limit,
            create,
        })
    }

    pub(super) fn open(self) -> MResult<(Store, Option<Image>)> {
        let Self {
            path,
            limit,
            create,
        } = self;
        if create {
            let mut dir = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                dir.mode(0o700);
            }
            dir.create(&path).map_err(error)?;
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(std::path::Path::new("."));
            File::open(parent)
                .and_then(|d| d.sync_all())
                .map_err(error)?;
        }
        let path = path.canonicalize().map_err(error)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(create)
            .open(path.join("exclusive"))
            .map_err(error)?;
        lock.try_lock()
            .map_err(|_| error("journal already in use"))?;
        let directory = File::open(&path).map_err(error)?;
        directory.sync_all().map_err(error)?;
        let store = Store {
            path,
            directory,
            _lock: lock,
            limit,
            stopped: Cell::new(false),
        };
        let image = if create { None } else { Some(store.read()?) };
        Ok((store, image))
    }
}

// Bound serialization itself. Large payloads must fail before acceptance.
struct Limited {
    bytes: Vec<u8>,
    limit: usize,
}
impl Write for Limited {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if b.len() > self.limit - self.bytes.len() {
            return Err(std::io::Error::other("journal image limit exceeded"));
        }
        self.bytes
            .try_reserve(b.len())
            .map_err(std::io::Error::other)?;
        self.bytes.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Store {
    fn read(&self) -> MResult<Image> {
        let file = File::open(self.path.join("current")).map_err(error)?;
        let mut bytes = Vec::new();
        file.take((self.limit as u64).saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(error)?;
        if bytes.len() < HEADER
            || bytes.len() > self.limit
            || !bytes.starts_with(MAGIC)
            || blake3::hash(&bytes[HEADER..]).as_bytes() != &bytes[MAGIC.len()..HEADER]
        {
            return Err(error("wrong journal version, size or checksum"));
        }
        serde_json::from_slice(&bytes[HEADER..]).map_err(error)
    }
    pub(super) fn check(&self) -> MResult<()> {
        if self.stopped.get() {
            return Err(error("journal interrupted, reopen before proceeding"));
        }
        Ok(())
    }
    pub(super) fn save<S: serde::Serialize>(
        &self,
        image: &Image<S>,
        authorize: impl FnOnce() -> MResult<()>,
    ) -> MResult<()> {
        self.check()?;
        let mut data = Limited {
            bytes: Vec::new(),
            limit: self.limit - HEADER,
        };
        serde_json::to_writer(&mut data, image).map_err(error)?;
        let next = self.path.join("pending");
        let mut file = File::create(&next).map_err(error)?;
        file.write_all(MAGIC)
            .and_then(|_| file.write_all(blake3::hash(&data.bytes).as_bytes()))
            .and_then(|_| file.write_all(&data.bytes))
            .and_then(|_| file.sync_all())
            .map_err(error)?;
        authorize()?;
        fs::rename(next, self.path.join("current")).map_err(error)?;
        if self.directory.sync_all().is_err() {
            self.stopped.set(true);
        }
        Ok(())
    }
}
