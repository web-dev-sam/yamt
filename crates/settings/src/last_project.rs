use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::Error;
use crate::file::write_text;

const FILE_NAME: &str = "last-project";

/// Remembers `root` — a repository's absolute root as text — as the project the last yamt window opened:
/// `<folder>/last-project`, the root and a newline, written through `file::write_text` (last write wins).
pub fn remember_project(folder: &Path, root: &str) -> Result<(), Error> {
    write_text(&folder.join(FILE_NAME), &format!("{root}\n"))
}

/// The root `remember_project` wrote last; `Ok(None)` when there is no such file. A file whose line (without its
/// trailing newline) is empty or not an absolute path is `Error::Broken`; an unreadable one `Error::ReadFailed`.
pub fn last_project(folder: &Path) -> Result<Option<String>, Error> {
    let path = folder.join(FILE_NAME);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(Error::ReadFailed {
                path,
                message: error.to_string(),
            });
        }
    };
    let line = text.strip_suffix('\n').unwrap_or(&text);
    let root = line.strip_suffix('\r').unwrap_or(line);
    if !Path::new(root).is_absolute() {
        return Err(Error::Broken {
            path,
            message: format!("`{root}` is not an absolute path"),
        });
    }
    Ok(Some(root.to_owned()))
}
