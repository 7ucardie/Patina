//! Modules on disk: installing one from a release (checksum, unpacking, what macOS thinks of
//! it), finding the installed ones again, the catalog of known modules, which release is newer,
//! and replacing Patina's own bundle. The network is reached through src/external.rs only.

use crate::external;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The catalog as it was when this Patina was built; replaced by the published one when that
/// has been fetched.
pub const BUNDLED_CATALOG: &str = include_str!("../catalog.json");

/// Patina's own repository, for its updates.
pub const PATINA_REPO: &str = "7ucardie/Patina";

/// Contain's repository: the one app of the suite that acts, installed only from the catalog.
pub const CONTAIN_REPO: &str = "7ucardie/Contain";

/// A module as it sits on disk, or a local app named in the settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    /// `owner/name` for an installed module, `local:<path>` for one named in the settings.
    pub key: String,
    /// The bundle's name without `.app`, until the module says its own.
    pub name: String,
    pub app: PathBuf,
    pub binary: PathBuf,
    pub repo: Option<String>,
    pub tag: Option<String>,
}

pub fn modules_dir(base: &Path) -> PathBuf {
    base.join("modules")
}

fn folder(base: &Path, repo: &str) -> PathBuf {
    modules_dir(base).join(repo.replace('/', "__"))
}

/// The program inside a bundle: the one in Contents/MacOS named like the bundle, or the
/// only one there. A path that is not a bundle is taken as the program itself.
pub fn binary_of(app: &Path, hint: Option<&str>) -> Option<PathBuf> {
    if app.is_file() {
        return Some(app.to_path_buf());
    }
    let dir = app.join("Contents/MacOS");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let stem = app.file_stem()?.to_string_lossy().to_lowercase();
    let named = |want: &str| {
        files
            .iter()
            .find(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().to_lowercase() == want)
            })
            .cloned()
    };
    hint.and_then(|h| named(&h.to_lowercase()))
        .or_else(|| named(&stem))
        .or_else(|| (files.len() == 1).then(|| files[0].clone()))
}

/// `key = value` lines: the repository, the release tag and when it was installed.
pub fn parse_info(text: &str) -> Option<(String, String)> {
    let values = crate::settings::parse(text);
    let repo = values.get("repo")?;
    external::parse_repo(repo)?;
    Some((repo.clone(), values.get("tag").cloned().unwrap_or_default()))
}

fn format_info(repo: &str, tag: &str, installed: u64) -> String {
    format!("repo = {repo}\ntag = {tag}\ninstalled = {installed}\n")
}

/// The module installed from this repository, if it is there.
pub fn load(base: &Path, repo: &str) -> Option<Installed> {
    let home = folder(base, repo);
    let (repo, tag) = parse_info(&std::fs::read_to_string(home.join("info")).ok()?)?;
    let app = external::find_app(&home, 0)?;
    let binary = binary_of(&app, None)?;
    Some(Installed {
        key: repo.clone(),
        name: app.file_stem()?.to_string_lossy().into_owned(),
        app,
        binary,
        repo: Some(repo),
        tag: Some(tag),
    })
}

/// Every installed module, by name.
pub fn installed(base: &Path) -> Vec<Installed> {
    let Ok(entries) = std::fs::read_dir(modules_dir(base)) else {
        return Vec::new();
    };
    let mut found: Vec<Installed> = entries
        .flatten()
        .filter_map(|e| {
            let info = std::fs::read_to_string(e.path().join("info")).ok()?;
            let (repo, _) = parse_info(&info)?;
            // The folder must be the one for that repository: a stray copy is not a module.
            (folder(base, &repo) == e.path())
                .then(|| load(base, &repo))
                .flatten()
        })
        .collect();
    found.sort_by_key(|m| m.name.to_lowercase());
    found
}

/// Apps named in the settings as `module = /path/to/App.app, …`: modules without a release,
/// for working on one.
pub fn local(setting: Option<&str>) -> Vec<Installed> {
    setting
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .filter_map(|path| {
            let app = PathBuf::from(path);
            let binary = binary_of(&app, None)?;
            let name = app.file_stem()?.to_string_lossy().into_owned();
            Some(Installed {
                key: format!("local:{path}"),
                name,
                app,
                binary,
                repo: None,
                tag: None,
            })
        })
        .collect()
}

pub fn remove(base: &Path, repo: &str) {
    let _ = std::fs::remove_dir_all(folder(base, repo));
}

/// One module the catalog knows.
#[derive(Clone, Debug, PartialEq)]
pub struct Known {
    pub name: String,
    pub repo: String,
    pub binary: String,
    pub description: String,
    pub min_patina: String,
    pub protocol: u32,
    /// It speaks the module protocol already.
    pub module: bool,
}

pub fn parse_catalog(json: &str) -> Result<Vec<Known>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("the catalog could not be read: {e}"))?;
    let list = value["modules"]
        .as_array()
        .ok_or("the catalog lists no modules")?;
    let mut known = Vec::new();
    for (i, m) in list.iter().enumerate() {
        let text = |key: &str| {
            m[key]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("module {} has no {key}", i + 1))
        };
        let repo = text("repo")?;
        if external::parse_repo(&repo).map(|(o, n)| format!("{o}/{n}")) != Some(repo.clone()) {
            return Err(format!("module {} has no valid repository", i + 1));
        }
        let min_patina = text("min_patina")?;
        if parse_version(&min_patina).is_none() {
            return Err(format!("module {} has no valid min_patina", i + 1));
        }
        known.push(Known {
            name: text("name")?,
            repo,
            binary: text("binary")?,
            description: text("description")?,
            min_patina,
            protocol: m["protocol"]
                .as_u64()
                .and_then(|p| u32::try_from(p).ok())
                .ok_or_else(|| format!("module {} has no protocol", i + 1))?,
            module: m["module"].as_bool().unwrap_or(false),
        });
    }
    Ok(known)
}

/// The apps compiled into this Patina and their versions, from its Cargo.lock: the `patina-` packages,
/// fetched next to it or, built from crates.io, from there; named as in the catalog (`patina-redline`
/// is `redline`).
pub fn built_versions(lock: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for block in lock.split("[[package]]").skip(1) {
        let field = |key: &str| {
            block.lines().find_map(|l| {
                l.strip_prefix(key)?
                    .trim_start()
                    .strip_prefix('=')?
                    .trim()
                    .strip_prefix('"')?
                    .strip_suffix('"')
                    .map(str::to_string)
            })
        };
        let (Some(name), Some(version)) = (field("name"), field("version")) else {
            continue;
        };
        let Some(key) = name.strip_prefix("patina-") else {
            continue;
        };
        if name != env!("CARGO_PKG_NAME") {
            out.push((key.to_string(), version));
        }
    }
    out
}

/// Whether this Patina can run a module the catalog lists, and if not, why.
pub fn usable(known: &Known, patina: &str, protocol: u32) -> Result<(), String> {
    if !known.module {
        return Err("not available as a module yet".to_string());
    }
    let new_enough = match (parse_version(patina), parse_version(&known.min_patina)) {
        (Some(have), Some(need)) => have >= need,
        _ => false,
    };
    if !new_enough || known.protocol > protocol {
        return Err(format!("needs Patina {} or newer", known.min_patina));
    }
    if known.protocol < protocol {
        return Err("needs an update for this Patina".to_string());
    }
    Ok(())
}

/// Contain's entry, from the catalog or, while the published one predates Contain, from the one
/// Patina was built with.
pub fn contain_entry(catalog: &[Known]) -> Option<Known> {
    let find = |list: &[Known]| list.iter().find(|k| k.repo == CONTAIN_REPO).cloned();
    find(catalog).or_else(|| find(&parse_catalog(BUNDLED_CATALOG).ok()?))
}

/// The catalog last fetched, or the one Patina was built with.
pub fn cached_catalog(base: Option<&Path>) -> Vec<Known> {
    base.and_then(|b| std::fs::read_to_string(b.join("catalog.json")).ok())
        .and_then(|text| parse_catalog(&text).ok())
        .unwrap_or_else(|| parse_catalog(BUNDLED_CATALOG).expect("bundled catalog is valid"))
}

/// Fetches the published catalog when the copy kept is a day old or more, keeps it, and
/// returns it; None when the copy is recent. On a thread of its own.
pub fn refresh_catalog(base: &Path) -> Result<Option<String>, String> {
    let cache = base.join("catalog.json");
    let recent = std::fs::metadata(&cache)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| at.elapsed().ok())
        .is_some_and(|age| age < std::time::Duration::from_secs(24 * 3600));
    if recent {
        return Ok(None);
    }
    let text = external::fetch_catalog()?;
    parse_catalog(&text)?;
    std::fs::create_dir_all(base).map_err(|e| e.to_string())?;
    std::fs::write(&cache, &text).map_err(|e| e.to_string())?;
    Ok(Some(text))
}

/// The newest release of `repo` that is an update for the installed tag, if there is one.
/// On a thread of its own.
pub fn latest_update(repo: &str, installed: &str) -> Result<Option<String>, String> {
    let pre = parse_version(installed).is_some_and(|v| v.is_pre());
    let releases = external::releases(repo, pre)?;
    Ok(newest_update(
        releases.iter().map(|r| r.tag.as_str()),
        installed,
    ))
}

/// A version from a tag like `v0.2.0` or `0.3.0-rc.1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    core: [u64; 3],
    pre: Vec<String>,
}

pub fn parse_version(tag: &str) -> Option<Version> {
    let text = tag.trim();
    let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
    // Build metadata does not order releases.
    let text = text.split('+').next()?;
    let (core, pre) = match text.split_once('-') {
        Some((core, pre)) => (core, pre.split('.').map(str::to_string).collect()),
        None => (text, Vec::new()),
    };
    let mut numbers = core.split('.').map(|n| n.parse::<u64>().ok());
    let core = [numbers.next()??, numbers.next()??, numbers.next()??];
    if numbers.next().is_some() {
        return None;
    }
    let pre: Vec<String> = pre;
    if pre.iter().any(|p| p.is_empty()) {
        return None;
    }
    Some(Version { core, pre })
}

impl Version {
    pub fn is_pre(&self) -> bool {
        !self.pre.is_empty()
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (a, b) in self.pre.iter().zip(&other.pre) {
                        let order = match (a.parse::<u64>(), b.parse::<u64>()) {
                            (Ok(a), Ok(b)) => a.cmp(&b),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => a.cmp(b),
                        };
                        if order != Ordering::Equal {
                            return order;
                        }
                    }
                    self.pre.len().cmp(&other.pre.len())
                }
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The newest of these tags that is an update for `installed`: newer, and a pre-release only
/// for someone who is on a pre-release already.
pub fn newest_update<'a>(
    tags: impl IntoIterator<Item = &'a str>,
    installed: &str,
) -> Option<String> {
    let have = parse_version(installed)?;
    tags.into_iter()
        .filter_map(|tag| Some((parse_version(tag)?, tag)))
        .filter(|(v, _)| (have.is_pre() || !v.is_pre()) && *v > have)
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, tag)| tag.to_string())
}

/// `SHA256SUMS` as `sha256sum` writes it: the checksum this file should have.
pub fn expected_sum(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, name) = line.trim().split_once(char::is_whitespace)?;
        let name = name.trim_start();
        let name = name.strip_prefix('*').unwrap_or(name);
        let valid = hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit());
        (valid && name == file).then(|| hash.to_lowercase())
    })
}

/// What macOS thinks of an app, from `spctl --assess --type execute -v`.
#[derive(Clone, Debug, PartialEq)]
pub enum Assessment {
    /// Gatekeeper runs it without asking: notarized, or from Apple or the App Store.
    Accepted(String),
    /// Signed ad hoc, not notarized, or not signed at all.
    Rejected(String),
}

/// `spctl` says `<path>: accepted` or `: rejected` on stderr, then `source=…`; it exits 0
/// only when it accepts.
pub fn parse_spctl(success: bool, text: &str) -> Assessment {
    let source = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("source="))
        .unwrap_or_default()
        .to_string();
    let accepted = text.lines().any(|l| l.trim_end().ends_with(": accepted"));
    if success && accepted {
        Assessment::Accepted(source)
    } else if source.is_empty() {
        Assessment::Rejected("not notarized by Apple".to_string())
    } else {
        Assessment::Rejected(source)
    }
}

fn run(cmd: &mut Command, what: &str) -> Result<std::process::Output, String> {
    cmd.stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("{what}: {e}"))
}

fn checked(cmd: &mut Command, what: &str) -> Result<Vec<u8>, String> {
    let out = run(cmd, what)?;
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

fn sha256(file: &Path) -> Result<String, String> {
    let out = checked(
        Command::new("/usr/bin/shasum")
            .args(["-a", "256"])
            .arg(file),
        "computing the checksum",
    )?;
    String::from_utf8_lossy(&out)
        .split_whitespace()
        .next()
        .map(str::to_lowercase)
        .ok_or_else(|| "no checksum".to_string())
}

fn assess(app: &Path) -> Assessment {
    match run(
        Command::new("/usr/sbin/spctl")
            .args(["--assess", "--type", "execute", "-v"])
            .arg(app),
        "asking macOS about the app",
    ) {
        Ok(out) => parse_spctl(
            out.status.success(),
            &format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        ),
        Err(why) => Assessment::Rejected(why),
    }
}

/// Marks a bundle as downloaded, as a browser would: macOS checks it before it first runs.
fn quarantine(app: &Path) -> Result<(), String> {
    let stamp = format!(
        "0081;{:x};Patina;",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
    checked(
        Command::new("/usr/bin/xattr")
            .args(["-r", "-w", "com.apple.quarantine", &stamp])
            .arg(app),
        "marking the app as downloaded",
    )
    .map(|_| ())
}

fn unquarantine(app: &Path) -> Result<(), String> {
    checked(
        Command::new("/usr/bin/xattr")
            .args(["-r", "-d", "com.apple.quarantine"])
            .arg(app),
        "allowing the app",
    )
    .map(|_| ())
}

/// The team that signed an app, from `codesign -dv`; None when it is signed ad hoc or not at all.
pub fn parse_team(text: &str) -> Option<String> {
    text.lines()
        .find_map(|l| l.trim().strip_prefix("TeamIdentifier="))
        .filter(|team| *team != "not set")
        .map(String::from)
}

fn team(app: &Path) -> Option<String> {
    let out = run(
        Command::new("/usr/bin/codesign").arg("-dv").arg(app),
        "asking who signed the app",
    )
    .ok()?;
    parse_team(&String::from_utf8_lossy(&out.stderr))
}

/// An update comes from whoever made the app: notarized only means that Apple knows some developer.
/// One without a team is left to macOS's verdict, which asks the user.
pub fn same_maker(old: Option<&str>, new: Option<&str>) -> Result<(), String> {
    match (old, new) {
        (Some(old), Some(new)) if old != new => Err(format!(
            "this update is signed by another developer ({new}) than the app you have ({old}): not installed"
        )),
        _ => Ok(()),
    }
}

/// A release downloaded, checked against its checksum and unpacked, waiting to be put in
/// place.
#[derive(Clone, Debug)]
pub struct Staged {
    pub repo: String,
    pub tag: String,
    pub app: PathBuf,
    work: PathBuf,
    pub assessment: Assessment,
}

impl Staged {
    /// macOS runs it as it is; otherwise the user is asked before it is allowed.
    pub fn notarized(&self) -> bool {
        matches!(self.assessment, Assessment::Accepted(_))
    }

    pub fn discard(self) {
        let _ = std::fs::remove_dir_all(&self.work);
    }
}

/// Downloads the newest release of `repo` for this Mac (a pre-release only when `installed`
/// is one), checks it against the release's SHA256SUMS and unpacks it in `work`, marked as a
/// download. Takes as long as the network: call it on a thread of its own.
pub fn stage(
    repo: &str,
    binary: &str,
    installed: Option<&str>,
    work: &Path,
) -> Result<Staged, String> {
    let pre = installed
        .and_then(parse_version)
        .is_some_and(|v| v.is_pre());
    let releases = external::releases(repo, pre)?;
    let release = releases
        .iter()
        .filter(|r| pre || !r.prerelease)
        .filter_map(|r| Some((parse_version(&r.tag)?, r)))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, r)| r)
        .or_else(|| releases.first())
        .ok_or("this repository has no release")?;
    let tag = release.tag.clone();
    // The suite's own archives first: `<binary>-<version>-darwin-<arch>.tar.gz`.
    let prefix = format!("{}-", binary.to_lowercase());
    let ours: Vec<&(String, String)> = release
        .assets
        .iter()
        .filter(|(name, _)| name.to_lowercase().starts_with(&prefix))
        .collect();
    let candidates = if ours.is_empty() {
        release.assets.iter().collect()
    } else {
        ours
    };
    let names: Vec<String> = candidates.iter().map(|(n, _)| n.clone()).collect();
    let (file, url) = external::pick_asset(&names, cfg!(target_arch = "aarch64"))
        .map(|i| candidates[i].clone())
        .ok_or_else(|| format!("release {tag} of {repo} has no download for this Mac"))?;
    if !file.ends_with(".tar.gz") && !file.ends_with(".tgz") {
        return Err(format!(
            "{file} is not a .tar.gz, as the suite's releases are"
        ));
    }
    let sums_url = release
        .assets
        .iter()
        .find(|(name, _)| name == "SHA256SUMS")
        .map(|(_, url)| url.clone())
        .ok_or_else(|| format!("release {tag} of {repo} has no SHA256SUMS: not installed"))?;

    let _ = std::fs::remove_dir_all(work);
    std::fs::create_dir_all(work).map_err(|e| e.to_string())?;
    let result = (|| {
        let archive = work.join("download.tar.gz");
        let sums = work.join("SHA256SUMS");
        external::download(&sums_url, &sums)?;
        let expected = expected_sum(&std::fs::read_to_string(&sums).unwrap_or_default(), &file)
            .ok_or_else(|| format!("SHA256SUMS does not list {file}: not installed"))?;
        external::download(&url, &archive)?;
        let actual = sha256(&archive)?;
        if actual != expected {
            return Err(format!(
                "{file} does not match its checksum in SHA256SUMS: not installed"
            ));
        }
        let out = work.join("out");
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        checked(
            Command::new("/usr/bin/tar")
                .arg("-xzf")
                .arg(&archive)
                .arg("-C")
                .arg(&out),
            "unpacking",
        )?;
        let app = external::find_app(&out, 2).ok_or("the download holds no .app")?;
        binary_of(&app, Some(binary)).ok_or("the app holds no program")?;
        quarantine(&app)?;
        let assessment = assess(&app);
        Ok(Staged {
            repo: repo.to_string(),
            tag: tag.clone(),
            app,
            work: work.to_path_buf(),
            assessment,
        })
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(work);
    }
    result
}

/// Where a module's download is unpacked before it is put in place.
pub fn work_dir(base: &Path, repo: &str) -> PathBuf {
    folder(base, repo).with_extension("download")
}

/// Puts a staged module in place, replacing the release that was there. `allow`: the user
/// agreed to run an app macOS does not accept, so its quarantine is cleared.
pub fn install(base: &Path, staged: Staged, allow: bool) -> Result<Installed, String> {
    let result = (|| {
        if !staged.notarized() && !allow {
            return Err("not allowed".to_string());
        }
        if let Some(old) = load(base, &staged.repo) {
            same_maker(team(&old.app).as_deref(), team(&staged.app).as_deref())?;
        }
        if !staged.notarized() {
            unquarantine(&staged.app)?;
        }
        let home = folder(base, &staged.repo);
        let new = home.with_extension("new");
        let old = home.with_extension("old");
        let _ = std::fs::remove_dir_all(&new);
        let _ = std::fs::remove_dir_all(&old);
        std::fs::create_dir_all(&new).map_err(|e| e.to_string())?;
        let bundle = staged.app.file_name().ok_or("the app has no name")?;
        std::fs::rename(&staged.app, new.join(bundle)).map_err(|e| e.to_string())?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        std::fs::write(
            new.join("info"),
            format_info(&staged.repo, &staged.tag, now),
        )
        .map_err(|e| e.to_string())?;
        if home.exists() {
            std::fs::rename(&home, &old).map_err(|e| e.to_string())?;
        }
        if let Err(e) = std::fs::rename(&new, &home) {
            let _ = std::fs::rename(&old, &home);
            return Err(e.to_string());
        }
        // A module running from the old folder keeps its open files until it is restarted.
        let _ = std::fs::remove_dir_all(&old);
        load(base, &staged.repo).ok_or_else(|| "the module did not arrive".to_string())
    })();
    let _ = std::fs::remove_dir_all(&staged.work);
    result
}

/// The bundle Patina runs from, when it runs from one: `X.app/Contents/MacOS/patina`.
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    (macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && app.extension()? == "app")
        .then(|| app.to_path_buf())
}

/// Where the bundle that was replaced waits until the new one has started.
pub fn previous_of(bundle: &Path) -> PathBuf {
    let name = bundle.file_name().unwrap_or_default().to_string_lossy();
    bundle.with_file_name(format!(".{name}.previous"))
}

/// Where Patina's own update is unpacked: next to the bundle, so that the swap is a rename.
pub fn update_dir(bundle: &Path) -> PathBuf {
    let name = bundle.file_name().unwrap_or_default().to_string_lossy();
    bundle.with_file_name(format!(".{name}.update"))
}

/// Replaces the bundle by the new one, keeping the old one next to it. On any failure the old
/// one is back where it was.
pub fn swap_bundle(bundle: &Path, new: &Path) -> Result<(), String> {
    if !new.join("Contents").is_dir() {
        return Err("the new Patina is not an app".to_string());
    }
    let previous = previous_of(bundle);
    let _ = std::fs::remove_dir_all(&previous);
    std::fs::rename(bundle, &previous).map_err(|e| format!("moving Patina aside: {e}"))?;
    if let Err(e) = std::fs::rename(new, bundle) {
        let _ = std::fs::rename(&previous, bundle);
        return Err(format!("putting the new Patina in place: {e}"));
    }
    Ok(())
}

/// The new Patina has started: the one it replaced is no longer needed.
pub fn forget_previous(bundle: &Path) {
    let _ = std::fs::remove_dir_all(previous_of(bundle));
}

/// The new Patina did not start: the one it replaced goes back.
pub fn roll_back(bundle: &Path) -> Result<(), String> {
    let previous = previous_of(bundle);
    if !previous.is_dir() {
        return Err("there is no previous Patina to go back to".to_string());
    }
    let failed = bundle.with_file_name(format!(
        ".{}.failed",
        bundle.file_name().unwrap_or_default().to_string_lossy()
    ));
    let _ = std::fs::remove_dir_all(&failed);
    std::fs::rename(bundle, &failed).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&previous, bundle) {
        let _ = std::fs::rename(&failed, bundle);
        return Err(e.to_string());
    }
    let _ = std::fs::remove_dir_all(&failed);
    Ok(())
}

/// What a Patina that macOS runs from a temporary copy says when asked to update itself.
pub const TRANSLOCATED: &str = "macOS runs this Patina from a temporary copy, so it cannot \
update itself. Quit Patina, drag Patina.app out of Applications and back in the Finder, and \
start it again.";

/// macOS runs a downloaded app that was never moved in the Finder from a random read-only copy
/// (App Translocation): Patina can neither replace that copy nor find the bundle it replaced.
pub fn translocated(bundle: &Path) -> bool {
    bundle
        .components()
        .any(|c| c.as_os_str() == "AppTranslocation")
}

/// Puts a staged Patina in place of the running bundle.
pub fn install_patina(bundle: &Path, staged: Staged, allow: bool) -> Result<(), String> {
    let result = (|| {
        if translocated(bundle) {
            return Err(TRANSLOCATED.to_string());
        }
        if !staged.notarized() && !allow {
            return Err("not allowed".to_string());
        }
        same_maker(team(bundle).as_deref(), team(&staged.app).as_deref())?;
        // Unlike a module, which Patina starts itself, Patina is started by `open`, and macOS
        // runs a quarantined app from a temporary copy: the new Patina would never forget the
        // one it replaced, nor update again. The checksum and macOS's verdict were checked.
        unquarantine(&staged.app)?;
        swap_bundle(bundle, &staged.app)
    })();
    let _ = std::fs::remove_dir_all(&staged.work);
    result
}

/// Starts the new Patina and waits until it has started (it forgets the previous bundle
/// then); if it has not after a while, the previous one goes back. On a thread of its own.
pub fn relaunch(bundle: &Path) -> Result<(), String> {
    // macOS refuses to open an app that asks for a newer macOS than this one.
    if let Err(e) = checked(
        Command::new("/usr/bin/open").arg("-n").arg(bundle),
        "starting the new Patina",
    ) {
        roll_back(bundle)?;
        return Err(format!("{e}; the one you had is back in place"));
    }
    let previous = previous_of(bundle);
    for _ in 0..150 {
        if !previous.exists() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    roll_back(bundle)?;
    Err("the new Patina did not start; the one you had is back in place".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("patina-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn an_update_is_signed_by_the_same_developer() {
        let said = "Executable=/A.app/Contents/MacOS/a\nIdentifier=a\nTeamIdentifier=ABCDE12345\nSealed Resources=none\n";
        assert_eq!(parse_team(said).as_deref(), Some("ABCDE12345"));
        assert_eq!(
            parse_team("Signature=adhoc\nTeamIdentifier=not set\n"),
            None
        );
        assert_eq!(parse_team("a: code object is not signed at all\n"), None);
        assert!(same_maker(Some("A"), Some("A")).is_ok());
        assert!(
            same_maker(Some("A"), Some("B"))
                .unwrap_err()
                .contains("another developer")
        );
        assert!(same_maker(None, Some("B")).is_ok() && same_maker(Some("A"), None).is_ok());
    }

    #[test]
    fn a_patina_macos_will_not_open_is_rolled_back() {
        let dir = scratch("refused");
        let (bundle, new) = (dir.join("Patina.app"), dir.join("new/Patina.app"));
        std::fs::create_dir_all(bundle.join("Contents")).unwrap();
        std::fs::write(bundle.join("Contents/old"), "").unwrap();
        // Without an Info.plist or a program, `open` has nothing to start.
        std::fs::create_dir_all(new.join("Contents")).unwrap();
        swap_bundle(&bundle, &new).unwrap();
        assert!(relaunch(&bundle).is_err());
        assert!(bundle.join("Contents/old").is_file());
        assert!(!previous_of(&bundle).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn built_versions_come_from_the_lock_file() {
        let lock = r#"version = 4

[[package]]
name = "eframe"
version = "0.38.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00"

[[package]]
name = "patina-hangar"
version = "0.9.1"
dependencies = [
 "eframe",
]

[[package]]
name = "patina-redline"
version = "0.4.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00"

[[package]]
name = "patina-suite"
version = "0.4.1"
"#;
        assert_eq!(
            built_versions(lock),
            [
                ("hangar".to_string(), "0.9.1".to_string()),
                ("redline".to_string(), "0.4.0".to_string())
            ]
        );
        // This Patina's own lock file names every compiled-in app.
        let own = built_versions(include_str!("../Cargo.lock"));
        for app in [
            "redline", "rustdu", "hangar", "ignition", "spare", "relay", "scout", "lookout",
            "seatbelt",
        ] {
            assert!(own.iter().any(|(k, _)| k == app), "{app}");
        }
    }

    #[test]
    fn versions_compare_as_semver() {
        let v = |t| parse_version(t).unwrap();
        assert!(v("v0.2.0") > v("v0.1.9"));
        assert!(v("0.10.0") > v("0.9.0"));
        assert!(v("v1.0.0") > v("v1.0.0-rc.2"));
        assert!(v("v1.0.0-rc.10") > v("v1.0.0-rc.2"));
        assert!(v("v1.0.0-rc.1") > v("v1.0.0-beta"));
        assert!(v("1.0.0-alpha") < v("1.0.0-alpha.1"));
        assert_eq!(v("v1.2.3+build"), v("1.2.3"));
        for bad in ["", "v1", "1.2", "1.2.3.4", "a.b.c", "1.2.3-", "1.2.3-a..b"] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_pre_release_is_only_offered_to_a_pre_release() {
        let tags = ["v0.1.0", "v0.2.0", "v0.3.0-rc.1"];
        assert_eq!(newest_update(tags, "v0.1.0").as_deref(), Some("v0.2.0"));
        assert_eq!(newest_update(tags, "v0.2.0"), None);
        assert_eq!(
            newest_update(tags, "v0.2.1-rc.1").as_deref(),
            Some("v0.3.0-rc.1")
        );
        assert_eq!(newest_update(tags, "v0.3.0"), None);
        assert_eq!(newest_update(["garbage"], "v0.1.0"), None);
    }

    #[test]
    fn the_checksum_of_a_file() {
        let sums = "\
0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  spare-0.1.0-darwin-amd64.tar.gz
FEDCBA9876543210FEDCBA9876543210FEDCBA9876543210FEDCBA9876543210 *spare-0.1.0-darwin-arm64.tar.gz
nothex  other.tar.gz
";
        assert_eq!(
            expected_sum(sums, "spare-0.1.0-darwin-amd64.tar.gz").as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert_eq!(
            expected_sum(sums, "spare-0.1.0-darwin-arm64.tar.gz").as_deref(),
            Some("fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210")
        );
        assert_eq!(expected_sum(sums, "other.tar.gz"), None);
        assert_eq!(expected_sum(sums, "spare"), None);
    }

    #[test]
    fn what_macos_says_of_an_app() {
        assert_eq!(
            parse_spctl(
                true,
                "/Applications/X.app: accepted\nsource=Notarized Developer ID\norigin=Developer ID Application: A (T)\n"
            ),
            Assessment::Accepted("Notarized Developer ID".to_string())
        );
        // Signed ad hoc: rejected, with no source at all.
        assert_eq!(
            parse_spctl(false, "/Applications/Patina.app: rejected\n"),
            Assessment::Rejected("not notarized by Apple".to_string())
        );
        assert_eq!(
            parse_spctl(
                false,
                "/a/X.app: rejected\nsource=Unnotarized Developer ID\n"
            ),
            Assessment::Rejected("Unnotarized Developer ID".to_string())
        );
        // Both are needed for an accept.
        assert!(matches!(
            parse_spctl(false, "/a/X.app: accepted\n"),
            Assessment::Rejected(_)
        ));
        assert!(matches!(
            parse_spctl(true, "something else"),
            Assessment::Rejected(_)
        ));
    }

    #[test]
    fn the_bundled_catalog_is_valid() {
        let known = parse_catalog(BUNDLED_CATALOG).unwrap();
        let names: Vec<&str> = known.iter().map(|k| k.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Redline", "RustDU", "Hangar", "Ignition", "Spare", "Relay", "Contain"
            ]
        );
        let modules: Vec<&str> = known
            .iter()
            .filter(|k| k.module)
            .map(|k| k.name.as_str())
            .collect();
        assert_eq!(
            modules,
            ["Redline", "Ignition", "Spare", "Relay", "Contain"]
        );
        for k in &known {
            if k.name == "Hangar" {
                assert_eq!(k.repo, "7ucardie/hangar");
            } else {
                assert!(k.repo.starts_with("7ucardie/"), "{}", k.repo);
            }
        }
        // Contain needs the Patina that routes its links.
        let contain = contain_entry(&known).unwrap();
        assert_eq!(contain.repo, CONTAIN_REPO);
        assert_eq!(contain.binary, "contain");
        assert_eq!(usable(&contain, "0.4.0", 1), Ok(()));
        assert!(usable(&contain, "0.3.1", 1).is_err());
        // A published catalog from before Contain still finds it in the built-in one.
        let older: Vec<Known> = known.into_iter().filter(|k| k.name != "Contain").collect();
        assert_eq!(contain_entry(&older), Some(contain));
    }

    #[test]
    fn a_catalog_with_mistakes_is_refused() {
        assert!(parse_catalog("{").is_err());
        assert!(parse_catalog(r#"{"modules": 3}"#).is_err());
        let entry = |repo: &str, min: &str| {
            format!(
                r#"{{"modules":[{{"name":"A","repo":"{repo}","binary":"a","description":"d","min_patina":"{min}","protocol":1,"module":true}}]}}"#
            )
        };
        assert!(parse_catalog(&entry("o/a", "0.1.0")).is_ok());
        assert!(parse_catalog(&entry("o/a; rm", "0.1.0")).is_err());
        assert!(parse_catalog(&entry("https://github.com/o/a", "0.1.0")).is_err());
        assert!(parse_catalog(&entry("o/a", "soon")).is_err());
    }

    #[test]
    fn which_catalog_modules_this_patina_runs() {
        let mut known = parse_catalog(BUNDLED_CATALOG).unwrap().remove(4);
        // The bundled catalog asks for the Patina that brought modules.
        assert_eq!(usable(&known, "0.2.0", 1), Ok(()));
        assert!(usable(&known, "0.1.0", 1).unwrap_err().contains("0.2.0"));
        known.min_patina = "0.3.0".to_string();
        assert!(usable(&known, "0.2.0", 1).unwrap_err().contains("0.3.0"));
        known.min_patina = "0.1.0".to_string();
        known.protocol = 2;
        assert!(usable(&known, "0.2.0", 1).unwrap_err().contains("newer"));
        known.protocol = 0;
        assert!(usable(&known, "0.2.0", 1).unwrap_err().contains("update"));
        known.module = false;
        assert!(
            usable(&known, "0.2.0", 1)
                .unwrap_err()
                .contains("not available")
        );
    }

    #[test]
    fn an_installed_module_is_found_and_its_program_too() {
        let base = scratch("modules");
        let home = folder(&base, "o/spare");
        let macos = home.join("Spare.app/Contents/MacOS");
        std::fs::create_dir_all(&macos).unwrap();
        std::fs::write(macos.join("spare"), "").unwrap();
        std::fs::write(home.join("info"), format_info("o/spare", "v0.1.0", 1)).unwrap();
        // A half-finished download next to it is not a module.
        std::fs::create_dir_all(work_dir(&base, "o/other")).unwrap();
        let all = installed(&base);
        assert_eq!(all.len(), 1);
        let m = &all[0];
        assert_eq!(
            (m.name.as_str(), m.tag.as_deref()),
            ("Spare", Some("v0.1.0"))
        );
        assert_eq!(m.binary, macos.join("spare"));
        assert_eq!(m.key, "o/spare");
        let local = local(Some(&format!(
            " {} , /nowhere/X.app",
            home.join("Spare.app").display()
        )));
        assert_eq!(local.len(), 1);
        assert!(local[0].key.starts_with("local:"));
        remove(&base, "o/spare");
        assert!(installed(&base).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_running_bundle_and_where_its_update_goes() {
        let exe = Path::new("/Applications/Patina.app/Contents/MacOS/patina");
        let bundle = bundle_of(exe).unwrap();
        assert_eq!(bundle, Path::new("/Applications/Patina.app"));
        assert_eq!(
            previous_of(&bundle),
            Path::new("/Applications/.Patina.app.previous")
        );
        assert_eq!(
            bundle_of(Path::new("/code/patina/target/release/patina")),
            None
        );
    }

    #[test]
    fn patina_is_swapped_and_never_lost() {
        let dir = scratch("swap");
        let bundle = dir.join("Patina.app");
        let make = |at: &Path, version: &str| {
            std::fs::create_dir_all(at.join("Contents")).unwrap();
            std::fs::write(at.join("Contents/version"), version).unwrap();
        };
        let version = |at: &Path| std::fs::read_to_string(at.join("Contents/version")).unwrap();
        make(&bundle, "old");
        let new = update_dir(&bundle).join("Patina.app");
        make(&new, "new");

        swap_bundle(&bundle, &new).unwrap();
        assert_eq!(version(&bundle), "new");
        assert_eq!(version(&previous_of(&bundle)), "old");
        // The new one did not start: the old one goes back.
        roll_back(&bundle).unwrap();
        assert_eq!(version(&bundle), "old");
        assert!(!previous_of(&bundle).exists());

        // Something that is not an app never replaces it.
        let junk = dir.join("junk");
        std::fs::create_dir_all(&junk).unwrap();
        assert!(swap_bundle(&bundle, &junk).is_err());
        assert_eq!(version(&bundle), "old");
        // Nor does one that is not there.
        assert!(swap_bundle(&bundle, &dir.join("Gone.app")).is_err());
        assert_eq!(version(&bundle), "old");

        make(&new, "new");
        swap_bundle(&bundle, &new).unwrap();
        forget_previous(&bundle);
        assert_eq!(version(&bundle), "new");
        assert!(!previous_of(&bundle).exists());
        assert!(roll_back(&bundle).is_err());
        assert_eq!(version(&bundle), "new");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_translocated_patina_is_recognised() {
        assert!(translocated(Path::new(
            "/private/var/folders/hv/x/T/AppTranslocation/9CC8B1C2-DD80/d/Patina.app"
        )));
        assert!(!translocated(Path::new("/Applications/Patina.app")));
        assert!(!translocated(Path::new(
            "/Users/me/AppTranslocations/Patina.app"
        )));
    }

    #[test]
    fn patina_updates_itself_without_quarantine() {
        let dir = scratch("selfupdate");
        let make = |at: &Path, version: &str| {
            std::fs::create_dir_all(at.join("Contents")).unwrap();
            std::fs::write(at.join("Contents/version"), version).unwrap();
        };
        let version = |at: &Path| std::fs::read_to_string(at.join("Contents/version")).unwrap();
        let quarantined = |at: &Path| {
            Command::new("/usr/bin/xattr")
                .args(["-p", "com.apple.quarantine"])
                .arg(at)
                .output()
                .unwrap()
                .status
                .success()
        };
        let staged = |bundle: &Path, assessment: Assessment| {
            let app = update_dir(bundle).join("Patina.app");
            make(&app, "new");
            quarantine(&app).unwrap();
            assert!(quarantined(&app));
            Staged {
                repo: PATINA_REPO.to_string(),
                tag: "v9.9.9".to_string(),
                app,
                work: dir.join("work"),
                assessment,
            }
        };

        // Notarized: in place without its quarantine, so macOS starts it where it is.
        let bundle = dir.join("Patina.app");
        make(&bundle, "old");
        install_patina(
            &bundle,
            staged(&bundle, Assessment::Accepted(String::new())),
            false,
        )
        .unwrap();
        assert_eq!(version(&bundle), "new");
        assert!(!quarantined(&bundle));
        assert_eq!(version(&previous_of(&bundle)), "old");

        // Not notarized: only when the user allowed it.
        let other = dir.join("Other/Patina.app");
        make(&other, "old");
        let rejected = || Assessment::Rejected(String::new());
        assert!(install_patina(&other, staged(&other, rejected()), false).is_err());
        assert_eq!(version(&other), "old");
        install_patina(&other, staged(&other, rejected()), true).unwrap();
        assert_eq!(version(&other), "new");
        assert!(!quarantined(&other));

        // Run from a temporary copy: nothing is touched, and it says what to do.
        let moved = dir.join("AppTranslocation/X/d/Patina.app");
        make(&moved, "old");
        let why = install_patina(
            &moved,
            staged(&moved, Assessment::Accepted(String::new())),
            false,
        )
        .unwrap_err();
        assert_eq!(why, TRANSLOCATED);
        assert_eq!(version(&moved), "old");
        assert!(!previous_of(&moved).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
