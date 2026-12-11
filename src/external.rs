//! Everything that reaches the network: GitHub's description of a repository's releases, the
//! downloads they list, and Patina's module catalog. Nothing else in Patina does.
//!
//! Also the apps added from GitHub before modules existed: the latest macOS release of a
//! repository, kept in Patina's own folder and opened in a window of its own.

use std::path::{Path, PathBuf};
use std::process::Command;

/// `owner/name` from what was typed: that form, or any github.com link to the repository.
pub fn parse_repo(text: &str) -> Option<(String, String)> {
    let text = text.trim().trim_end_matches('/');
    let path = match text.split_once("github.com") {
        Some((_, rest)) => rest.trim_start_matches([':', '/']),
        None if text.contains("://") || text.contains(' ') => return None,
        None => text,
    };
    let mut parts = path.split('/');
    let owner = parts.next()?;
    let name = parts.next()?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    // These end up in a URL and in a folder name.
    let safe = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && !s.starts_with('.')
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (safe(owner) && safe(name)).then(|| (owner.to_string(), name.to_string()))
}

/// The release file to download for this Mac: an archive or disk image for macOS, for this
/// processor if there is a choice. An Intel build is taken on Apple silicon when it is all
/// there is; the reverse cannot run.
pub fn pick_asset(names: &[String], arm: bool) -> Option<usize> {
    let has = |name: &str, marks: &[&str]| marks.iter().any(|m| name.contains(m));
    names
        .iter()
        .enumerate()
        .filter_map(|(i, name)| {
            let name = name.to_lowercase();
            let kind =
                if name.ends_with(".tar.gz") || name.ends_with(".tgz") || name.ends_with(".zip") {
                    2
                } else if name.ends_with(".dmg") {
                    1
                } else {
                    return None;
                };
            let other = [
                "linux", "windows", "win32", "win64", "android", "freebsd", "wasm",
            ];
            // A disk image is for macOS whatever it is called.
            let mac = has(&name, &["darwin", "macos", "mac", "osx", "apple"]) || kind == 1;
            if !mac || has(&name, &other) {
                return None;
            }
            let for_arm = has(&name, &["arm64", "aarch64", "silicon"]);
            let for_intel = has(&name, &["amd64", "x86_64", "x64", "intel"]);
            let arch = match (for_arm, for_intel, arm) {
                (true, false, true) | (false, true, false) => 5,
                _ if name.contains("universal") => 4,
                (false, false, _) | (true, true, _) => 3,
                (false, true, true) => 1,
                (true, false, false) => return None,
            };
            Some((arch * 10 + kind, i))
        })
        .max_by_key(|&(score, i)| (score, std::cmp::Reverse(i)))
        .map(|(_, i)| i)
}

/// An added app as it sits on disk.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    /// `owner/name` on GitHub.
    pub repo: String,
    /// The name of the app bundle without `.app`.
    pub name: String,
    pub app: PathBuf,
    /// The release it came from.
    pub tag: String,
    pub icon: Option<PathBuf>,
}

fn folder(dir: &Path, repo: &str) -> PathBuf {
    dir.join("apps").join(repo.replace('/', "__"))
}

pub fn find_app(dir: &Path, depth: u32) -> Option<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    if let Some(app) = entries
        .iter()
        .find(|p| p.extension().is_some_and(|e| e == "app") && p.is_dir())
    {
        return Some(app.clone());
    }
    if depth == 0 {
        return None;
    }
    entries
        .iter()
        .filter(|p| p.is_dir() && !p.is_symlink())
        .find_map(|p| find_app(p, depth - 1))
}

/// The app that was added from this repository, if it is still there.
pub fn load(dir: &Path, repo: &str) -> Option<Installed> {
    let home = folder(dir, repo);
    let app = find_app(&home, 0)?;
    let icon = home.join("icon.png");
    Some(Installed {
        repo: repo.to_string(),
        name: app.file_stem()?.to_string_lossy().into_owned(),
        app,
        tag: std::fs::read_to_string(home.join("release"))
            .unwrap_or_default()
            .trim()
            .to_string(),
        icon: icon.is_file().then_some(icon),
    })
}

pub fn remove(dir: &Path, repo: &str) {
    let _ = std::fs::remove_dir_all(folder(dir, repo));
}

fn run(cmd: &mut Command, what: &str) -> Result<Vec<u8>, String> {
    let out = cmd
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("{what}: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        let why = String::from_utf8_lossy(&out.stderr);
        Err(format!(
            "{what} failed: {}",
            why.trim().lines().last().unwrap_or("no reason given")
        ))
    }
}

fn curl() -> Command {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args(["--silent", "--show-error", "--fail", "--location"])
        .args([
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            "600",
        ])
        .args(["--user-agent", "patina"]);
    cmd
}

/// The latest release of a repository: its tag and the files it offers, name and address.
pub fn parse_release(json: &str) -> Result<(String, Vec<(String, String)>), String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|_| "GitHub's answer could not be read".to_string())?;
    let release = release_of(&value).ok_or("this repository has no release")?;
    Ok((release.tag, release.assets))
}

/// One release as GitHub describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    pub prerelease: bool,
    /// Name and download address of each file.
    pub assets: Vec<(String, String)>,
}

fn release_of(value: &serde_json::Value) -> Option<Release> {
    // A draft has no download addresses that work for anyone else.
    if value["draft"].as_bool() == Some(true) {
        return None;
    }
    Some(Release {
        tag: value["tag_name"].as_str()?.to_string(),
        prerelease: value["prerelease"].as_bool().unwrap_or(false),
        assets: value["assets"]
            .as_array()
            .map(|list| {
                list.iter()
                    .filter_map(|a| {
                        Some((
                            a["name"].as_str()?.to_string(),
                            a["browser_download_url"].as_str()?.to_string(),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default(),
    })
}

/// GitHub's answer for the latest release, or for the list of releases.
pub fn parse_releases(json: &str) -> Result<Vec<Release>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|_| "GitHub's answer could not be read".to_string())?;
    let releases: Vec<Release> = match value.as_array() {
        Some(list) => list.iter().filter_map(release_of).collect(),
        None => release_of(&value).into_iter().collect(),
    };
    if releases.is_empty() {
        return Err("this repository has no release".to_string());
    }
    Ok(releases)
}

/// The releases of `owner/name`: the latest one, or with `pre` the recent ones, pre-releases
/// included (GitHub's latest never is one). Takes as long as the network: not on the window's thread.
pub fn releases(repo: &str, pre: bool) -> Result<Vec<Release>, String> {
    let (owner, name) = parse_repo(repo).ok_or("not a repository")?;
    let api = if pre {
        format!("https://api.github.com/repos/{owner}/{name}/releases?per_page=20")
    } else {
        format!("https://api.github.com/repos/{owner}/{name}/releases/latest")
    };
    let json = run(curl().arg(&api), "asking GitHub for the releases")
        .map_err(|e| format!("{e} (is {repo} public, and does it have a release?)"))?;
    parse_releases(&String::from_utf8_lossy(&json))
}

/// Downloads one file a release lists. Only GitHub's own addresses: the list came from the
/// network.
pub fn download(url: &str, to: &Path) -> Result<(), String> {
    if !url.starts_with("https://github.com/") {
        return Err("the release points to a download outside GitHub".to_string());
    }
    run(curl().arg("--output").arg(to).arg(url), "downloading").map(|_| ())
}

/// Where Patina's module catalog is published: the file at the root of its repository.
pub const CATALOG_URL: &str = "https://raw.githubusercontent.com/7ucardie/Patina/main/catalog.json";

/// The published catalog, as text. The one address besides GitHub's release API and downloads
/// that Patina reaches.
pub fn fetch_catalog() -> Result<String, String> {
    let text = run(
        curl().args(["--max-filesize", "1000000"]).arg(CATALOG_URL),
        "fetching the module catalog",
    )?;
    String::from_utf8(text).map_err(|_| "the catalog is not text".to_string())
}

/// Downloads the latest macOS release of `owner/name` and unpacks its app into Patina's
/// folder. Takes as long as the download: call it from a thread of its own.
pub fn install(dir: &Path, owner: &str, name: &str) -> Result<Installed, String> {
    let repo = format!("{owner}/{name}");
    let api = format!("https://api.github.com/repos/{repo}/releases/latest");
    let json = run(curl().arg(&api), "asking GitHub for the latest release")
        .map_err(|e| format!("{e} (is {repo} public, and does it have a release?)"))?;
    let (tag, assets) = parse_release(&String::from_utf8_lossy(&json))?;
    let names: Vec<String> = assets.iter().map(|(name, _)| name.clone()).collect();
    let arm = cfg!(target_arch = "aarch64");
    let pick = pick_asset(&names, arm)
        .ok_or_else(|| format!("release {tag} of {repo} has no download for macOS"))?;
    let (file, url) = &assets[pick];
    // Only GitHub's own download addresses: the list came from the network.
    if !url.starts_with("https://github.com/") {
        return Err("the release points to a download outside GitHub".to_string());
    }

    let home = folder(dir, &repo);
    let work = home.with_extension("download");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let result = unpack(&work, file, url).and_then(|app| {
        let bundle = app.file_name().ok_or("the app has no name")?.to_owned();
        // macOS then checks the app the first time it opens, as for any download.
        let stamp = format!(
            "0081;{:x};Patina;",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0)
        );
        run(
            Command::new("/usr/bin/xattr")
                .args(["-r", "-w", "com.apple.quarantine", &stamp])
                .arg(&app),
            "marking the app as downloaded",
        )?;
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
        std::fs::rename(&app, home.join(&bundle)).map_err(|e| e.to_string())?;
        std::fs::write(home.join("release"), &tag).map_err(|e| e.to_string())?;
        icon(&home.join(&bundle), &home.join("icon.png"));
        load(dir, &repo).ok_or_else(|| "the app did not arrive".to_string())
    });
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn unpack(work: &Path, file: &str, url: &str) -> Result<PathBuf, String> {
    let lower = file.to_lowercase();
    let archive = work.join(if lower.ends_with(".dmg") {
        "download.dmg"
    } else if lower.ends_with(".zip") {
        "download.zip"
    } else {
        "download.tar.gz"
    });
    run(curl().arg("--output").arg(&archive).arg(url), "downloading")?;
    let out = work.join("out");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    if lower.ends_with(".dmg") {
        let mount = work.join("mount");
        std::fs::create_dir_all(&mount).map_err(|e| e.to_string())?;
        run(
            Command::new("/usr/bin/hdiutil")
                .args([
                    "attach",
                    "-nobrowse",
                    "-readonly",
                    "-noautoopen",
                    "-mountpoint",
                ])
                .arg(&mount)
                .arg(&archive),
            "opening the disk image",
        )?;
        let copied = find_app(&mount, 1)
            .ok_or_else(|| "the disk image holds no app".to_string())
            .and_then(|app| {
                let to = out.join(app.file_name().unwrap_or_default());
                run(
                    Command::new("/usr/bin/ditto").arg(&app).arg(&to),
                    "copying the app",
                )
                .map(|_| to)
            });
        let _ = Command::new("/usr/bin/hdiutil")
            .arg("detach")
            .arg(&mount)
            .output();
        return copied;
    }
    if lower.ends_with(".zip") {
        run(
            Command::new("/usr/bin/ditto")
                .args(["-x", "-k"])
                .arg(&archive)
                .arg(&out),
            "unpacking",
        )?;
    } else {
        run(
            Command::new("/usr/bin/tar")
                .arg("-xzf")
                .arg(&archive)
                .arg("-C")
                .arg(&out),
            "unpacking",
        )?;
    }
    find_app(&out, 3).ok_or_else(|| {
        "the download holds no .app: Patina can only add apps that ship as one".to_string()
    })
}

/// The app's own icon as a small png, for the rail. Without one the rail shows its initial.
fn icon(app: &Path, to: &Path) {
    let plist = app.join("Contents/Info.plist");
    let Ok(name) = run(
        Command::new("/usr/bin/plutil")
            .args(["-extract", "CFBundleIconFile", "raw", "-o", "-"])
            .arg(&plist),
        "reading the icon name",
    ) else {
        return;
    };
    let name = String::from_utf8_lossy(&name).trim().to_string();
    if name.is_empty() || name.contains('/') {
        return;
    }
    let mut icns = app.join("Contents/Resources").join(&name);
    if icns.extension().is_none() {
        icns.set_extension("icns");
    }
    let _ = run(
        Command::new("/usr/bin/sips")
            .args(["-s", "format", "png", "-Z", "128"])
            .arg(&icns)
            .arg("--out")
            .arg(to),
        "converting the icon",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_as_typed_or_as_a_link() {
        let repo = |text| parse_repo(text).map(|(o, n)| format!("{o}/{n}"));
        assert_eq!(repo("7ucardie/RustDU").as_deref(), Some("7ucardie/RustDU"));
        assert_eq!(
            repo(" https://github.com/7ucardie/RustDU.git ").as_deref(),
            Some("7ucardie/RustDU")
        );
        assert_eq!(
            repo("https://github.com/a-b/c.d/releases/tag/v1").as_deref(),
            Some("a-b/c.d")
        );
        assert_eq!(repo("git@github.com:a/b.git").as_deref(), Some("a/b"));
        for bad in [
            "",
            "rustdu",
            "a/..",
            "a b/c",
            "https://example.com/a/b",
            "a/b;rm",
            "../x/y",
        ] {
            assert_eq!(repo(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_download_for_this_mac() {
        let names: Vec<String> = [
            "rustdu-0.3.3-darwin-amd64.tar.gz",
            "rustdu-0.3.3-darwin-arm64.tar.gz",
            "rustdu-0.3.3-linux-arm64.tar.gz",
            "rustdu-0.3.3-windows-amd64.zip",
            "rustdu-0.3.3-windows-amd64-setup.exe",
            "SHA256SUMS",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(pick_asset(&names, true), Some(1));
        assert_eq!(pick_asset(&names, false), Some(0));
        // Intel only: runs on Apple silicon, so it is taken there too.
        assert_eq!(pick_asset(&names[..1], true), Some(0));
        // Apple silicon only: cannot run on Intel.
        assert_eq!(pick_asset(&names[1..2], false), None);
        assert_eq!(pick_asset(&names[2..], true), None);
        let others = ["App-1.2.dmg", "App-mac-universal.zip", "app_linux_x64.zip"]
            .map(String::from)
            .to_vec();
        assert_eq!(pick_asset(&others, true), Some(1));
        assert_eq!(pick_asset(&others[..1], false), Some(0));
    }

    #[test]
    fn a_release_as_github_describes_it() {
        let json = r#"{"tag_name":"v1.2","assets":[
            {"name":"a-darwin-arm64.tar.gz","browser_download_url":"https://github.com/o/a/releases/download/v1.2/a-darwin-arm64.tar.gz"},
            {"name":"broken"}]}"#;
        let (tag, assets) = parse_release(json).unwrap();
        assert_eq!(tag, "v1.2");
        assert_eq!(assets.len(), 1);
        assert!(
            parse_release(r#"{"message":"Not Found"}"#)
                .unwrap_err()
                .contains("no release")
        );
        assert!(parse_release("<html>").is_err());
    }

    #[test]
    fn releases_as_github_lists_them() {
        let json = r#"[
            {"tag_name":"v0.3.0-rc.1","prerelease":true,"draft":false,"assets":[]},
            {"tag_name":"v0.4.0","draft":true,"assets":[]},
            {"tag_name":"v0.2.0","prerelease":false,"assets":[{"name":"SHA256SUMS","browser_download_url":"https://github.com/o/a/releases/download/v0.2.0/SHA256SUMS"}]}
        ]"#;
        let releases = parse_releases(json).unwrap();
        assert_eq!(releases.len(), 2);
        assert!(releases[0].prerelease);
        assert_eq!(releases[1].tag, "v0.2.0");
        assert_eq!(releases[1].assets[0].0, "SHA256SUMS");
        let one = parse_releases(r#"{"tag_name":"v1","assets":[]}"#).unwrap();
        assert_eq!(one[0].tag, "v1");
        assert!(parse_releases("[]").is_err());
        assert!(parse_releases(r#"{"message":"Not Found"}"#).is_err());
    }

    #[test]
    fn downloads_only_from_github() {
        let to = std::env::temp_dir().join("patina-never-written");
        assert!(download("https://example.com/a.tar.gz", &to).is_err());
        assert!(download("http://github.com/a.tar.gz", &to).is_err());
        assert!(!to.exists());
    }

    #[test]
    fn an_added_app_is_found_again_and_removed() {
        let dir = std::env::temp_dir().join(format!("patina-test-{}", std::process::id()));
        let home = folder(&dir, "o/tool");
        std::fs::create_dir_all(home.join("Tool.app/Contents")).unwrap();
        std::fs::write(home.join("release"), "v2\n").unwrap();
        let found = load(&dir, "o/tool").unwrap();
        assert_eq!((found.name.as_str(), found.tag.as_str()), ("Tool", "v2"));
        assert_eq!(found.icon, None);
        remove(&dir, "o/tool");
        assert_eq!(load(&dir, "o/tool"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
