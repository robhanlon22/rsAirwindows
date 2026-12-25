//! Build a source release without touching the checkout or its Git index.
//! Native build jobs opt into stamping their disposable checkout in place.
//! Each caller supplies its own product name and runs in its workspace root.
//! The release number always comes from that repository's first-parent history.
#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::io::{self, Error};
use std::path::Path;
use std::process::Command;

fn run(command: &mut Command) -> io::Result<()> {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::other(format!("{command:?} failed ({status})")))
    }
}

fn output(command: &mut Command) -> io::Result<String> {
    let result = command.output()?;
    if !result.status.success() {
        return Err(Error::other(format!(
            "{command:?} failed: {}",
            String::from_utf8_lossy(&result.stderr)
        )));
    }
    Ok(String::from_utf8(result.stdout)
        .map_err(Error::other)?
        .trim_end()
        .to_owned())
}

fn git(args: &[&str]) -> io::Result<String> {
    output(Command::new("git").args(args))
}

fn stamp(root: &Path, product: &str, number: u16) -> io::Result<()> {
    let manifest = root.join("Cargo.toml");
    let lock = root.join("Cargo.lock");
    let guide = root.join("INSTALL.txt");
    let mut cargo = fs::read_to_string(&manifest)?;
    let packages = fs::read_to_string(&lock)?;
    let instructions = fs::read_to_string(&guide)?;
    let marker = "version = \"0.0.0\"";
    let replacement = format!("version = \"{number}.0.0\"");
    let header = format!("{product} 0");
    let mut lines = instructions.lines();
    if cargo.lines().filter(|line| *line == marker).count() != 1
        || lines.next() != Some(header.as_str())
        || !lines.next().is_some_and(|s| s.bytes().all(|b| b == b'='))
    {
        return Err(Error::other(format!(
            "expected an unstamped {product} checkout"
        )));
    }

    // Cargo records a source for registry and Git dependencies. Leave those
    // packages byte-for-byte intact, including any with version 0.0.0.
    let mut parts = packages.split("[[package]]");
    let mut updated = String::from(parts.next().unwrap_or_default());
    for package in parts {
        updated.push_str("[[package]]");
        if package.contains("\nsource = ") {
            updated.push_str(package);
        } else if package.lines().any(|line| line == marker) {
            updated.push_str(&package.replacen(marker, &replacement, 1));
        } else {
            return Err(Error::other(
                "local package does not use the workspace version",
            ));
        }
    }
    let heading = format!("{product} {number}");
    let mut guide_text = format!("{heading}\n{}\n", "=".repeat(heading.len()));
    guide_text.extend(instructions.split_inclusive('\n').skip(2));
    // A dependency constraint can also mention 0.0.0. Only replace the
    // validated workspace line and preserve CRLF in the checkout.
    let start: usize = cargo
        .split_inclusive('\n')
        .take_while(|line| line.trim_end_matches(['\r', '\n']) != marker)
        .map(str::len)
        .sum();
    cargo.replace_range(start..start + marker.len(), &replacement);
    fs::write(manifest, cargo)?;
    fs::write(lock, updated)?;
    fs::write(guide, guide_text)
}

fn prepare_archive(dir: &Path, product: &str, sha: &str, number: u16) -> io::Result<String> {
    let name = format!("{product}-{number}");
    let source = dir.join(&name);
    let archive = format!("{name}.tar.gz");
    fs::create_dir(&source)?;
    run(Command::new("git")
        .args(["archive", sha, "-o"])
        .arg(dir.join("source.tar")))?;
    run(Command::new("tar")
        .current_dir(dir)
        .args(["-xf", "source.tar", "-C", &name]))?;
    stamp(&source, product, number)?;
    run(Command::new("tar")
        .current_dir(dir)
        .args(["-czf", &archive, &name]))?;
    let check = dir.join("check");
    fs::create_dir(&check)?;
    run(Command::new("tar")
        .current_dir(dir)
        .args(["-xzf", &archive, "-C", "check"]))?;
    run(Command::new(env!("CARGO"))
        .current_dir(check.join(&name))
        .args(["metadata", "--locked", "--format-version", "1"])
        .stdout(std::process::Stdio::null()))?;
    Ok(archive)
}

/// One mutually exclusive action for the caller's source release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Release {
    /// Prepare the source archive and check its dependency lock without publishing.
    Rehearse,
    /// Rewrite the current disposable checkout for a native build.
    Stamp,
    /// Rehearse and publish from the tested push to main.
    Publish,
}

impl Release {
    /// Parse arguments following the release subcommand.
    ///
    /// # Errors
    /// Unknown or conflicting options are rejected before touching the checkout.
    pub fn parse(args: &[String]) -> io::Result<Self> {
        match args {
            [] => Ok(Self::Rehearse),
            [flag] if flag == "--stamp" => Ok(Self::Stamp),
            [flag] if flag == "--publish" => Ok(Self::Publish),
            _ => Err(Error::new(
                io::ErrorKind::InvalidInput,
                "usage: cargo xtask release [--stamp|--publish]",
            )),
        }
    }

    /// Release the current workspace using its Git history and install heading.
    ///
    /// # Errors
    /// Fails for a shallow checkout, invalid product, version overflow, unexpected
    /// release state, I/O failure or failed Git, tar, Cargo or GitHub command.
    pub fn run(self, product: &str) -> io::Result<()> {
        if !product.starts_with(|c: char| c.is_ascii_alphanumeric())
            || !product
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return Err(Error::new(
                io::ErrorKind::InvalidInput,
                "invalid release product",
            ));
        }
        if git(&["rev-parse", "--is-shallow-repository"])? != "false" {
            return Err(Error::other("release numbering requires full Git history"));
        }
        let sha = git(&["rev-parse", "HEAD"])?;
        let number = git(&["rev-list", "--first-parent", "--count", &sha])?
            .parse::<u16>()
            .map_err(|_| Error::other("release number exceeds the AU version field"))?;
        if self == Self::Stamp {
            stamp(Path::new("."), product, number)?;
            println!("Stamped checkout for release {number}");
            return Ok(());
        }

        let staging = tempfile::tempdir()?;
        let dir = staging.path();
        let archive = prepare_archive(dir, product, &sha, number)?;
        let before = env::var("BEFORE").unwrap_or_else(|_| format!("{sha}^"));
        let changes = git(&[
            "log",
            "--first-parent",
            "--format=- %s (%h)%n%w(0,2,2)%b",
            &format!("{before}..{sha}"),
        ])?;
        let notes = format!(
            "Build from `{archive}` for version {number}. GitHub’s default source archives contain the unstamped checkout.\n\n{changes}\n"
        );
        println!("{notes}");
        if self == Self::Rehearse {
            return Ok(());
        }
        if env::var("GITHUB_EVENT_NAME").as_deref() != Ok("push")
            || env::var("GITHUB_REF").as_deref() != Ok("refs/heads/main")
            || env::var("GITHUB_SHA").as_deref() != Ok(sha.as_str())
        {
            return Err(Error::other("publication requires the tested main push"));
        }
        fs::write(dir.join("notes.md"), notes)?;
        let repo = env::var("GITHUB_REPOSITORY").map_err(Error::other)?;
        let tags = git(&["tag", "--list", "v[0-9]*"])?;
        let tag = format!("v{number}");
        let tagged = tags.lines().any(|item| item == tag);
        if tagged && git(&["rev-parse", &format!("refs/tags/{tag}^{{commit}}")])? != sha {
            return Err(Error::other(format!(
                "{tag} already points to another commit"
            )));
        }
        let latest = !tags
            .lines()
            .filter_map(|s| s.strip_prefix('v')?.parse::<u16>().ok())
            .any(|n| n > number);
        publish_release(product, number, &sha, tagged, latest, |args| {
            output(
                Command::new("gh")
                    .current_dir(dir)
                    .env("GH_REPO", &repo)
                    .args(args),
            )
        })
    }
}

fn publish_release(
    product: &str,
    number: u16,
    sha: &str,
    tagged: bool,
    latest: bool,
    mut gh: impl FnMut(&[&str]) -> io::Result<String>,
) -> io::Result<()> {
    let tag = format!("v{number}");
    let title = format!("{product} {number}");
    let archive = format!("{product}-{number}.tar.gz");
    // Drafts need not have a Git tag. List releases with the authenticated
    // repository token and distinguish an empty match from an API failure.
    let query =
        format!(r#".[] | select(.tag_name == "{tag}") | [.draft, .target_commitish] | @tsv"#);
    let existing = gh(&[
        "api",
        "--paginate",
        "repos/{owner}/{repo}/releases?per_page=100",
        "--jq",
        &query,
    ])?;
    let existing = existing.trim();
    if existing.lines().count() > 1 {
        return Err(Error::other(format!("multiple releases for {tag}")));
    }
    match existing {
        "" => {
            gh(&[
                "release",
                "create",
                &tag,
                "--draft",
                "--target",
                sha,
                "--title",
                &title,
                "--notes-file",
                "notes.md",
            ])?;
        }
        row if row == format!("true\t{sha}") => {}
        row if tagged && row.starts_with("false\t") => {
            println!("{tag} already published");
            return Ok(());
        }
        _ => {
            return Err(Error::other(format!("unexpected release target for {tag}")));
        }
    }
    // Upload can fail after creation, and publication can fail after upload.
    // Replace only the expected asset on the matching unpublished draft.
    gh(&["release", "upload", &tag, &archive, "--clobber"])?;
    gh(&[
        "release",
        "edit",
        &tag,
        "--draft=false",
        &format!("--latest={latest}"),
    ])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamp_preserves_external_packages_and_rejects_a_second_stamp() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let manifest = "[workspace.package]\nversion = \"0.0.0\"\n";
        let local = "[[package]]\nname = \"local\"\nversion = \"0.0.0\"\n";
        let external =
            "[[package]]\nname = \"other\"\nversion = \"0.0.0\"\nsource = \"registry+example\"\n";
        fs::write(root.join("Cargo.toml"), manifest)?;
        fs::write(root.join("Cargo.lock"), format!("{local}{external}"))?;
        fs::write(
            root.join("INSTALL.txt"),
            "rsAirwindows 0\n==============\n\nInstall\n",
        )?;
        stamp(root, "rsAirwindows", 668)?;
        assert!(stamp(root, "rsAirwindows", 669).is_err());
        assert_eq!(
            fs::read_to_string(root.join("Cargo.toml"))?,
            manifest.replace("0.0.0", "668.0.0")
        );
        assert_eq!(
            fs::read_to_string(root.join("Cargo.lock"))?,
            format!("{}{external}", local.replace("0.0.0", "668.0.0"))
        );
        assert_eq!(
            fs::read_to_string(root.join("INSTALL.txt"))?,
            "rsAirwindows 668\n================\n\nInstall\n"
        );
        Ok(())
    }

    #[test]
    fn commands_are_mutually_exclusive_and_reject_paths() -> io::Result<()> {
        assert_eq!(Release::parse(&[])?, Release::Rehearse);
        assert_eq!(Release::parse(&["--stamp".into()])?, Release::Stamp);
        assert_eq!(Release::parse(&["--publish".into()])?, Release::Publish);
        assert!(Release::parse(&["--publish".into(), "--stamp".into()]).is_err());
        assert!(Release::parse(&["--unknown".into()]).is_err());
        for name in ["", "../elsewhere", "/absolute", "-C"] {
            assert!(Release::Rehearse.run(name).is_err());
        }
        Ok(())
    }

    #[test]
    fn caller_version_is_independent_of_git_dependencies() -> io::Result<()> {
        for name in ["rsMeter", "rsAirwindowsConsolidated"] {
            let dir = tempfile::tempdir()?;
            let root = dir.path();
            let cargo = "[workspace.package]\nversion = \"0.0.0\"\n[workspace.dependencies]\nother = { version = \"0.0.0\" }\n";
            let external = "[[package]]\nname = \"airwindows-build\"\nversion = \"0.0.0\"\nsource = \"git+https://example.org/repo#abc\"\n";
            let lock = format!("{external}[[package]]\nname = \"local\"\nversion = \"0.0.0\"\n");
            fs::write(root.join("Cargo.toml"), cargo)?;
            fs::write(root.join("Cargo.lock"), &lock)?;
            fs::write(root.join("INSTALL.txt"), format!("{name} 0\n\nInstall\n"))?;
            assert!(stamp(root, "rsAirwindows", 1).is_err());
            assert_eq!(fs::read_to_string(root.join("Cargo.lock"))?, lock);
            stamp(root, name, 23)?;
            assert_eq!(
                fs::read_to_string(root.join("Cargo.toml"))?,
                cargo.replacen("0.0.0", "23.0.0", 1)
            );
            assert_eq!(
                fs::read_to_string(root.join("Cargo.lock"))?,
                format!("{external}[[package]]\nname = \"local\"\nversion = \"23.0.0\"\n")
            );
            let heading = format!("{name} 23");
            assert_eq!(
                fs::read_to_string(root.join("INSTALL.txt"))?,
                format!("{heading}\n{}\nInstall\n", "=".repeat(heading.len()))
            );
        }
        Ok(())
    }

    #[test]
    fn interrupted_publication_resumes_the_untagged_draft() {
        for failed_step in ["upload", "edit"] {
            let mut draft = false;
            let mut calls = Vec::new();
            for retry in [false, true] {
                let result = publish_release("rsMeter", 668, "abc", false, false, |args| {
                    if args[0] == "api" {
                        assert!(args.contains(&"--paginate"));
                        return Ok(if draft { "true\tabc" } else { "" }.to_owned());
                    }
                    assert_eq!(args[2], "v668");
                    calls.push(args[1].to_owned());
                    if !retry && args[1] == failed_step {
                        return Err(Error::other("interrupted"));
                    }
                    match args[1] {
                        "create" => {
                            assert!(!draft);
                            assert!(args.contains(&"--draft"));
                            assert!(args.contains(&"rsMeter 668"));
                            assert!(args.contains(&"abc"));
                            draft = true;
                        }
                        "upload" => {
                            assert!(draft);
                            assert!(args.contains(&"rsMeter-668.tar.gz"));
                            assert!(args.contains(&"--clobber"));
                        }
                        "edit" => {
                            assert!(draft);
                            assert!(args.contains(&"--draft=false"));
                            assert!(args.contains(&"--latest=false"));
                        }
                        _ => panic!("unexpected arguments {args:?}"),
                    }
                    Ok(String::new())
                });
                assert_eq!(result.is_ok(), retry);
            }
            assert_eq!(calls.iter().filter(|s| *s == "create").count(), 1);
            assert!(calls.ends_with(&["upload".to_owned(), "edit".to_owned()]));
        }
    }

    #[test]
    fn never_modify_published_mismatched_or_ambiguous_releases() {
        for (row, ok) in [
            ("false\tabc", true),
            ("true\tother", false),
            ("true\tabc\ntrue\tabc", false),
        ] {
            let result = publish_release("rsMeter", 668, "abc", true, true, |args| {
                assert_eq!(args[0], "api");
                Ok(row.to_owned())
            });
            assert_eq!(result.is_ok(), ok);
        }
        assert!(
            publish_release("rsMeter", 668, "abc", false, true, |args| {
                assert_eq!(args[0], "api");
                Err(Error::other("failed lookup"))
            })
            .is_err()
        );
    }
}
