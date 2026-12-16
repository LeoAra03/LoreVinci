//! Instalación y desinstalación: `lv setup` / `lv uninstall`.
//!
//! Todo en carpetas de usuario, sin privilegios de administrador y sin
//! dependencias. El desinstalador deja el sistema exactamente como estaba:
//! accesos directos, enlace de PATH, binario, lanzador y datos (salvo que
//! se pida conservarlos con `--keep-data`).

use std::fs;
use std::path::{Path, PathBuf};

#[cfg_attr(not(windows), allow(unused_imports))]
use std::process::Command;

pub const APP: &str = "LoreVinci";

const ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <rect width="128" height="128" rx="24" fill="#1b0b1f"/>
  <circle cx="64" cy="64" r="38" fill="none" stroke="#f0b429" stroke-width="8"/>
  <path d="M40 88 L64 40 L88 88" fill="none" stroke="#d7263d" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

const PLIST: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>LoreVinci</string>
  <key>CFBundleDisplayName</key><string>LoreVinci</string>
  <key>CFBundleIdentifier</key><string>io.lorevinci.app</string>
  <key>CFBundleVersion</key><string>3.0.0</string>
  <key>CFBundleShortVersionString</key><string>3.0.0</string>
  <key>CFBundleExecutable</key><string>lorevinci</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>10.13</string>
</dict>
</plist>"##;

pub fn home() -> PathBuf {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// Carpeta de instalación, siempre dentro del perfil del usuario.
pub fn install_dir() -> PathBuf {
    if cfg!(target_os = "windows") {
        std::env::var("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join(APP))
            .unwrap_or_else(|_| home().join("AppData/Local").join(APP))
    } else {
        home().join(".local/share/lorevinci")
    }
}

pub fn binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "lv.exe"
    } else {
        "lv"
    }
}

pub struct Status {
    pub installed: bool,
    pub shortcuts: bool,
    pub data: bool,
}

pub fn status() -> Status {
    let dir = install_dir();
    Status {
        installed: dir.join(binary_name()).is_file(),
        shortcuts: shortcut_paths().iter().any(|p| p.exists()),
        data: dir.join("data").is_dir(),
    }
}

/// Todas las piezas de accesos directos que crea el setup.
/// El desinstalador recorre exactamente esta misma lista.
fn shortcut_paths() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if cfg!(target_os = "windows") {
        if let Ok(appdata) = std::env::var("APPDATA") {
            v.push(
                PathBuf::from(appdata)
                    .join("Microsoft/Windows/Start Menu/Programs/LoreVinci.lnk"),
            );
        }
        for d in desktop_dirs() {
            v.push(d.join("LoreVinci.lnk"));
        }
    } else if cfg!(target_os = "macos") {
        v.push(home().join("Applications/LoreVinci.app"));
        for d in desktop_dirs() {
            v.push(d.join("LoreVinci.app"));
        }
    } else {
        v.push(applications_dir().join("lorevinci.desktop"));
        for d in desktop_dirs() {
            v.push(d.join("lorevinci.desktop"));
        }
    }
    v
}

fn applications_dir() -> PathBuf {
    home().join(".local/share/applications")
}

fn desktop_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = xdg_desktop() {
        v.push(d);
    }
    for name in ["Desktop", "Escritorio"] {
        let d = home().join(name);
        if d.is_dir() && !v.contains(&d) {
            v.push(d);
        }
    }
    v
}

fn xdg_desktop() -> Option<PathBuf> {
    let raw = fs::read_to_string(home().join(".config/user-dirs.dirs")).ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("XDG_DESKTOP_DIR=") {
            let p = rest.trim().trim_matches('"');
            let p = p.replace("$HOME", &home().to_string_lossy());
            let p = PathBuf::from(p);
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    None
}

#[cfg(unix)]
fn exec_bit(p: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mut m = fs::metadata(p).map_err(|e| e.to_string())?.permissions();
    m.set_mode(0o755);
    fs::set_permissions(p, m).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn run_hidden(script: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let ok = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("powershell: {e}"))?
        .success();
    if ok {
        Ok(())
    } else {
        Err("powershell devolvió un error".to_string())
    }
}

#[cfg(windows)]
fn ps_quote(p: &Path) -> String {
    format!("'{}'", p.to_string_lossy().replace('\'', "''"))
}

// ---------- instalación ----------

pub fn setup(no_shortcut: bool) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    let dir = install_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("no se pudo crear {}: {e}", dir.display()))?;
    fs::create_dir_all(dir.join("data")).map_err(|e| e.to_string())?;

    // 1. binario
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let bin = dir.join(binary_name());
    if exe != bin {
        fs::copy(&exe, &bin).map_err(|e| format!("no se pudo copiar el binario: {e}"))?;
        #[cfg(unix)]
        exec_bit(&bin)?;
    }
    notes.push(format!("binario:  {}", bin.display()));
    notes.push(format!("datos:    {}", dir.join("data").display()));

    // 2. icono
    fs::write(dir.join("lorevinci.svg"), ICON).map_err(|e| e.to_string())?;

    // 3. lanzador (fija LV_DATA para que los datos vivan junto a la instalación)
    if cfg!(target_os = "windows") {
        let cmd = dir.join("lorevinci.cmd");
        fs::write(
            &cmd,
            format!(
                "@echo off\r\nset \"LV_DATA={d}\\data\"\r\n\"{d}\\lv.exe\" gift %*\r\n",
                d = dir.display()
            ),
        )
        .map_err(|e| e.to_string())?;
    } else {
        let sh = dir.join("lorevinci.sh");
        fs::write(
            &sh,
            format!(
                "#!/bin/sh\nexport LV_DATA=\"{d}/data\"\nexec \"{d}/lv\" gift \"$@\"\n",
                d = dir.display()
            ),
        )
        .map_err(|e| e.to_string())?;
        #[cfg(unix)]
        exec_bit(&sh)?;
    }

    // 4. accesos directos
    if no_shortcut {
        notes.push("accesos:  omitidos a petición".to_string());
    } else {
        let made = if cfg!(target_os = "windows") {
            windows_shortcuts(&dir)?
        } else if cfg!(target_os = "macos") {
            macos_shortcuts(&dir)?
        } else {
            linux_shortcuts(&dir)?
        };
        for m in made {
            notes.push(format!("acceso:   {m}"));
        }
    }

    // 5. PATH
    if cfg!(target_os = "windows") {
        windows_path_update(&dir, false)?;
        notes.push("PATH:     carpeta añadida al PATH del usuario".to_string());
    } else {
        let link = unix_path_link(&dir)?;
        notes.push(format!("PATH:     {}", link.display()));
    }

    Ok(notes)
}

#[cfg(unix)]
fn unix_path_link(dir: &Path) -> Result<PathBuf, String> {
    use std::os::unix::fs::symlink;
    let bin_dir = home().join(".local/bin");
    fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    let link = bin_dir.join("lv");
    let target = dir.join("lv");
    if fs::symlink_metadata(&link).is_ok() {
        let ours = fs::read_link(&link).map(|t| t.starts_with(dir)).unwrap_or(false);
        if ours {
            let _ = fs::remove_file(&link);
        } else {
            return Ok(link); // no pisar algo ajeno
        }
    }
    symlink(&target, &link).map_err(|e| e.to_string())?;
    Ok(link)
}

#[cfg(windows)]
fn unix_path_link(_dir: &Path) -> Result<PathBuf, String> {
    unreachable!()
}

#[cfg(unix)]
fn linux_shortcuts(dir: &Path) -> Result<Vec<String>, String> {
    let apps = applications_dir();
    fs::create_dir_all(&apps).map_err(|e| e.to_string())?;
    let content = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=LoreVinci\n\
         GenericName=Motor de escritura y novela visual\nComment=El Circo Digital\n\
         Exec=\"{d}/lorevinci.sh\"\nPath=\"{d}\"\nIcon=\"{d}/lorevinci.svg\"\n\
         Terminal=false\nCategories=Office;Literature;\n",
        d = dir.display()
    );
    let entry = apps.join("lorevinci.desktop");
    fs::write(&entry, content).map_err(|e| e.to_string())?;
    let mut made = vec![entry.display().to_string()];
    for dsk in desktop_dirs() {
        let p = dsk.join("lorevinci.desktop");
        fs::write(&p, format!(
            "[Desktop Entry]\nType=Application\nVersion=1.0\nName=LoreVinci\n\
             Comment=El Circo Digital\nExec=\"{d}/lorevinci.sh\"\nPath=\"{d}\"\n\
             Icon=\"{d}/lorevinci.svg\"\nTerminal=false\n",
            d = dir.display()
        ))
        .map_err(|e| e.to_string())?;
        let _ = exec_bit(&p);
        made.push(p.display().to_string());
    }
    Ok(made)
}

#[cfg(not(unix))]
fn linux_shortcuts(_dir: &Path) -> Result<Vec<String>, String> {
    Ok(Vec::new())
}

#[cfg(unix)]
fn macos_shortcuts(dir: &Path) -> Result<Vec<String>, String> {
    use std::os::unix::fs::symlink;
    let app = home().join("Applications/LoreVinci.app");
    let macos = app.join("Contents/MacOS");
    fs::create_dir_all(&macos).map_err(|e| e.to_string())?;
    fs::write(app.join("Contents/Info.plist"), PLIST).map_err(|e| e.to_string())?;
    let run = macos.join("lorevinci");
    fs::write(
        &run,
        format!("#!/bin/sh\nexec \"{d}/lorevinci.sh\"\n", d = dir.display()),
    )
    .map_err(|e| e.to_string())?;
    exec_bit(&run)?;
    let mut made = vec![app.display().to_string()];
    for dsk in desktop_dirs() {
        let link = dsk.join("LoreVinci.app");
        if fs::symlink_metadata(&link).is_err() {
            let _ = symlink(&app, &link);
            made.push(link.display().to_string());
        }
    }
    Ok(made)
}

#[cfg(not(unix))]
fn macos_shortcuts(_dir: &Path) -> Result<Vec<String>, String> {
    Ok(Vec::new())
}

#[cfg(windows)]
fn windows_shortcuts(dir: &Path) -> Result<Vec<String>, String> {
    let bin = dir.join("lv.exe");
    let launcher = dir.join("lorevinci.cmd");
    let mut targets: Vec<PathBuf> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        targets.push(
            PathBuf::from(appdata).join("Microsoft/Windows/Start Menu/Programs/LoreVinci.lnk"),
        );
    }
    for d in desktop_dirs() {
        targets.push(d.join("LoreVinci.lnk"));
    }
    let mut made = Vec::new();
    for t in targets {
        if let Some(parent) = t.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let script = format!(
            "$ws = New-Object -ComObject WScript.Shell; \
             $s = $ws.CreateShortcut({t}); \
             $s.TargetPath = {l}; \
             $s.WorkingDirectory = {d}; \
             $s.IconLocation = {b}; \
             $s.Description = 'LoreVinci - El Circo Digital'; \
             $s.Save()",
            t = ps_quote(&t),
            l = ps_quote(&launcher),
            d = ps_quote(dir),
            b = ps_quote(&bin),
        );
        run_hidden(&script)?;
        made.push(t.display().to_string());
    }
    Ok(made)
}

#[cfg(not(windows))]
fn windows_shortcuts(_dir: &Path) -> Result<Vec<String>, String> {
    Ok(Vec::new())
}

#[cfg(windows)]
fn windows_path_update(dir: &Path, remove: bool) -> Result<(), String> {
    let d = dir.to_string_lossy().replace('\'', "''");
    let script = if remove {
        format!(
            "$p = [Environment]::GetEnvironmentVariable('Path','User'); \
             if ($p) {{ $parts = $p -split ';' | Where-Object {{ $_ -and $_ -ne '{d}' }}; \
             [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User') }}"
        )
    } else {
        format!(
            "$p = [Environment]::GetEnvironmentVariable('Path','User'); \
             if (-not $p) {{ $p = '' }}; \
             if ($p -notlike '*{d}*') {{ \
             [Environment]::SetEnvironmentVariable('Path', ($p.TrimEnd(';') + ';{d}'), 'User') }}"
        )
    };
    run_hidden(&script)
}

#[cfg(not(windows))]
fn windows_path_update(_dir: &Path, _remove: bool) -> Result<(), String> {
    Ok(())
}

// ---------- desinstalación ----------

pub fn uninstall(keep_data: bool) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    let dir = install_dir();
    let mut found = false;

    // 1. accesos directos (misma lista que crea el setup)
    for p in shortcut_paths() {
        match fs::symlink_metadata(&p) {
            Ok(md) => {
                found = true;
                let is_link = md.file_type().is_symlink();
                let r = if is_link {
                    fs::remove_file(&p)
                } else if p.is_dir() {
                    fs::remove_dir_all(&p)
                } else {
                    fs::remove_file(&p)
                };
                if r.is_ok() {
                    notes.push(format!("quitado:  {}", p.display()));
                }
            }
            Err(_) => {}
        }
    }

    // 2. enlace de PATH (Unix) o entrada de PATH (Windows)
    if cfg!(target_os = "windows") {
        let _ = windows_path_update(&dir, true);
    } else {
        let link = home().join(".local/bin/lv");
        if let Ok(md) = fs::symlink_metadata(&link) {
            let ours = fs::read_link(&link).map(|t| t.starts_with(&dir)).unwrap_or(false);
            if ours || (md.is_file() && dir.join("lv").exists()) {
                let _ = fs::remove_file(&link);
                notes.push(format!("quitado:  {}", link.display()));
                found = true;
            }
        }
    }

    // 3. binario, lanzador, icono y datos
    if dir.exists() {
        found = true;
        let current = std::env::current_exe().unwrap_or_default();
        let running_from_install = current.starts_with(&dir);

        if cfg!(target_os = "windows") && running_from_install {
            windows_deferred_delete(&dir, keep_data)?;
            notes.push(
                "el binario en ejecución se eliminará al salir (Windows)".to_string(),
            );
            if keep_data {
                notes.push(format!("datos:    conservados en {}", dir.join("data").display()));
            }
        } else {
            if !keep_data {
                let _ = fs::remove_dir_all(dir.join("data"));
            }
            let _ = fs::remove_file(dir.join(binary_name()));
            let _ = fs::remove_file(dir.join("lorevinci.sh"));
            let _ = fs::remove_file(dir.join("lorevinci.cmd"));
            let _ = fs::remove_file(dir.join("lorevinci.svg"));
            if keep_data {
                notes.push(format!("datos:    conservados en {}", dir.join("data").display()));
            } else {
                let _ = fs::remove_dir_all(&dir);
                notes.push(format!("quitado:  {}", dir.display()));
            }
        }
    }

    if !found {
        notes.push("no había instalación de LoreVinci; nada que desinstalar".to_string());
    }
    Ok(notes)
}

/// Windows no permite borrar el ejecutable que está corriendo:
/// se delega la eliminación final a un proceso aparte.
#[cfg(windows)]
fn windows_deferred_delete(dir: &Path, keep_data: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const DETACHED_PROCESS: u32 = 0x0000_0008;

    let d = dir.display();
    let extra = if keep_data {
        String::new()
    } else {
        format!(
            "rmdir /s /q \"{d}\\data\" 2>nul\r\nrmdir /q \"{d}\" 2>nul\r\n"
        )
    };
    let script = format!(
        "@echo off\r\nping -n 3 127.0.0.1 >nul\r\n\
         del /f /q \"{d}\\lv.exe\" 2>nul\r\n\
         del /f /q \"{d}\\lorevinci.cmd\" 2>nul\r\n\
         del /f /q \"{d}\\lorevinci.svg\" 2>nul\r\n\
         {extra}del /f /q \"%~f0\"\r\n"
    );
    let tmp = std::env::temp_dir().join("lorevinci-uninstall.cmd");
    fs::write(&tmp, script).map_err(|e| e.to_string())?;
    let t = tmp.to_string_lossy().into_owned();
    Command::new("cmd")
        .args(["/C", &t])
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(windows))]
fn windows_deferred_delete(_dir: &Path, _keep_data: bool) -> Result<(), String> {
    Ok(())
}
