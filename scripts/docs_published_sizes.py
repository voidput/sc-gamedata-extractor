#!/usr/bin/env python3
"""Rewrite the published sizes in docs/datasets/README.md from a published build.json.

The "Dataset notes" table lists each dataset's published bytes. They change on every
publish, so they are read from the dumps checkout instead of typed by hand:

    scripts/docs_published_sizes.py            # newest LIVE tag in .publish-repo
    scripts/docs_published_sizes.py --tag 4.10.201.48085
    scripts/docs_published_sizes.py --check    # exit 1 when the table is out of date

`make publish` and `make republish` run it for LIVE. Only the Bytes column, the sentence
above the table and the note's `updated:` date are touched.
"""

from __future__ import annotations

import argparse
import datetime
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
README = ROOT / "docs" / "datasets" / "README.md"
SENTENCE = re.compile(r"^Sizes are published bytes at .*$", re.M)
ROW = re.compile(r"^\| \[(?P<name>game-[\w-]+)\]\((?P=name)\.md\) \| ?(?P<bytes>[\d,]*) ?\|", re.M)
HEADER = "| Note | Bytes | Hook |"


def git(repo: Path, *args: str) -> str:
    return subprocess.run(
        ["git", "-C", str(repo), *args], check=True, capture_output=True, text=True
    ).stdout


def build_of(repo: Path, tag: str) -> dict:
    return json.loads(git(repo, "show", f"{tag}:build.json"))


def newest_tag(repo: Path, channel: str) -> str:
    """Newest build tag (no `-rN` suffix) whose build.json names the channel."""
    for tag in git(repo, "tag", "--sort=-creatordate").split():
        if re.search(r"-r\d+$", tag):
            continue
        try:
            if build_of(repo, tag).get("channel") == channel:
                return tag
        except (subprocess.CalledProcessError, json.JSONDecodeError):
            continue  # tags older than build.json
    sys.exit(f"no {channel} tag with a build.json in {repo}")


def rewrite(text: str, build: dict, tag: str, date: str) -> tuple[str, list[str]]:
    sizes = {
        Path(f["name"]).stem: f["bytes"] for f in build.get("files", []) if "bytes" in f
    }
    start = text.index(HEADER)
    head, table = text[:start], text[start:]
    missing: list[str] = []

    def row(m: re.Match[str]) -> str:
        size = sizes.get(m["name"])
        if size is None:
            missing.append(m["name"])
            return m[0]
        return f"| [{m['name']}]({m['name']}.md) | {size:,} |"

    table = ROW.sub(row, table)
    sentence = (
        f"Sizes are published bytes at `{tag}` revision {build.get('revision', 1)} "
        f"(published {date}), from that revision's `build.json` (which includes the "
        "`_schema` key); written by `scripts/docs_published_sizes.py`, not by hand."
    )
    head, n = SENTENCE.subn(sentence, head)
    if n != 1:
        sys.exit("README.md: the 'Sizes are published bytes at' sentence was not found once")
    return head + table, missing


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--repo", type=Path, default=ROOT / ".publish-repo", help="dumps checkout")
    ap.add_argument("--channel", default="LIVE")
    ap.add_argument("--tag", help="build tag (default: the channel's newest)")
    ap.add_argument("--check", action="store_true", help="change nothing; exit 1 if stale")
    args = ap.parse_args()

    if not (args.repo / ".git").exists():
        sys.exit(f"{args.repo}: no dumps checkout (publish creates it)")
    tag = args.tag or newest_tag(args.repo, args.channel)
    build = build_of(args.repo, tag)
    date = git(args.repo, "log", "-1", "--format=%cs", tag).strip()

    old = README.read_text(encoding="utf-8")
    new, missing = rewrite(old, build, tag, date)
    for name in missing:
        print(f"  {name}: not in {tag} build.json, row left as it was", file=sys.stderr)
    if new == old:
        print(f"docs sizes: up to date with {tag} revision {build.get('revision', 1)}")
        return 0
    if args.check:
        print(f"docs sizes: stale against {tag} revision {build.get('revision', 1)}")
        return 1
    today = datetime.date.today().isoformat()
    new = re.sub(r"\A(---\n.*?^updated: )\S+", rf"\g<1>{today}", new, count=1, flags=re.S | re.M)
    README.write_text(new, encoding="utf-8")
    print(f"docs sizes: {README.relative_to(ROOT)} now at {tag} revision {build.get('revision', 1)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
