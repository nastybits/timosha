use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::BuildHasher;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

fn check_dir(path: &Path) -> io::Result<fs::Metadata> {
    let meta = path.symlink_metadata()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT also covers junctions.
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other(format!(
                "reparse point: {}",
                path.display()
            )));
        }
    }
    if !meta.is_dir() || path.canonicalize()? != path {
        return Err(io::Error::other(format!(
            "unsafe directory: {}",
            path.display()
        )));
    }
    Ok(meta)
}

pub struct Session {
    path: PathBuf,
    #[cfg(unix)]
    identity: (u64, u64),
}

#[cfg(unix)]
fn identity(meta: &fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (meta.dev(), meta.ino())
}

impl Session {
    pub fn create(root: &Path) -> io::Result<Self> {
        let base = root.join(".tmp");
        match fs::create_dir(&base) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            result => result?,
        }
        check_dir(&base)?;
        let nonce = RandomState::new().hash_one(std::process::id());
        let path = base.join(format!("agent-{nonce:016x}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&path)?;
        }
        #[cfg(not(unix))]
        fs::create_dir(&path)?;
        let _meta = check_dir(&path)?;
        let session = Self {
            path,
            #[cfg(unix)]
            identity: identity(&_meta),
        };
        if let Err(e) = session.prepare() {
            session.cleanup()?;
            return Err(e);
        }
        Ok(session)
    }

    fn prepare(&self) -> io::Result<()> {
        for name in ["target", "data"] {
            let path = self.path.join(name);
            fs::create_dir(&path)?;
            check_dir(&path)?;
        }
        Ok(())
    }

    fn validate(&self) -> io::Result<()> {
        check_dir(
            self.path
                .parent()
                .ok_or_else(|| io::Error::other("missing parent"))?,
        )?;
        let _meta = check_dir(&self.path)?;
        #[cfg(unix)]
        if identity(&_meta) != self.identity {
            return Err(io::Error::other("session directory replaced"));
        }
        Ok(())
    }

    pub fn command(&self, cwd: &Path, program: &str) -> io::Result<Command> {
        self.validate()?;
        let target = self.path.join("target");
        let data = self.path.join("data");
        check_dir(&target)?;
        check_dir(&data)?;
        let mut cmd = Command::new(program);
        cmd.current_dir(cwd)
            .env("TMPDIR", &self.path)
            .env("TMP", &self.path)
            .env("TEMP", &self.path)
            .env("CARGO_TARGET_DIR", &target)
            .env("CARGO_BUILD_TARGET_DIR", &target)
            .env("CARGO_BUILD_BUILD_DIR", &target)
            .env("ASSISTANT_DATA_DIR", data)
            .env("RUSTUP_AUTO_INSTALL", "0");
        Ok(cmd)
    }

    pub fn cleanup(self) -> io::Result<()> {
        self.validate()
            .and_then(|_| fs::remove_dir_all(&self.path))
            .map_err(|e| io::Error::other(format!("cleanup {}: {e}", self.path.display())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .canonicalize()
            .unwrap()
    }

    #[test]
    fn sessions_do_not_share_or_remove_each_others_data() {
        let root = root();
        let first = Session::create(&root).unwrap();
        let second = Session::create(&root).unwrap();
        assert_ne!(first.path, second.path);
        assert_eq!(first.path.parent().unwrap(), root.join(".tmp"));
        let marker = second.path.join("data/чужой файл");
        fs::write(&marker, "kept").unwrap();
        first.cleanup().unwrap();
        assert_eq!(fs::read_to_string(marker).unwrap(), "kept");
        second.cleanup().unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn rejects_redirects_and_preserves_link_target() {
        let root = root();
        let first = Session::create(&root).unwrap();
        let second = Session::create(&root).unwrap();
        let data = first.path.join("data");
        fs::remove_dir(&data).unwrap();
        std::os::unix::fs::symlink(&second.path, &data).unwrap();
        assert!(first.command(&root, "cargo").is_err());
        first.cleanup().unwrap();
        assert!(second.path.is_dir());
        second.cleanup().unwrap();
    }
}
