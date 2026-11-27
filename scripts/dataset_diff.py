"""Check that a reparse only added to the datasets: nothing a consumer reads changed.

    cp -r data /tmp/data-before          # before the change
    make live                            # after it
    uv run python scripts/dataset_diff.py /tmp/data-before data

For every game-*.json in both directories it walks the old file and reports each key that
is missing from the new one, each value that differs, each row that is gone and each list
whose row order changed. Lists of rows that carry `recordName` are matched by it, other
lists by position. New keys, new rows, new files and values appended to a list of plain
values (`_assumptions`) are fine. `_extracted`
and `summary` are skipped (they change on every parse). It also lists paths that hold a
JSON null in the new file and did not in the old one (a field that should have been left
out). Exit status 1 when anything existing changed.

Standard library only.
"""
from __future__ import annotations

import json
import os
import sys
from collections import Counter

SKIP_TOP = {"_extracted", "summary"}


def by_record(rows):
    if rows and all(isinstance(r, dict) and "recordName" in r for r in rows):
        index = {}
        for r in rows:
            index.setdefault(r["recordName"], r)
        if len(index) == len(rows):
            return index
    return None


def compare(old, new, path, out):
    if isinstance(old, dict) and isinstance(new, dict):
        for key, value in old.items():
            if key not in new:
                out.append(("missing key", f"{path}.{key}"))
            else:
                compare(value, new[key], f"{path}.{key}", out)
    elif isinstance(old, list) and isinstance(new, list):
        a, b = by_record(old), by_record(new)
        if a is not None and b is not None:
            for name, row in a.items():
                if name not in b:
                    out.append(("row gone", f"{path}[{name}]"))
                else:
                    compare(row, b[name], f"{path}[{name}]", out)
            kept = [r["recordName"] for r in new if r["recordName"] in a]
            if kept != [r["recordName"] for r in old if r["recordName"] in b]:
                out.append(("row order", path))
        elif len(old) != len(new):
            scalars = all(not isinstance(x, (dict, list)) for x in new)
            if not (scalars and new[: len(old)] == old):  # appended notes are additions
                out.append(("list length", f"{path}: {len(old)} -> {len(new)}"))
        else:
            for i, (x, y) in enumerate(zip(old, new)):
                compare(x, y, f"{path}[{i}]", out)
    elif old != new:
        out.append(("value", f"{path}: {str(old)[:60]} -> {str(new)[:60]}"))


def null_paths(value, path, out):
    if value is None:
        out.add(path)
    elif isinstance(value, dict):
        for key, x in value.items():
            null_paths(x, f"{path}.{key}", out)
    elif isinstance(value, list):
        for x in value:
            null_paths(x, f"{path}[]", out)


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    old_dir, new_dir = sys.argv[1], sys.argv[2]
    names = sorted(f for f in os.listdir(new_dir) if f.startswith("game-") and f.endswith(".json"))
    changed = 0
    for name in names:
        new_path, old_path = os.path.join(new_dir, name), os.path.join(old_dir, name)
        if not os.path.exists(old_path):
            print(f"new      {name}  {os.path.getsize(new_path):,} bytes")
            continue
        old, new = json.load(open(old_path)), json.load(open(new_path))
        out = []
        if isinstance(old, dict):
            old = {k: v for k, v in old.items() if k not in SKIP_TOP}
        compare(old, new, "", out)
        nulls_new, nulls_old = set(), set()
        null_paths(new, "", nulls_new)
        null_paths(old, "", nulls_old)
        fresh_nulls = sorted(nulls_new - nulls_old)
        a, b = os.path.getsize(old_path), os.path.getsize(new_path)
        if out:
            changed += 1
            print(f"CHANGED  {name}  {a:,} -> {b:,} bytes  {dict(Counter(k for k, _ in out))}")
            for kind, where in out[:12]:
                print(f"           {kind}: {where}")
            if len(out) > 12:
                print(f"           ... {len(out) - 12} more")
        elif a != b:
            print(f"added to {name}  {a:,} -> {b:,} bytes")
        if fresh_nulls:
            print(f"           new null paths in {name}: {fresh_nulls[:8]}")
    for name in sorted(set(os.listdir(old_dir)) - set(os.listdir(new_dir))):
        if name.startswith("game-") and name.endswith(".json"):
            changed += 1
            print(f"GONE     {name}")
    print("existing keys unchanged" if not changed else f"{changed} file(s) changed existing data")
    sys.exit(1 if changed else 0)


if __name__ == "__main__":
    main()
