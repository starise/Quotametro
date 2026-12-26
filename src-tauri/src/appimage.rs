use std::{fs, path::PathBuf};

/// The AppImage file this process runs from, if it runs from one.
#[cfg(target_os = "linux")]
pub fn running_file() -> Option<PathBuf> {
    file_for(
        std::env::current_exe().ok()?,
        std::env::var_os("APPIMAGE").map(PathBuf::from),
        std::env::var_os("APPDIR").map(PathBuf::from),
    )
}

// Child processes inherit `APPIMAGE`, so it names this app only if we run from inside `APPDIR`.
fn file_for(
    executable: PathBuf,
    appimage: Option<PathBuf>,
    appdir: Option<PathBuf>,
) -> Option<PathBuf> {
    let appdir = appdir?;
    // Every path starts with an empty one.
    let inside = appdir.has_root()
        // `current_exe` has symlinks resolved; `APPDIR` follows `TMPDIR` as written.
        && executable.starts_with(fs::canonicalize(&appdir).unwrap_or(appdir));
    appimage.filter(|_| inside)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::file_for;

    #[test]
    fn trusts_the_appimage_variable_only_when_running_from_its_mount() {
        let appimage = Some(PathBuf::from("/home/user/Editor.AppImage"));
        let running = |executable: &str, appdir: Option<&str>| {
            file_for(
                PathBuf::from(executable),
                appimage.clone(),
                appdir.map(PathBuf::from),
            )
        };

        let mounted = "/tmp/.mount_QuotamAbc123/usr/bin/quotametro";
        assert_eq!(running(mounted, Some("/tmp/.mount_QuotamAbc123")), appimage);
        // A Debian install started by another AppImage inherits that program's variables.
        for appdir in [Some("/tmp/.mount_EditorXyz789"), Some(""), None] {
            assert_eq!(running("/usr/bin/quotametro", appdir), None, "{appdir:?}");
        }
        assert_eq!(
            file_for(
                PathBuf::from(mounted),
                None,
                Some(PathBuf::from("/tmp/.mount_QuotamAbc123"))
            ),
            None
        );
    }
}
