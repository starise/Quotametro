use std::{fs, path::PathBuf};

const DESKTOP_FILE: &str = "com.andreabrandi.quotametro.desktop";

#[cfg(target_os = "linux")]
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    set_enabled_at(&user_entry_path()?, &current_launch_target()?, enabled)
}

#[cfg(target_os = "linux")]
pub fn repair_entry() -> Result<(), String> {
    repair_entry_at(&user_entry_path()?, &current_launch_target()?)
}

#[cfg(target_os = "linux")]
fn user_entry_path() -> Result<PathBuf, String> {
    autostart_path(
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}

#[cfg(target_os = "linux")]
fn current_launch_target() -> Result<PathBuf, String> {
    let executable =
        std::env::current_exe().map_err(|_| "Quotametro executable path could not be resolved.")?;
    Ok(launch_target(
        executable,
        std::env::var_os("APPIMAGE").map(PathBuf::from),
        std::env::var_os("APPDIR").map(PathBuf::from),
    ))
}

fn set_enabled_at(
    path: &std::path::Path,
    executable: &std::path::Path,
    enabled: bool,
) -> Result<(), String> {
    if !enabled {
        if path.exists() {
            fs::remove_file(path).map_err(|_| "XDG autostart entry could not be removed.")?;
        }
        return Ok(());
    }

    let parent = path
        .parent()
        .ok_or("XDG autostart directory could not be resolved.")?;
    fs::create_dir_all(parent).map_err(|_| "XDG autostart directory could not be created.")?;
    write_entry(path, &desktop_entry(executable))
}

fn write_entry(path: &std::path::Path, entry: &str) -> Result<(), String> {
    let temporary = path.with_extension("desktop.tmp");
    fs::write(&temporary, entry).map_err(|_| "XDG autostart entry could not be written.")?;
    fs::rename(temporary, path)
        .map_err(|_| "XDG autostart entry could not be installed.".to_owned())
}

#[cfg(target_os = "linux")]
pub fn is_enabled() -> Result<bool, String> {
    Ok(user_entry_path()?.is_file())
}

// Child processes inherit `APPIMAGE`, so it names this app only if we run from inside `APPDIR`.
fn launch_target(
    executable: PathBuf,
    appimage: Option<PathBuf>,
    appdir: Option<PathBuf>,
) -> PathBuf {
    match (appimage, appdir) {
        (Some(appimage), Some(appdir))
            // Every path starts with an empty one.
            if appdir.has_root()
                // `current_exe` has symlinks resolved; `APPDIR` follows `TMPDIR` as written.
                && executable.starts_with(fs::canonicalize(&appdir).unwrap_or(appdir.clone())) =>
        {
            appimage
        }
        _ => executable,
    }
}

// Replaces only `Exec` lines that point into an AppImage's temporary directory, keeping user edits.
fn repair_entry_at(path: &std::path::Path, executable: &std::path::Path) -> Result<(), String> {
    let entry = match fs::read_to_string(path) {
        Ok(entry) => entry,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err("XDG autostart entry could not be read.".to_owned()),
    };
    let exec = format!("Exec={}", exec_line(executable.to_string_lossy().as_ref()));
    let repaired = entry
        .split('\n')
        .map(|line| {
            // Mounted, or unpacked by `--appimage-extract-and-run`.
            let temporary = line.contains("/.mount_") || line.contains("/appimage_extracted_");
            if line.starts_with("Exec=") && temporary {
                exec.as_str()
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    if repaired == entry {
        return Ok(());
    }
    write_entry(path, &repaired)
}

fn autostart_path(
    xdg_config_home: Option<PathBuf>,
    home: Option<PathBuf>,
) -> Result<PathBuf, String> {
    let config = xdg_config_home
        .filter(|path| path.is_absolute() || path.to_string_lossy().starts_with('/'))
        .or_else(|| home.map(|path| path.join(".config")))
        .ok_or("XDG configuration directory could not be resolved.")?;
    Ok(config.join("autostart").join(DESKTOP_FILE))
}

fn desktop_entry(executable: &std::path::Path) -> String {
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Version=1.0\n\
Name=Quotametro\n\
Comment=Track local AI provider quotas\n\
Exec={}\n\
Icon=com.andreabrandi.quotametro\n\
Terminal=false\n\
StartupNotify=false\n\
X-GNOME-Autostart-enabled=true\n",
        exec_line(executable.to_string_lossy().as_ref())
    )
}

fn exec_line(executable: &str) -> String {
    // GLib looks the program up before expanding `%%`, so a `%` path cannot be the program itself.
    if executable.contains('%') {
        return format!(
            "/bin/sh -c {} {}",
            quote_exec(r#"exec "$0""#),
            quote_exec(executable)
        );
    }
    quote_exec(executable)
}

fn quote_exec(value: &str) -> String {
    let escaped = value
        .chars()
        .flat_map(|character| {
            if matches!(character, '\\' | '"' | '`' | '$') {
                vec!['\\', character]
            } else {
                vec![character]
            }
        })
        .collect::<String>()
        .replace('%', "%%")
        // Desktop entry string values are unescaped once before `Exec` is parsed.
        .replace('\\', r"\\");
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use tempfile::tempdir;

    use super::{autostart_path, desktop_entry, launch_target, repair_entry_at, set_enabled_at};

    #[test]
    fn honors_absolute_xdg_config_home_and_falls_back_to_home() {
        assert_eq!(
            autostart_path(Some(PathBuf::from("/custom/config")), None).unwrap(),
            PathBuf::from("/custom/config/autostart/com.andreabrandi.quotametro.desktop")
        );
        assert_eq!(
            autostart_path(
                Some(PathBuf::from("relative")),
                Some(PathBuf::from("/home/user"))
            )
            .unwrap(),
            PathBuf::from("/home/user/.config/autostart/com.andreabrandi.quotametro.desktop")
        );
    }

    #[test]
    fn desktop_entry_quotes_reserved_exec_characters() {
        let entry = desktop_entry(Path::new(r#"/opt/Open Quota/$test`"\bin"#));
        assert!(entry.contains(r#"Exec="/opt/Open Quota/\\$test\\`\\"\\\\bin""#));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
    }

    #[test]
    fn desktop_entry_launches_a_percent_path_through_the_shell() {
        let entry = desktop_entry(Path::new("/opt/100%/$dir/quotametro"));
        assert!(
            entry.contains(r#"Exec=/bin/sh -c "exec \\"\\$0\\"" "/opt/100%%/\\$dir/quotametro""#)
        );
    }

    #[test]
    fn installs_and_removes_an_xdg_desktop_entry() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("autostart/quotametro.desktop");
        set_enabled_at(&path, Path::new("/opt/Quota Metro/quotametro"), true).unwrap();
        let entry = std::fs::read_to_string(&path).unwrap();
        assert!(entry.contains("Exec=\"/opt/Quota Metro/quotametro\""));
        set_enabled_at(&path, Path::new("/unused"), false).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn launches_the_appimage_file_only_when_running_from_its_mount() {
        let appimage = PathBuf::from("/home/user/My Apps/100%/Quotametro.AppImage");
        let target = |executable: &str, appdir: &str| {
            launch_target(
                PathBuf::from(executable),
                Some(appimage.clone()),
                Some(PathBuf::from(appdir)),
            )
        };

        let mounted = target(
            "/tmp/.mount_QuotamAbc123/usr/bin/quotametro",
            "/tmp/.mount_QuotamAbc123",
        );
        assert!(desktop_entry(&mounted).contains(
            r#"Exec=/bin/sh -c "exec \\"\\$0\\"" "/home/user/My Apps/100%%/Quotametro.AppImage""#
        ));
        // A Debian install started by another AppImage inherits that program's variables.
        for appdir in ["/tmp/.mount_EditorXyz789", ""] {
            assert_eq!(
                target("/usr/bin/quotametro", appdir),
                PathBuf::from("/usr/bin/quotametro")
            );
        }
    }

    #[test]
    fn corrects_only_an_existing_entry_that_points_into_a_temporary_mount() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("autostart/quotametro.desktop");
        let appimage = Path::new("/home/user/My Apps/Quotametro.AppImage");

        repair_entry_at(&path, appimage).unwrap();
        assert!(!path.exists());

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        for old in [
            "/tmp/.mount_QuotamAbc123/usr/bin/quotametro",
            "/var/my tmp/100%/.mount_QuotamAbc123/usr/bin/quotametro",
            "/tmp/appimage_extracted_0123abcd/usr/bin/quotametro",
        ] {
            let edits = "Hidden=true\nX-GNOME-Autostart-enabled=false\n";
            let entry =
                desktop_entry(Path::new(old)).replace("X-GNOME-Autostart-enabled=true\n", edits);
            std::fs::write(&path, entry).unwrap();

            repair_entry_at(&path, appimage).unwrap();

            let expected =
                desktop_entry(appimage).replace("X-GNOME-Autostart-enabled=true\n", edits);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), expected, "{old}");
        }

        let custom = "[Desktop Entry]\nExec=env FOO=1 /usr/bin/quotametro\n";
        std::fs::write(&path, custom).unwrap();
        repair_entry_at(&path, appimage).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), custom);
    }
}
