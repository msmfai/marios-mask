//! Update check for the desktop builder.
//!
//! On launch the builder reads the site's release feed (`stable.json`, deployed to GitHub Pages
//! beside the web builder) and, when it names a newer stable release, shows a banner whose
//! button opens this platform's download. It never downloads or replaces anything itself.
//! The feed is fetched with the operating system's own `curl` (macOS, Linux and Windows 10
//! 1803+ ship it), so the builder carries no HTTP or TLS library; any failure is silent.

use std::process::Command;

pub const FEED_URL: &str = "https://msmfai.github.io/marios-mask/stable.json";

/// The `stable.json` asset key for the platform this builder was compiled for.
pub const ASSET_KEY: &str = if cfg!(target_os = "windows") {
    "windows"
} else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    "macAppleSilicon"
} else if cfg!(target_os = "macos") {
    "macIntel"
} else {
    "linux"
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub version: String,
    pub url: String,
}

/// `major.minor.patch` of a stable version; anything else (experimental suffixes, garbage) is
/// not comparable and never triggers a banner.
fn semver(value: &str) -> Option<(u64, u64, u64)> {
    let mut parts = value.trim().split('.');
    let parsed = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(parsed)
}

/// The string value of `"key": "..."` in a flat JSON object (the feed has no escapes).
fn string_field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let after_key = &json[json.find(&format!("\"{key}\""))? + key.len() + 2..];
    let after_colon = after_key.trim_start().strip_prefix(':')?.trim_start();
    let value = after_colon.strip_prefix('"')?;
    Some(&value[..value.find('"')?])
}

/// The update the feed offers this platform, if it is newer than `current`.
pub fn newer_release(feed: &str, current: &str, asset_key: &str) -> Option<Update> {
    let version = string_field(feed, "version")?;
    if semver(version)? <= semver(current)? {
        return None;
    }
    let tag = string_field(feed, "tag")?;
    let repository = string_field(feed, "repository")?;
    let assets = &feed[feed.find("\"assets\"")?..];
    let assets = &assets[..assets.find('}')?];
    let asset = string_field(assets, asset_key)?;
    let safe = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_./".contains(&byte))
    };
    if !(safe(tag) && safe(repository) && safe(asset)) || repository.contains("..") {
        return None;
    }
    Some(Update {
        version: version.to_owned(),
        url: format!("https://github.com/{repository}/releases/download/{tag}/{asset}"),
    })
}

#[cfg(target_os = "windows")]
fn quiet(command: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW)
}

#[cfg(not(target_os = "windows"))]
fn quiet(command: &mut Command) -> &mut Command {
    command
}

/// Fetch the feed and return the newer release for this platform, if any. Blocking; run it on a
/// background thread.
pub fn check() -> Option<Update> {
    let output = quiet(Command::new("curl").args([
        "--fail",
        "--silent",
        "--location",
        "--max-time",
        "10",
        FEED_URL,
    ]))
    .output()
    .ok()?;
    if !output.status.success() {
        return None;
    }
    let feed = String::from_utf8(output.stdout).ok()?;
    newer_release(&feed, env!("CARGO_PKG_VERSION"), ASSET_KEY)
}

/// Open `url` in the default browser.
pub fn open(url: &str) {
    let mut command = if cfg!(target_os = "windows") {
        let mut command = Command::new("rundll32");
        command.args(["url.dll,FileProtocolHandler", url]);
        command
    } else if cfg!(target_os = "macos") {
        let mut command = Command::new("open");
        command.arg(url);
        command
    } else {
        let mut command = Command::new("xdg-open");
        command.arg(url);
        command
    };
    let _ = quiet(&mut command).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"{
  "version": "1.1.0",
  "tag": "beta-v1.1.0",
  "repository": "msmfai/marios-mask",
  "assets": {
    "windows": "MariosMaskBuilder-windows-x86_64.zip",
    "macAppleSilicon": "MariosMaskBuilder-macos-apple-silicon.zip",
    "macIntel": "MariosMaskBuilder-macos-intel.zip",
    "linux": "MariosMaskBuilder-linux-x86_64.tar.gz",
    "android": "MariosMaskBuilder-android.apk",
    "web": "MariosMaskBuilder-web.html"
  },
  "channel": "beta"
}"#;

    #[test]
    fn offers_this_platforms_download_when_newer() {
        assert_eq!(
            newer_release(FEED, "1.0.0", "linux"),
            Some(Update {
                version: "1.1.0".into(),
                url: "https://github.com/msmfai/marios-mask/releases/download/beta-v1.1.0/\
                      MariosMaskBuilder-linux-x86_64.tar.gz"
                    .into(),
            })
        );
        assert!(newer_release(FEED, "1.0.9", "macIntel")
            .unwrap()
            .url
            .ends_with("/MariosMaskBuilder-macos-intel.zip"));
    }

    #[test]
    fn stays_quiet_when_current_or_unknown() {
        assert_eq!(newer_release(FEED, "1.1.0", "linux"), None);
        assert_eq!(newer_release(FEED, "2.0.0", "linux"), None);
        assert_eq!(newer_release(FEED, "1.0.0", "solaris"), None);
        assert_eq!(newer_release(FEED, "1.0.0-experimental.1", "linux"), None);
        assert_eq!(newer_release("not json", "1.0.0", "linux"), None);
        let hostile = FEED.replace("msmfai/marios-mask", "evil.example/../x");
        assert_eq!(newer_release(&hostile, "1.0.0", "linux"), None);
    }

    #[test]
    fn this_build_has_a_comparable_version_and_asset() {
        assert!(semver(env!("CARGO_PKG_VERSION")).is_some());
        assert!(string_field(FEED, ASSET_KEY).is_some());
    }
}
