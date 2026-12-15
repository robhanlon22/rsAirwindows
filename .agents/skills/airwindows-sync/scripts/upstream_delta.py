"""Compare two local Airwindows commits without checking out or executing either."""

import argparse
import subprocess
import sys

TREES = ("LinuxVST/src", "MacAU", "MacSignedAU")
# Match the parent links on the Rust descriptors. Only parents have upstream trees.
VARIANTS = {
    "ClipOnly3": "rsClipOnly3Mod",
    "Mackity": "rsMadoggy",
    "Slew4": "rsSlew4Mod",
}


def git(*args):
    return subprocess.check_output(["git", *args], text=True)


def snapshot(ref):
    commit = git("rev-parse", "--verify", "--end-of-options", ref + "^{commit}").strip()
    effects = {}
    for tree in TREES:
        entries = git("ls-tree", "-d", "-z", f"{commit}:plugins/{tree}")
        for entry in entries.split("\0"):
            if entry:
                metadata, name = entry.split("\t", 1)
                effects.setdefault(name, {})[tree] = metadata.split()[2]
    return commit, effects


def source(trees):
    # Match validation/src/reference.rs. MacSignedAU is an inventory cross-check.
    if "LinuxVST/src" in trees:
        return "VST"
    if "MacAU" in trees:
        return "AU"
    return "signed only" if trees else "absent"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", help="last fully ported upstream revision")
    parser.add_argument("candidate", help="upstream revision to inspect")
    args = parser.parse_args()
    before, old = snapshot(args.base)
    after, new = snapshot(args.candidate)
    print(f"{before} -> {after}")
    manual_sources = git(
        "diff", "--name-only", "--no-renames", before, after, "--", "Airwindopedia.txt", "what.txt"
    ).splitlines()
    report_changes(old, new, manual_sources)


def manual_action(prior, current):
    if not prior:
        return "Add page if ported"
    if not current:
        return "Check retained port"
    return "Review page"


def report_changes(old, new, manual_sources=()):
    for tree in TREES:
        old_count = sum(tree in item for item in old.values())
        new_count = sum(tree in item for item in new.values())
        print(f"{tree}: {old_count} -> {new_count}")

    for name, trees in sorted(new.items()):
        missing = [tree for tree in ("MacAU", "MacSignedAU") if tree not in trees]
        if missing:
            print(f"Check {name}: missing from {', '.join(missing)}")

    if manual_sources:
        print("Manual sources changed: " + ", ".join(manual_sources))

    print("Effect\tReference source\tChanged trees\tFork review\tManual")
    for name in sorted(old.keys() | new.keys()):
        prior, current = old.get(name, {}), new.get(name, {})
        changed = [tree for tree in TREES if prior.get(tree) != current.get(tree)]
        if changed:
            review = f"Review {VARIANTS[name]}" if name in VARIANTS else "-"
            transition = f"{source(prior)} -> {source(current)}"
            action = manual_action(prior, current)
            print(name, transition, ", ".join(changed), review, action, sep="\t")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
