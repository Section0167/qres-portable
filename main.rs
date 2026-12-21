use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};
type Result<T> = io::Result<T>;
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
fn main_inner() -> Result<()> {
    let tmp = env::temp_dir().join(format!(
        "QRes-{}-{}",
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
    let root = PathBuf::from(
        env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("Thiếu LOCALAPPDATA"))?,
    )
    .join("QResPortable");
    let profiles = root.join("MonitorLayouts");
    fs::create_dir_all(&profiles)?;
    let config = root.join("config.txt");
    loop {
        let data = if config.try_exists()? {
            fs::read_to_string(&config)?
        } else {
            String::from_utf8_lossy(CONFIG).into_owned()
        };
        println!("\n  QRes Portable  |  Độ phân giải và bố cục\n");
        let modes = parse(&data).unwrap_or_else(|e| {
            println!("{e}");
            vec![]
        });
        for (i, (label, [_, _, hz])) in modes.iter().enumerate() {
            println!("  {}. {label}  ·  {hz} Hz", i + 1);
        }
        println!("\n  U. Thiết lập lại bố cục\n  C. Sửa cấu hình\n  R. Khôi phục trước khi thiết lập\n  0. Thoát");
        let mut choice = ask("Chọn:")?;
        let backup = profiles.join("BeforeSetup.cfg");
        match choice.as_str() {
            "0" => return Ok(()),
            "C" => {
                if !config.try_exists()? {
                    fs::write(&config, CONFIG)?;
                }
                Command::new(
                    PathBuf::from(env::var_os("SystemRoot").unwrap_or_default())
                        .join("System32/notepad.exe"),
                )
                .arg(&config)
                .spawn()?;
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
