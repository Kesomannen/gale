use std::{env, ffi::OsString, path::Path, process::Command};

/// Steam can outlive Gale and pass its bundled Python and GTK paths to every game.
pub fn sanitize_env_if_needed(command: &mut Command) {
    if let Some(appdir) = env::var_os("APPDIR") {
        clean_env(command, Path::new(&appdir), env::vars_os());
    }
}

fn clean_env(
    command: &mut Command,
    appdir: &Path,
    vars: impl Iterator<Item = (OsString, OsString)>,
) {
    if !appdir.is_absolute() || appdir.parent().is_none() {
        return;
    }

    for (key, value) in vars {
        if !env::split_paths(&value).any(|path| path.starts_with(appdir)) {
            continue;
        }

        // AppImage often leaves a trailing separator when the original variable was unset.
        let remaining = env::split_paths(&value).filter(|path| !path.starts_with(appdir));
        let cleaned = env::join_paths(remaining).expect("split paths contain no separators");
        if env::split_paths(&cleaned).all(|path| path.as_os_str().is_empty()) {
            command.env_remove(key);
        } else {
            command.env(key, cleaned);
        }
    }

    for key in ["APPDIR", "APPIMAGE", "ARGV0", "OWD"] {
        command.env_remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, ffi::OsStr, os::unix::ffi::OsStrExt};

    #[test]
    fn removes_bundle_paths_and_keeps_host_paths() {
        let mut command = Command::new("steam");
        let vars = [
            ("PYTHONHOME", "/tmp/gale/usr/"),
            ("PYTHONPATH", "/tmp/gale/lib:"),
            ("GIO_EXTRA_MODULES", "/tmp/gale//usr/lib/gio"),
            (
                "PATH",
                "/tmp/gale/bin:/usr/bin:/tmp/gale/lib:/tmp/gale-other",
            ),
            ("LD_LIBRARY_PATH", "/opt/lib:/tmp/gale/lib"),
            ("XDG_DATA_DIRS", "/tmp/gale/share:/usr/share"),
            ("DISPLAY", ":0"),
            ("ARGV0", "/tmp/gale/bin:launcher"),
            ("HOME", "/home/user"),
        ];
        clean_env(
            &mut command,
            Path::new("/tmp/gale"),
            vars.into_iter().map(|(k, v)| (k.into(), v.into())),
        );
        command.env("WINEDLLOVERRIDES", "winhttp=n,b");

        let changes: HashMap<_, _> = command.get_envs().collect();
        for key in [
            "APPDIR",
            "APPIMAGE",
            "ARGV0",
            "OWD",
            "PYTHONHOME",
            "PYTHONPATH",
            "GIO_EXTRA_MODULES",
        ] {
            assert_eq!(changes[OsStr::new(key)], None);
        }
        for (key, expected) in [
            ("PATH", "/usr/bin:/tmp/gale-other"),
            ("LD_LIBRARY_PATH", "/opt/lib"),
            ("XDG_DATA_DIRS", "/usr/share"),
            ("WINEDLLOVERRIDES", "winhttp=n,b"),
        ] {
            assert_eq!(changes[OsStr::new(key)], Some(OsStr::new(expected)));
        }
        for key in ["DISPLAY", "HOME"] {
            assert!(!changes.contains_key(OsStr::new(key)));
        }
    }

    #[test]
    fn preserves_non_utf8_paths() {
        let mut command = Command::new("steam");
        let value = OsStr::from_bytes(b"/tmp/gale/bin:/opt/\xff");
        clean_env(
            &mut command,
            Path::new("/tmp/gale"),
            std::iter::once(("PATH".into(), value.into())),
        );
        let changes: HashMap<_, _> = command.get_envs().collect();
        assert_eq!(
            changes[OsStr::new("PATH")],
            Some(OsStr::from_bytes(b"/opt/\xff"))
        );
    }

    #[test]
    fn ignores_invalid_mounts() {
        for dir in ["", "/", "relative"] {
            let mut command = Command::new("steam");
            clean_env(&mut command, Path::new(dir), std::iter::empty());
            assert_eq!(command.get_envs().count(), 0);
        }
    }
}
