fn has_command(name: &str) -> bool {
    #[cfg(windows)]
    let mut cmd = std::process::Command::new("where");
    #[cfg(not(windows))]
    let mut cmd = std::process::Command::new("which");

    cmd.arg(name)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn detect_tool_warning() -> Option<String> {
    if cfg!(target_os = "macos") {
        None
    } else if cfg!(target_os = "linux") {
        let is_wayland = std::env::var("WAYLAND_DISPLAY").is_ok();
        if is_wayland {
            let has_slurp = has_command("slurp");
            let has_grim = has_command("grim");
            match (has_slurp, has_grim) {
                (true, true) => None,
                (false, false) => Some(
                    "slurp and grim weren't found in your PATH. \
                     Installing them will allow you to capture screen regions more easily."
                        .to_string(),
                ),
                (false, true) => Some(
                    "slurp wasn't found in your PATH. \
                     Installing it will allow you to capture screen regions more easily."
                        .to_string(),
                ),
                (true, false) => Some(
                    "grim wasn't found in your PATH. \
                     Installing it will allow you to capture screen regions more easily."
                        .to_string(),
                ),
            }
        } else if has_command("maim") {
            None
        } else {
            Some(
                "maim wasn't found in your PATH. \
                 Installing it will allow you to capture screen regions more easily."
                    .to_string(),
            )
        }
    } else {
        None
    }
}

pub async fn take_screenshot() -> Result<Vec<u8>, String> {
    if cfg!(target_os = "macos") {
        return take_screenshot_macos();
    }

    if cfg!(target_os = "linux") {
        if let Some(result) = try_slurp_grim() {
            return result;
        }
        if let Some(result) = try_maim() {
            return result;
        }
        #[cfg(target_os = "linux")]
        return take_screenshot_portal().await;
    }

    if cfg!(target_os = "windows") {
        return take_screenshot_windows();
    }

    Err("Screenshot capture is not supported on this platform.".to_string())
}

fn take_screenshot_macos() -> Result<Vec<u8>, String> {
    use std::process::Command;

    let tmp = std::env::temp_dir().join("devtools-rs-screenshot.png");
    let status = Command::new("screencapture")
        .args(["-i", "-t", "png"])
        .arg(&tmp)
        .status()
        .map_err(|e| format!("screencapture failed: {e}"))?;

    if !status.success() {
        return Err("Selection cancelled".to_string());
    }

    let bytes = std::fs::read(&tmp).map_err(|e| format!("Failed to read screenshot: {e}"))?;
    let _ = std::fs::remove_file(&tmp);
    Ok(bytes)
}

fn take_screenshot_windows() -> Result<Vec<u8>, String> {
    use std::process::Command;

    let tmp = std::env::temp_dir().join("devtools-rs-screenshot.png");
    let tmp_str = tmp.to_string_lossy();
    let script = format!(
        r#"
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$bmp = New-Object System.Drawing.Bitmap($bounds.Width, $bounds.Height)
$gfx = [System.Drawing.Graphics]::FromImage($bmp)
$gfx.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
$gfx.Dispose()
$bmp.Save('{path}', [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
"#,
        path = tmp_str.replace('\'', "''")
    );

    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .map_err(|e| format!("PowerShell failed: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "PowerShell screenshot failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let bytes = std::fs::read(&tmp).map_err(|e| format!("Failed to read screenshot: {e}"))?;
    let _ = std::fs::remove_file(&tmp);
    Ok(bytes)
}

fn try_slurp_grim() -> Option<Result<Vec<u8>, String>> {
    use std::process::Command;

    let slurp = Command::new("slurp")
        .args([
            "-b",
            "#ffffff60",
            "-s",
            "#00000000",
            "-c",
            "#ffffffcc",
            "-w",
            "2",
        ])
        .output()
        .ok()?;

    if slurp.status.code() == Some(1) {
        return Some(Err("Selection cancelled".to_string()));
    }
    if !slurp.status.success() {
        return None;
    }

    let geometry = String::from_utf8_lossy(&slurp.stdout);
    let grim = match Command::new("grim")
        .args(["-g", geometry.trim(), "-"])
        .output()
    {
        Ok(out) => out,
        Err(e) => return Some(Err(format!("grim failed: {e}"))),
    };

    if grim.status.success() {
        Some(Ok(grim.stdout))
    } else {
        Some(Err(format!(
            "grim failed: {}",
            String::from_utf8_lossy(&grim.stderr)
        )))
    }
}

fn try_maim() -> Option<Result<Vec<u8>, String>> {
    use std::process::Command;

    let maim = Command::new("maim")
        .args(["-s", "-t", "0", "-c", "0.9,0.0,0.0,1"])
        .output()
        .ok()?;

    if maim.status.code() == Some(2) {
        return Some(Err("Selection cancelled".to_string()));
    }
    if maim.status.success() {
        return Some(Ok(maim.stdout));
    }

    None
}

#[cfg(target_os = "linux")]
async fn take_screenshot_portal() -> Result<Vec<u8>, String> {
    let response = ashpd::desktop::screenshot::Screenshot::request()
        .interactive(true)
        .modal(true)
        .send()
        .await
        .map_err(|e| format!("Screenshot request failed: {e}"))?
        .response()
        .map_err(|e| format!("Screenshot response failed: {e}"))?;

    let uri = response.uri().as_str();
    let path = uri
        .strip_prefix("file://")
        .ok_or_else(|| format!("Unexpected URI scheme: {uri}"))?;

    std::fs::read(path).map_err(|e| format!("Failed to read screenshot: {e}"))
}
