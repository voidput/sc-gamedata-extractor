"""Struct census of the game's DataCore, for documenting what the records hold.

Works on a full StarBreaker dump (one JSON file per record), not on the datasets:

    starbreaker dcb extract --p4k <LIVE>/Data.p4k -o .tmp/dcb-live --format json
    starbreaker dcb extract --p4k <PTU>/Data.p4k  -o .tmp/dcb-ptu  --format json
    uv run python scripts/dcb_census.py build .tmp/dcb-live .tmp/dcb-profile/live.json
    uv run python scripts/dcb_census.py build .tmp/dcb-ptu  .tmp/dcb-profile/ptu.json
    uv run python scripts/dcb_census.py show  .tmp/dcb-profile/live.json .tmp/dcb-profile/ptu.json EntityFireHazard
    uv run python scripts/dcb_census.py find  .tmp/dcb-profile/live.json 'Misfire'
    uv run python scripts/dcb_census.py diff  .tmp/dcb-profile/live.json .tmp/dcb-profile/ptu.json
    uv run python scripts/dcb_census.py where .tmp/dcb-live EntityComponentFireIgniter
    uv run python scripts/dcb_census.py record .tmp/dcb-live/libs/foundry/records/roomsystem/globalgasparams.globalgasparams.json

build: for every `_Type_` struct seen anywhere in any record, how many instances, which
record folders hold it, and per field: presence count, value kinds, numeric min/max, the
distinct values when there are few, child struct types, and the folders its record
references point into. Also record counts, root struct types and subfolders per folder.
show: one struct's fields from a census, with a `second:` line where the second census differs.
find: struct type names matching a regex, with instance counts and top folders.
diff: folders, struct types and fields that differ between two censuses (Markdown).
where: which records hold a struct type, counted by folder and by item `AttachDef.Type`,
with the first record paths (a scan of the dump, not of the census).
record: one record printed compactly (audio, particle and geometry structs collapsed to
their type name); a second argument caps the characters printed.

Standard library only. The docs under docs/datacore/ are written from this output.
"""
from __future__ import annotations

import json
import os
import sys
from collections import defaultdict
from multiprocessing import Pool

MAX_DISTINCT = 24


def new_field():
    return {"n": 0, "kinds": defaultdict(int), "min": None, "max": None, "vals": defaultdict(int),
            "over": False, "types": defaultdict(int), "refs": defaultdict(int), "len": [None, None], "zero": 0}


def new_struct():
    return {"n": 0, "dirs": defaultdict(int), "fields": defaultdict(new_field), "root": 0}


def kind(v):
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "bool"
    if isinstance(v, int):
        return "int"
    if isinstance(v, float):
        return "float"
    if isinstance(v, str):
        if v.startswith("file://"):
            return "ref"
        if v.startswith("@"):
            return "loc"
        return "str"
    if isinstance(v, list):
        return "list"
    return "struct"


def ref_folder(v: str) -> str:
    p = v.split("records/", 1)[-1]
    return p.split("/", 1)[0] if "/" in p else p


def note_scalar(f, v, k):
    if k in ("int", "float"):
        if f["min"] is None or v < f["min"]:
            f["min"] = v
        if f["max"] is None or v > f["max"]:
            f["max"] = v
        if v == 0:
            f["zero"] += 1
    if k == "ref":
        f["refs"][ref_folder(v)] += 1
        return
    if k in ("int", "float", "bool", "str", "loc", "null"):
        if not f["over"]:
            key = json.dumps(v) if not isinstance(v, str) else v[:80]
            f["vals"][key] += 1
            if len(f["vals"]) > MAX_DISTINCT:
                f["over"] = True
                f["vals"].clear()


def walk(v, structs, top, root=False):
    if isinstance(v, dict):
        t = v.get("_Type_")
        if t is not None:
            s = structs[t]
            s["n"] += 1
            s["dirs"][top] += 1
            if root:
                s["root"] += 1
            for name, val in v.items():
                if name == "_Type_":
                    continue
                f = s["fields"][name]
                f["n"] += 1
                k = kind(val)
                f["kinds"][k] += 1
                if k == "struct":
                    f["types"][val.get("_Type_", "?")] += 1
                elif k == "list":
                    n = len(val)
                    lo, hi = f["len"]
                    f["len"] = [n if lo is None or n < lo else lo, n if hi is None or n > hi else hi]
                    for e in val:
                        ek = kind(e)
                        f["kinds"]["[" + ek + "]"] += 1
                        if ek == "struct":
                            f["types"][e.get("_Type_", "?")] += 1
                        else:
                            note_scalar(f, e, ek)
                else:
                    note_scalar(f, val, k)
        for val in v.values():
            if isinstance(val, (dict, list)):
                walk(val, structs, top)
    elif isinstance(v, list):
        for e in v:
            if isinstance(e, (dict, list)):
                walk(e, structs, top)


def plain(o):
    if isinstance(o, defaultdict):
        o = dict(o)
    if isinstance(o, dict):
        return {k: plain(v) for k, v in o.items()}
    return o


def work(args):
    base, files = args
    structs = defaultdict(new_struct)
    recs = defaultdict(int)
    roots = defaultdict(lambda: defaultdict(int))
    subs = defaultdict(lambda: defaultdict(int))
    bad = 0
    for path in files:
        rel = os.path.relpath(path, base)
        top = rel.split(os.sep, 1)[0]
        try:
            with open(path, "rb") as fh:
                doc = json.loads(fh.read())
        except Exception:
            bad += 1
            continue
        recs[top] += 1
        val = doc.get("_RecordValue_", doc) if isinstance(doc, dict) else doc
        if isinstance(val, dict):
            roots[top][val.get("_Type_", "?")] += 1
        parts = rel.split(os.sep)
        subs[top]["/".join(parts[1:3]) if len(parts) > 3 else (parts[1] if len(parts) > 2 else ".")] += 1
        walk(val, structs, top, root=True)
    return plain(structs), dict(recs), bad, plain(roots), plain(subs)


def merge_field(a, b):
    a["n"] += b["n"]
    a["zero"] += b["zero"]
    for key in ("kinds", "types", "refs"):
        for k, n in b[key].items():
            a[key][k] = a[key].get(k, 0) + n
    for key, pick in (("min", min), ("max", max)):
        if b[key] is not None:
            a[key] = b[key] if a[key] is None else pick(a[key], b[key])
    lo = [x for x in (a["len"][0], b["len"][0]) if x is not None]
    hi = [x for x in (a["len"][1], b["len"][1]) if x is not None]
    a["len"] = [min(lo) if lo else None, max(hi) if hi else None]
    if a["over"] or b["over"]:
        a["over"], a["vals"] = True, {}
    else:
        for k, n in b["vals"].items():
            a["vals"][k] = a["vals"].get(k, 0) + n
        if len(a["vals"]) > MAX_DISTINCT:
            a["over"], a["vals"] = True, {}


def build(root, out, workers):
    base = root
    for cand in ("libs/foundry/records", "records"):
        if os.path.isdir(os.path.join(root, cand)):
            base = os.path.join(root, cand)
            break
    files = []
    for d, _, names in os.walk(base):
        files += [os.path.join(d, n) for n in names if n.endswith(".json")]
    files.sort(key=lambda p: -os.path.getsize(p))
    chunks = [(base, files[i::workers * 8]) for i in range(workers * 8)]
    structs, recs, bad, roots, subs = {}, {}, 0, {}, {}
    with Pool(workers) as pool:
        for s, r, b, ro, su in pool.imap_unordered(work, chunks):
            bad += b
            for acc, part in ((roots, ro), (subs, su)):
                for top, m in part.items():
                    d = acc.setdefault(top, {})
                    for k, n in m.items():
                        d[k] = d.get(k, 0) + n
            for k, n in r.items():
                recs[k] = recs.get(k, 0) + n
            for t, st in s.items():
                cur = structs.get(t)
                if cur is None:
                    structs[t] = st
                    continue
                cur["n"] += st["n"]
                cur["root"] += st["root"]
                for k, n in st["dirs"].items():
                    cur["dirs"][k] = cur["dirs"].get(k, 0) + n
                for name, f in st["fields"].items():
                    if name in cur["fields"]:
                        merge_field(cur["fields"][name], f)
                    else:
                        cur["fields"][name] = f
    with open(out, "w") as fh:
        json.dump({"base": base, "files": len(files), "unreadable": bad, "records": recs, "roots": roots, "subfolders": subs, "structs": structs}, fh)
    print(f"{len(files)} files, {bad} unreadable, {len(structs)} struct types -> {out}")


def fmt(f):
    kinds = ",".join(f"{a}:{b}" for a, b in sorted(f["kinds"].items(), key=lambda x: -x[1]))
    o = f"n={f['n']} [{kinds}]"
    if f["min"] is not None:
        o += f" range {f['min']}..{f['max']} zero={f['zero']}"
    if f["vals"]:
        o += " vals " + json.dumps(dict(sorted(f["vals"].items(), key=lambda x: -x[1])[:12]))
    elif f["over"]:
        o += " (many distinct)"
    if f["types"]:
        o += " types " + json.dumps(dict(sorted(f["types"].items(), key=lambda x: -x[1])[:10]))
    if f["refs"]:
        o += " refs " + json.dumps(dict(sorted(f["refs"].items(), key=lambda x: -x[1])[:6]))
    if f["len"][0] is not None:
        o += f" len {f['len'][0]}..{f['len'][1]}"
    return o


def sig(f):
    return (f["min"], f["max"], None if f["over"] else tuple(sorted(f["vals"])), tuple(sorted(f["types"])))


def show(first, second, names):
    a_all = json.load(open(first))["structs"]
    b_all = json.load(open(second))["structs"] if second else {}
    for t in names:
        a, b = a_all.get(t), b_all.get(t)
        if not a and not b:
            print(f"?? {t}: not in either census")
            continue
        base = a or b
        dirs = dict(sorted(base["dirs"].items(), key=lambda x: -x[1])[:4])
        print(f"### {t}  first n={a['n'] if a else 0}  second n={b['n'] if b else 0}  folders={dirs}")
        fields = list(dict.fromkeys(list(a["fields"] if a else []) + list(b["fields"] if b else [])))
        for name in fields:
            fa = a["fields"].get(name) if a else None
            fb = b["fields"].get(name) if b else None
            print(f"  {name}: {fmt(fa) if fa else '(absent in first)'}")
            if fb and (not fa or sig(fa) != sig(fb)):
                print(f"      second: {fmt(fb)}")
            elif fa and b and not fb:
                print("      second: (absent)")


def find(census, pattern):
    import re

    structs = json.load(open(census))["structs"]
    rx = re.compile(pattern, re.I)
    for t in sorted(structs):
        if rx.search(t):
            top = sorted(structs[t]["dirs"].items(), key=lambda x: -x[1])[:3]
            print(f"{t}  n={structs[t]['n']}  {top}")


def diff(first, second):
    a, b = json.load(open(first)), json.load(open(second))
    print("## Record folders\n\n| Folder | First | Second |\n|---|---|---|")
    for k in sorted(set(a["records"]) | set(b["records"])):
        x, y = a["records"].get(k, 0), b["records"].get(k, 0)
        if x != y:
            print(f"| `{k}` | {x} | {y} |")
    sa, sb = a["structs"], b["structs"]
    print("\n## Struct types only in the second\n")
    for t in sorted(set(sb) - set(sa)):
        print(f"- `{t}` ({sb[t]['n']}; {', '.join(sorted(sb[t]['dirs'], key=lambda d: -sb[t]['dirs'][d])[:3])})")
    print("\n## Struct types only in the first\n")
    for t in sorted(set(sa) - set(sb)):
        print(f"- `{t}` ({sa[t]['n']}; {', '.join(sorted(sa[t]['dirs'], key=lambda d: -sa[t]['dirs'][d])[:3])})")
    print("\n## Fields added or removed\n\n| Struct | Added in second | Removed in second |\n|---|---|---|")
    for t in sorted(set(sa) & set(sb)):
        fa, fb = set(sa[t]["fields"]), set(sb[t]["fields"])
        if fa != fb:
            tick = lambda xs: ", ".join(f"`{x}`" for x in sorted(xs))
            print(f"| `{t}` | {tick(fb - fa)} | {tick(fa - fb)} |")
    print("\n## Fields whose value set or range changed\n\n| Struct.field | First | Second |\n|---|---|---|")
    for t in sorted(set(sa) & set(sb)):
        for name in sorted(set(sa[t]["fields"]) & set(sb[t]["fields"])):
            fa, fb = sa[t]["fields"][name], sb[t]["fields"][name]
            if fa["over"] and fb["over"]:
                if (fa["min"], fa["max"]) != (fb["min"], fb["max"]):
                    print(f"| `{t}.{name}` | {fa['min']}..{fa['max']} | {fb['min']}..{fb['max']} |")
            elif set(fa["vals"]) != set(fb["vals"]) and not (fa["over"] or fb["over"]):
                gone = sorted(set(fa["vals"]) - set(fb["vals"]))[:8]
                new = sorted(set(fb["vals"]) - set(fa["vals"]))[:8]
                print(f"| `{t}.{name}` | only here: {gone} | only here: {new} |")


def _where_one(args):
    path, base, needle, ty = args
    with open(path, "rb") as fh:
        raw = fh.read()
    if needle not in raw:
        return None
    try:
        doc = json.loads(raw)
    except Exception:
        return None
    found = [0]
    item_type = [None]

    def visit(v):
        if isinstance(v, dict):
            t = v.get("_Type_")
            if t == ty:
                found[0] += 1
            elif t == "SItemDefinition" and item_type[0] is None:
                item_type[0] = v.get("Type")
            for x in v.values():
                if isinstance(x, (dict, list)):
                    visit(x)
        elif isinstance(v, list):
            for x in v:
                if isinstance(x, (dict, list)):
                    visit(x)

    visit(doc.get("_RecordValue_", doc) if isinstance(doc, dict) else doc)
    if not found[0]:
        return None
    rel = os.path.relpath(path, base)
    parts = rel.split(os.sep)
    return rel, "/".join(parts[:3]) if len(parts) > 3 else "/".join(parts[:-1]) or ".", item_type[0], found[0]


def records_base(root):
    for cand in ("libs/foundry/records", "records"):
        if os.path.isdir(os.path.join(root, cand)):
            return os.path.join(root, cand)
    return root


def where(root, ty, workers=12):
    base = records_base(root)
    files = [os.path.join(d, n) for d, _, names in os.walk(base) for n in names if n.endswith(".json")]
    needle = ('"' + ty + '"').encode()
    with Pool(workers) as pool:
        hits = [h for h in pool.imap_unordered(_where_one, [(f, base, needle, ty) for f in files], chunksize=400) if h]
    hits.sort()
    folders, types = defaultdict(int), defaultdict(int)
    for _, folder, item_type, _ in hits:
        folders[folder] += 1
        types[str(item_type)] += 1
    print(f"{ty}: {len(hits)} records, {sum(h[3] for h in hits)} instances")
    print("by folder: " + ", ".join(f"{k} {n}" for k, n in sorted(folders.items(), key=lambda x: -x[1])[:15]))
    print("by item type: " + ", ".join(f"{k} {n}" for k, n in sorted(types.items(), key=lambda x: -x[1])[:25]))
    for rel, _, _, _ in hits[:20]:
        print("  " + rel)
    if len(hits) > 20:
        print(f"  ... {len(hits) - 20} more")


NOISE = {"GlobalResourceParticle", "GlobalResourceAudio", "SGeometryResourceParams", "SEntityInteractableParams"}


def record(path, limit):
    def slim(v):
        if isinstance(v, dict):
            if v.get("_Type_") in NOISE:
                return v["_Type_"]
            return {k: slim(x) for k, x in v.items()}
        if isinstance(v, list):
            return [slim(x) for x in v]
        return v

    doc = json.load(open(path))
    text = json.dumps(slim(doc.get("_RecordValue_", doc)))
    print(doc.get("_RecordName_", path))
    print(text if not limit else text[:limit])


def main():
    args = sys.argv[1:]
    cmd = args[0] if args else ""
    if cmd == "build" and len(args) >= 3:
        build(args[1], args[2], int(args[3]) if len(args) > 3 else 12)
    elif cmd == "show" and len(args) >= 3:
        second = args[2] if args[2].endswith(".json") else None
        show(args[1], second, args[3:] if second else args[2:])
    elif cmd == "find" and len(args) == 3:
        find(args[1], args[2])
    elif cmd == "diff" and len(args) == 3:
        diff(args[1], args[2])
    elif cmd == "where" and len(args) == 3:
        where(args[1], args[2])
    elif cmd == "record" and len(args) in (2, 3):
        record(args[1], int(args[2]) if len(args) == 3 else 0)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
