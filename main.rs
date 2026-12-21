use std::{
    cmp::Ordering,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};
type Result<T> = io::Result<T>;
const APP_NAME: &str = "Quick Resolution Changer";
const APP_ID: &str = "QuickResolutionChanger";
const LEGACY_APP_ID: &str = "QResPortable";
const VERSION: &str = "1.2.0";
const REPO_URL: &str = "https://github.com/Section0167/quick-resolution-changer";
const RELEASE_API: &str = "https://api.github.com/repos/Section0167/quick-resolution-changer/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/Section0167/quick-resolution-changer/releases/latest";
macro_rules! asset {
    ($name:literal) => {
        include_bytes!(concat!("assets/", $name))
    };
}
const FILES: &[(&str, &[u8])] = &[
    ("QRes.exe", asset!("QRes.exe")),
    ("qres.htm", asset!("qres.htm")),
    ("MultiMonitorTool.exe", asset!("MultiMonitorTool.exe")),
    ("MultiMonitorTool.chm", asset!("MultiMonitorTool.chm")),
    ("readme.txt", asset!("readme.txt")),
];
const CONFIG: &[u8] = asset!("config.txt");
const DEFAULTS: &[(&str, &[u8])] = &[
    (
        "1440x1440_240Hz.cfg",
        asset!("MonitorLayouts/1440x1440_240Hz.cfg"),
    ),
    (
        "2560x1440_240Hz.cfg",
        asset!("MonitorLayouts/2560x1440_240Hz.cfg"),
    ),
];
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn ask(prompt: &str) -> Result<String> {
    print!("{prompt} ");
    io::stdout().flush()?;
    let mut s = String::new();
    if io::stdin().read_line(&mut s)? == 0 {
        return Ok("0".into());
    }
    Ok(s.trim().to_uppercase())
}
fn system32(bin: &str) -> PathBuf {
    PathBuf::from(env::var_os("SystemRoot").unwrap_or_default())
        .join("System32")
        .join(bin)
}
fn parse_semver(v: &str) -> [u32; 3] {
    let mut out = [0u32; 3];
    for (slot, part) in out
        .iter_mut()
        .zip(v.trim().trim_start_matches(['v', 'V']).split('.'))
    {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        *slot = digits.parse().unwrap_or(0);
    }
    out
}
fn cmp_semver(a: &str, b: &str) -> Ordering {
    parse_semver(a).cmp(&parse_semver(b))
}
fn json_strings<'a>(body: &'a str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let mut out = vec![];
    let mut rest = body;
    while let Some(pos) = rest.find(&needle) {
        rest = &rest[pos + needle.len()..];
        let trimmed = rest.trim_start();
        let Some(after_colon) = trimmed.strip_prefix(':') else {
            continue;
        };
        let after_ws = after_colon.trim_start();
        let Some(mut s) = after_ws.strip_prefix('"') else {
            continue;
        };
        let mut val = String::new();
        let mut esc = false;
        let mut ended = false;
        for (idx, ch) in s.char_indices() {
            if esc {
                val.push(ch);
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                s = &s[idx + 1..];
                ended = true;
                break;
            } else {
                val.push(ch);
            }
        }
        if ended {
            out.push(val);
            rest = s;
        }
    }
    out
}
fn find_exe_download_url(body: &str) -> Option<String> {
    let prefix = format!("{REPO_URL}/releases/download/");
    json_strings(body, "browser_download_url")
        .into_iter()
        .find(|u| u.starts_with(&prefix) && u.ends_with(".exe"))
}
fn check_update(interactive: bool) -> Result<()> {
    println!("Đang kiểm tra cập nhật trên GitHub (hiện tại v{VERSION})...");
    let output = Command::new(system32("curl.exe"))
        .args([
            "-fsSL",
            "--max-time",
            "15",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {APP_ID}/{VERSION}"),
            RELEASE_API,
        ])
        .output();
    let Ok(out) = output else {
        println!("Không gọi được curl.exe. Mở thủ công: {RELEASES_PAGE}");
        return Ok(());
    };
    if !out.status.success() {
        println!(
            "Không kết nối được GitHub ({}). Mở thủ công: {RELEASES_PAGE}",
            out.status
        );
        return Ok(());
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let Some(raw_tag) = json_strings(&body, "tag_name").into_iter().next() else {
        println!("Không đọc được phiên bản mới. Mở thủ công: {RELEASES_PAGE}");
        return Ok(());
    };
    let latest = raw_tag.trim().trim_start_matches(['v', 'V']).to_string();
    let html_url = json_strings(&body, "html_url")
        .into_iter()
        .find(|u| u.starts_with(&format!("{REPO_URL}/releases/")))
        .unwrap_or_else(|| RELEASES_PAGE.to_string());
    if cmp_semver(&latest, VERSION) != Ordering::Greater {
        println!("Đang dùng bản mới nhất (v{VERSION}).");
        return Ok(());
    }
    println!("Có bản mới: v{latest} (hiện tại: v{VERSION})");
    println!("Trang phát hành: {html_url}");
    if !interactive {
        return Ok(());
    }
    let exe_url = find_exe_download_url(&body);
    let prompt = if exe_url.is_some() {
        "Tải bản mới (D), mở trang Release (O) hay bỏ qua (N)? [D/O/N]"
    } else {
        "Mở trang Release để tải (O) hay bỏ qua (N)? [O/N]"
    };
    match ask(prompt)?.as_str() {
        "O" => {
            let _ = Command::new(system32("rundll32.exe"))
                .args(["url.dll,FileProtocolHandler", &html_url])
                .spawn();
        }
        "D" => {
            let Some(url) = exe_url else {
                println!("Không thấy tệp .exe trong Release. Mở: {html_url}");
                return Ok(());
            };
            let file_name = format!("{APP_ID}-v{latest}.exe");
            let mut dest = env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join(&file_name)))
                .unwrap_or_else(|| PathBuf::from(&file_name));
            let staging = dest.with_extension("exe.part");
            let dl = Command::new(system32("curl.exe"))
                .args([
                    "-fsSL",
                    "--max-time",
                    "60",
                    "-H",
                    &format!("User-Agent: {APP_ID}/{VERSION}"),
                    "-o",
                ])
                .arg(&staging)
                .arg(&url)
                .status();
            let ok = match dl {
                Ok(st) if st.success() => fs::read(&staging)
                    .map(|b| b.len() > 65536 && b.starts_with(b"MZ"))
                    .unwrap_or(false),
                _ => false,
            };
            if !ok {
                let _ = fs::remove_file(&staging);
                if let Some(profile) = env::var_os("USERPROFILE") {
                    dest = PathBuf::from(profile).join("Downloads").join(&file_name);
                    let dl2 = Command::new(system32("curl.exe"))
                        .args([
                            "-fsSL",
                            "--max-time",
                            "60",
                            "-H",
                            &format!("User-Agent: {APP_ID}/{VERSION}"),
                            "-o",
                        ])
                        .arg(&dest)
                        .arg(&url)
                        .status();
                    if matches!(dl2, Ok(st) if st.success())
                        && fs::read(&dest)
                            .map(|b| b.len() > 65536 && b.starts_with(b"MZ"))
                            .unwrap_or(false)
                    {
                        println!("Đã tải bản mới về: {}", dest.display());
                        println!("Đóng cửa sổ này và chạy tệp mới (hoặc thay thế {APP_ID}.exe cũ).");
                        return Ok(());
                    }
                    let _ = fs::remove_file(&dest);
                }
                println!("Tải bản mới thất bại. Mở thủ công: {html_url}");
                return Ok(());
            }
            fs::rename(&staging, &dest)?;
            println!("Đã tải bản mới về: {}", dest.display());
            println!("Đóng cửa sổ này và chạy tệp mới (hoặc thay thế {APP_ID}.exe cũ).");
        }
        _ => {}
    }
    Ok(())
}
fn run(dir: &Path, name: &str, args: &[&str], file: Option<&Path>) -> Result<()> {
    let mut c = Command::new(dir.join(name));
    c.current_dir(dir).args(args);
    if let Some(f) = file {
        c.arg(f);
    }
    let status = c.status()?;
    if !status.success() {
        return Err(io::Error::other(format!("{name} {status}")));
    }
    Ok(())
}
fn layout(dir: &Path, save: bool, f: &Path) -> Result<()> {
    run(
        dir,
        "MultiMonitorTool.exe",
        &[if save { "/SaveConfig" } else { "/LoadConfig" }],
        Some(f),
    )?;
    if save && !fs::read(f)?.starts_with(b"[Monitor") {
        return Err(io::Error::other("Bố cục không hợp lệ"));
    }
    Ok(())
}
fn parse(s: &str) -> Result<Vec<(&str, [u32; 3])>> {
    let mut modes = vec![];
    for (n, l) in s.trim_start_matches('\u{feff}').lines().enumerate() {
        let l = l.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let bad = || io::Error::other(format!("Kiểm tra dòng {} trong config.txt", n + 1));
        let p: Vec<_> = l.split('|').map(str::trim).collect();
        if p.len() != 4 || p[0].is_empty() {
            return Err(bad());
        }
        let num = |i: usize| p[i].parse::<u32>().ok().filter(|x| *x > 0).ok_or_else(bad);
        modes.push((p[0], [num(1)?, num(2)?, num(3)?]));
    }
    if modes.is_empty() {
        return Err(io::Error::other("Cấu hình trống"));
    }
    Ok(modes)
}
fn copy_dir_files(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name() {
                fs::copy(&path, dst.join(name))?;
            }
        }
    }
    Ok(())
}

fn resolve_data_dir(local_app_data: &Path) -> Result<(PathBuf, bool)> {
    let root = local_app_data.join(APP_ID);
    if root.try_exists()? {
        return Ok((root, false));
    }
    let legacy = local_app_data.join(LEGACY_APP_ID);
    if legacy.is_dir() {
        let stage = local_app_data.join(format!(
            "{APP_ID}-migrate-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let migrate = || -> Result<()> {
            fs::create_dir_all(stage.join("MonitorLayouts"))?;
            let legacy_cfg = legacy.join("config.txt");
            if legacy_cfg.is_file() {
                fs::copy(&legacy_cfg, stage.join("config.txt"))?;
            }
            let legacy_layouts = legacy.join("MonitorLayouts");
            if legacy_layouts.is_dir() {
                copy_dir_files(&legacy_layouts, &stage.join("MonitorLayouts"))?;
            }
            fs::rename(&stage, &root)?;
            Ok(())
        };
        match migrate() {
            Ok(()) => return Ok((root, true)),
            Err(e) => {
                let _ = fs::remove_dir_all(&stage);
                eprintln!("Cảnh báo: không sao chép được dữ liệu cũ từ {LEGACY_APP_ID} ({e}).");
            }
        }
    }
    Ok((root, false))
}

fn main_inner() -> Result<()> {
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-update")) {
        return check_update(false);
    }
    let tmp = env::temp_dir().join(format!(
        "{APP_ID}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&tmp)?;
    let _guard = Temp(tmp.clone());
    for &(name, data) in FILES {
        fs::write(tmp.join(name), data)?;
    }
    let now = tmp.join("current.cfg");
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check")) {
        run(&tmp, "QRes.exe", &["/s"], None)?;
        layout(&tmp, true, &now)?;
        println!(
            "Màn hình: {}",
            String::from_utf8_lossy(&fs::read(now)?)
                .matches("[Monitor")
                .count()
        );
        return Ok(());
    }
    let local_app_data = PathBuf::from(
        env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("Thiếu LOCALAPPDATA"))?,
    );
    let (root, migrated) = resolve_data_dir(&local_app_data)?;
    let profiles = root.join("MonitorLayouts");
    fs::create_dir_all(&profiles)?;
    if migrated {
        println!("Đã sao chép cấu hình và bố cục từ {LEGACY_APP_ID} sang {APP_ID}.");
    }
    let config = root.join("config.txt");
    loop {
        let data = if config.try_exists()? {
            fs::read_to_string(&config)?
        } else {
            String::from_utf8_lossy(CONFIG).into_owned()
        };
        println!("\n  {APP_NAME} v{VERSION}  |  Độ phân giải và bố cục\n");
        let modes = parse(&data).unwrap_or_else(|e| {
            println!("{e}");
            vec![]
        });
        for (i, (label, [_, _, hz])) in modes.iter().enumerate() {
            println!("  {}. {label}  ·  {hz} Hz", i + 1);
        }
        println!("\n  U. Thiết lập lại bố cục\n  C. Sửa cấu hình\n  R. Khôi phục trước khi thiết lập\n  K. Kiểm tra cập nhật (GitHub)\n  0. Thoát");
        let mut choice = ask("Chọn:")?;
        let backup = profiles.join("BeforeSetup.cfg");
        match choice.as_str() {
            "0" => return Ok(()),
            "K" => {
                check_update(true)?;
                continue;
            }
            "C" => {
                if !config.try_exists()? {
                    fs::write(&config, CONFIG)?;
                }
                Command::new(system32("notepad.exe")).arg(&config).spawn()?;
                ask("Lưu file rồi nhấn Enter để đọc lại.")?;
                continue;
            }
            "R" => {
                if backup.is_file() {
                    if ask("Khôi phục bố cục trước đó? [Y/N]")? == "Y" {
                        layout(&tmp, false, &backup)?;
                    }
                } else {
                    println!("Chưa có bản sao lưu.")
                }
                continue;
            }
            _ => {}
        }
        let setup = choice == "U";
        if setup {
            choice = ask("Số chế độ:")?;
        }
        let Some((_, [w, h, hz])) = choice
            .parse::<usize>()
            .ok()
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| modes.get(i))
            .copied()
        else {
            continue;
        };
        let name = format!("{w}x{h}_{hz}Hz.cfg");
        let profile = profiles.join(&name);
        if !setup {
            if profile.is_file() {
                return layout(&tmp, false, &profile);
            }
            if let Some(&(_, bytes)) = DEFAULTS.iter().find(|(n, _)| *n == name) {
                layout(&tmp, true, &now)?;
                let signature = |b: &[u8]| {
                    String::from_utf8_lossy(b)
                        .lines()
                        .filter(|l| {
                            !l.starts_with("Width=")
                                && !l.starts_with("Height=")
                                && !l.starts_with("DisplayFrequency=")
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                if signature(&fs::read(&now)?) == signature(bytes)
                    && ask("Dùng bố cục một màn hình có sẵn? [Y/N]")? == "Y"
                {
                    let preset = tmp.join(name);
                    fs::write(&preset, bytes)?;
                    return layout(&tmp, false, &preset);
                }
            }
        }
        if ask(&format!(
            "Đổi màn hình chính sang {w} × {h} @ {hz} Hz? [Y/N]"
        ))? != "Y"
        {
            continue;
        }
        let staging = profiles.join(format!("new-{}.cfg", std::process::id()));
        layout(&tmp, true, &staging)?;
        fs::rename(&staging, &backup)?;
        let change = || -> Result<bool> {
            run(
                &tmp,
                "QRes.exe",
                &[
                    "/x",
                    &w.to_string(),
                    "/y",
                    &h.to_string(),
                    "/r",
                    &hz.to_string(),
                ],
                None,
            )?;
            let _ = Command::new(
                PathBuf::from(env::var_os("SystemRoot").unwrap_or_default()).join("explorer.exe"),
            )
            .arg("ms-settings:display")
            .spawn();
            if ask("Kiểm tra Hz, chỉnh vị trí màn hình và bấm Apply. Lưu bố cục? [Y/N]")? != "Y"
            {
                return Ok(false);
            }
            layout(&tmp, true, &staging)?;
            fs::rename(&staging, &profile)?;
            Ok(true)
        };
        match change() {
            Ok(true) => println!("Đã lưu."),
            result => {
                layout(&tmp, false, &backup)?;
                result?;
                println!("Đã khôi phục.")
            }
        }
    }
}
fn main() {
    if let Err(e) = main_inner() {
        eprintln!("Lỗi: {e}");
        let _ = ask("Nhấn Enter để thoát.");
        std::process::exit(1)
    }
}
#[test]
fn config() {
    assert_eq!(
        parse(std::str::from_utf8(CONFIG).unwrap())
            .unwrap()
            .iter()
            .map(|m| m.1)
            .collect::<Vec<_>>(),
        [[2560, 1440, 240], [1440, 1440, 240]]
    );
    for s in ["", "#", "test|1|0|3", "a|1|2|3&start", "x|2|3"] {
        assert!(parse(s).is_err())
    }
}
#[test]
fn semver_and_json() {
    assert_eq!(cmp_semver("v1.3.0", "1.2.0"), Ordering::Greater);
    assert_eq!(cmp_semver("1.2.0", "v1.2.0"), Ordering::Equal);
    assert_eq!(cmp_semver("1.1.9", "1.2.0"), Ordering::Less);
    let sample = r#"{"tag_name":"v1.3.0","html_url":"https://github.com/Section0167/quick-resolution-changer/releases/tag/v1.3.0","assets":[{"browser_download_url":"https://github.com/Section0167/quick-resolution-changer/releases/download/v1.3.0/something.zip"},{"browser_download_url":"https://github.com/Section0167/quick-resolution-changer/releases/download/v1.3.0/QuickResolutionChanger.exe"}]}"#;
    assert_eq!(json_strings(sample, "tag_name"), vec!["v1.3.0"]);
    assert_eq!(
        find_exe_download_url(sample).as_deref(),
        Some("https://github.com/Section0167/quick-resolution-changer/releases/download/v1.3.0/QuickResolutionChanger.exe")
    );
    let wrong_repo = r#"{"tag_name":"v1.0.0","html_url":"https://github.com/wrong/repo/releases/tag/v1.0.0","assets":[{"browser_download_url":"https://github.com/wrong/repo/releases/download/v1.0.0/file.exe"}]}"#;
    assert_eq!(find_exe_download_url(wrong_repo), None);
}
#[test]
fn legacy_data_migration() {
    let unique = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = env::temp_dir().join(format!(
        "qrc-migration-test-{}-{}",
        std::process::id(),
        unique
    ));
    let _guard = Temp(base.clone());

    let legacy = base.join(LEGACY_APP_ID);
    let legacy_layouts = legacy.join("MonitorLayouts");
    fs::create_dir_all(&legacy_layouts).unwrap();
    let cfg_bytes = b"2560 x 1440 | 2560 | 1440 | 240\n";
    let layout_bytes = b"[Monitor0]\nWidth=2560\nHeight=1440\nDisplayFrequency=240\n";
    fs::write(legacy.join("config.txt"), cfg_bytes).unwrap();
    fs::write(legacy_layouts.join("2560x1440_240Hz.cfg"), layout_bytes).unwrap();

    // Case 1: legacy exists, new dir absent -> atomic copy, legacy untouched
    let (root, migrated) = resolve_data_dir(&base).unwrap();
    assert_eq!(root, base.join(APP_ID));
    assert!(migrated);
    assert_eq!(fs::read(root.join("config.txt")).unwrap(), cfg_bytes);
    assert_eq!(
        fs::read(root.join("MonitorLayouts").join("2560x1440_240Hz.cfg")).unwrap(),
        layout_bytes
    );
    assert_eq!(fs::read(legacy.join("config.txt")).unwrap(), cfg_bytes);
    assert_eq!(
        fs::read(legacy_layouts.join("2560x1440_240Hz.cfg")).unwrap(),
        layout_bytes
    );

    // Case 2: new dir already exists -> do not overwrite
    let modified = b"1920 x 1080 | 1920 | 1080 | 240\n";
    fs::write(root.join("config.txt"), modified).unwrap();
    let (root2, migrated2) = resolve_data_dir(&base).unwrap();
    assert_eq!(root2, root);
    assert!(!migrated2);
    assert_eq!(fs::read(root2.join("config.txt")).unwrap(), modified);

    // Case 3: fresh base with no legacy dir
    let fresh = base.join("fresh");
    fs::create_dir_all(&fresh).unwrap();
    let (fresh_root, fresh_migrated) = resolve_data_dir(&fresh).unwrap();
    assert_eq!(fresh_root, fresh.join(APP_ID));
    assert!(!fresh_migrated);
}
