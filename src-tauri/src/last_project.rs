use std::path::{Path, PathBuf};

use crate::merge_requests::NoProject;

/// Remembers `root` as the last project (`yamt_settings::remember_project` in `yamt_folder`); a non-UTF-8 root or a
/// failed write is logged at `warn` and never stops the window.
pub(crate) fn remember(yamt_folder: &Path, root: &Path) {
    let Some(root_text) = root.to_str() else {
        tracing::warn!(root = %root.display(), "a root that is not UTF-8 is not remembered as the last project");
        return;
    };
    if let Err(error) = yamt_settings::remember_project(yamt_folder, root_text) {
        tracing::warn!(%error, "the last project is not remembered");
    }
}

/// What a launcher start opens: the remembered root while it is a folder; else why not. A read error is logged and is
/// `NotRemembered`.
pub(crate) fn launcher_folder(yamt_folder: &Path) -> Result<PathBuf, NoProject> {
    match yamt_settings::last_project(yamt_folder) {
        Ok(Some(root)) if Path::new(&root).is_dir() => Ok(PathBuf::from(root)),
        Ok(Some(root)) => Err(NoProject::FolderGone { folder: root }),
        Ok(None) => Err(NoProject::NotRemembered),
        Err(error) => {
            tracing::warn!(%error, "the last project cannot be read");
            Err(NoProject::NotRemembered)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use yamt_conflict_repo::TempDir;

    use super::*;

    #[test]
    fn a_launcher_start_opens_the_remembered_folder_or_says_why() {
        let data = TempDir::new().unwrap();
        let yamt_folder = data.path().join("yamt");
        assert_eq!(launcher_folder(&yamt_folder), Err(NoProject::NotRemembered));

        fs::create_dir_all(&yamt_folder).unwrap();
        fs::write(yamt_folder.join("last-project"), "relative/root\n").unwrap();
        assert_eq!(launcher_folder(&yamt_folder), Err(NoProject::NotRemembered));

        let project = TempDir::new().unwrap();
        let root = project.path().join("taskboard");
        fs::create_dir(&root).unwrap();
        remember(&yamt_folder, &root);
        assert_eq!(launcher_folder(&yamt_folder), Ok(root.clone()));

        fs::remove_dir(&root).unwrap();
        let folder = root.to_str().unwrap().to_owned();
        assert_eq!(
            launcher_folder(&yamt_folder),
            Err(NoProject::FolderGone { folder })
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_non_utf8_root_is_not_remembered() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let data = TempDir::new().unwrap();
        let yamt_folder = data.path().join("yamt");
        let project = TempDir::new().unwrap();
        let utf8_root = project.path().join("taskboard");
        fs::create_dir(&utf8_root).unwrap();
        remember(&yamt_folder, &utf8_root);

        remember(
            &yamt_folder,
            &project.path().join(OsStr::from_bytes(&[0xff])),
        );

        assert_eq!(launcher_folder(&yamt_folder), Ok(utf8_root));
    }
}
