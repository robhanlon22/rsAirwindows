//! Build a source release without touching the checkout or its Git index.
//! Native build jobs opt into stamping their disposable checkout in place.
use std::env;
use std::fs;
use std::io::{self, Error};
use std::path::Path;
use std::process::Command;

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

fn stamp(root: &Path, number: u16) -> io::Result<()> {
    let manifest = root.join("Cargo.toml");
    let lock = root.join("Cargo.lock");
    let guide = root.join("INSTALL.txt");
    let cargo = fs::read_to_string(&manifest)?;
    let packages = fs::read_to_string(&lock)?;
    let instructions = fs::read_to_string(&guide)?;
    let marker = "version = \"0.0.0\"";
    let replacement = format!("version = \"{number}.0.0\"");
    if cargo.matches(marker).count() != 1 || instructions.lines().next() != Some("rsAirwindows 0") {
        return Err(Error::other("expected an unstamped rsAirwindows checkout"));
    }

    // Cargo records a source for registry and Git dependencies. Leave those
    // packages byte-for-byte intact, including any with version 0.0.0.
    let mut parts = packages.split("[[package]]");
    let mut updated = String::from(parts.next().unwrap_or_default());
    for package in parts {
        updated.push_str("[[package]]");
        if package.contains("\nsource = ") {
            updated.push_str(package);
        } else if package.contains(marker) {
            updated.push_str(&package.replacen(marker, &replacement, 1));
        } else {
            return Err(Error::other(
                "local package does not use the workspace version",
            ));
        }
    }
    let heading = format!("rsAirwindows {number}");
    let mut guide_text = format!("{heading}\n{}\n", "=".repeat(heading.len()));
    guide_text.extend(instructions.split_inclusive('\n').skip(2));
    fs::write(manifest, cargo.replace(marker, &replacement))?;
    fs::write(lock, updated)?;
    fs::write(guide, guide_text)
}

fn prepare_archive(dir: &Path, sha: &str, number: u16) -> io::Result<String> {
    let name = format!("rsAirwindows-{number}");
    let source = dir.join(&name);
    let archive = format!("{name}.tar.gz");
    fs::create_dir(&source)?;
    super::run(
        Command::new("git")
            .args(["archive", sha, "-o"])
            .arg(dir.join("source.tar")),
    )?;
    super::run(
        Command::new("tar")
            .current_dir(dir)
            .args(["-xf", "source.tar", "-C", &name]),
    )?;
    stamp(&source, number)?;
    super::run(
        Command::new("tar")
            .current_dir(dir)
            .args(["-czf", &archive, &name]),
    )?;
    let check = dir.join("check");
    fs::create_dir(&check)?;
    super::run(
        Command::new("tar")
            .current_dir(dir)
            .args(["-xzf", &archive, "-C", "check"]),
    )?;
    super::run(
        Command::new(env!("CARGO"))
            .current_dir(check.join(&name))
            .args(["metadata", "--locked", "--format-version", "1"])
            .stdout(std::process::Stdio::null()),
    )?;
    Ok(archive)
}

pub(super) fn run(in_place: bool, publish: bool) -> io::Result<()> {
    if git(&["rev-parse", "--is-shallow-repository"])? != "false" {
        return Err(Error::other("release numbering requires full Git history"));
    }
    let sha = git(&["rev-parse", "HEAD"])?;
    let number = git(&["rev-list", "--first-parent", "--count", &sha])?
        .parse::<u16>()
        .map_err(|_| Error::other("release number exceeds the AU version field"))?;
    if in_place {
        stamp(Path::new("."), number)?;
        println!("Stamped checkout for release {number}");
        return Ok(());
    }

    let staging = tempfile::tempdir()?;
    let dir = staging.path();
    let archive = prepare_archive(dir, &sha, number)?;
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
    if !publish {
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
    publish_release(number, &sha, tagged, latest, |args| {
        output(
            Command::new("gh")
                .current_dir(dir)
                .env("GH_REPO", &repo)
                .args(args),
        )
    })
}

fn publish_release(
    number: u16,
    sha: &str,
    tagged: bool,
    latest: bool,
    mut gh: impl FnMut(&[&str]) -> io::Result<String>,
) -> io::Result<()> {
    let tag = format!("v{number}");
    let title = format!("rsAirwindows {number}");
    let archive = format!("rsAirwindows-{number}.tar.gz");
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
        stamp(root, 668)?;
        assert!(stamp(root, 669).is_err());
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
    fn interrupted_publication_resumes_the_untagged_draft() {
        for failed_step in ["upload", "edit"] {
            let mut draft = false;
            let mut calls = Vec::new();
            for retry in [false, true] {
                let result = publish_release(668, "abc", false, false, |args| {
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
                            assert!(args.contains(&"abc"));
                            draft = true;
                        }
                        "upload" => {
                            assert!(draft);
                            assert!(args.contains(&"rsAirwindows-668.tar.gz"));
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
            let result = publish_release(668, "abc", true, true, |args| {
                assert_eq!(args[0], "api");
                Ok(row.to_owned())
            });
            assert_eq!(result.is_ok(), ok);
        }
        assert!(
            publish_release(668, "abc", false, true, |args| {
                assert_eq!(args[0], "api");
                Err(Error::other("failed lookup"))
            })
            .is_err()
        );
    }
}
