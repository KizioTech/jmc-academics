#!/usr/bin/env python3
"""Reference behaviour for `jmc validate` (Phase 0).

This is an executable specification, not the product. The Rust `jmc validate`
should give the same verdict on every file under samples/.

Usage:   pip install pyyaml jsonschema
         python samples/check_samples.py samples/content    # expect: all OK
         python samples/check_samples.py samples/invalid    # expect: every file reported, exit 1
"""
import json, re, sys
from pathlib import Path
import yaml
from jsonschema import Draft202012Validator

HERE = Path(__file__).resolve().parent
FM = Draft202012Validator(json.loads((HERE.parent / "schemas/frontmatter.schema.json").read_text()))
QZ = Draft202012Validator(json.loads((HERE.parent / "schemas/quiz.schema.json").read_text()))
FM_RE = re.compile(r"\A---\n(.*?)\n---\n", re.S)
QUIZ_RE = re.compile(r"^```quiz\n(.*?)^```", re.S | re.M)

def schema_errors(validator, data):
    return [f"{'/'.join(map(str, e.path)) or '(root)'}: {e.message}" for e in validator.iter_errors(data)]

def front_matter(path):
    m = FM_RE.match(path.read_text(encoding="utf-8"))
    try:
        fm = yaml.safe_load(m.group(1)) if m else None
    except yaml.YAMLError:
        return None
    return fm if isinstance(fm, dict) else None

def check_file(path, seen_ids, all_ids):
    errs = []
    text = path.read_text(encoding="utf-8")
    m = FM_RE.match(text)
    if not m:
        return ["no front matter block at the top of the file"]
    try:
        fm = yaml.safe_load(m.group(1)) or {}
    except yaml.YAMLError as e:
        return [f"front matter is not valid YAML: {e}"]
    errs += schema_errors(FM, fm)
    if isinstance(fm, dict) and isinstance(fm.get("id"), str):
        parts = fm["id"].split(".")
        if len(parts) == 3 and (parts[0] != fm.get("subject") or parts[1] != fm.get("topic")):
            errs.append("id: first two segments must equal subject and topic")
        if fm["id"] in seen_ids:
            errs.append(f"id: duplicate of {seen_ids[fm['id']]}")
        else:
            seen_ids[fm["id"]] = path.name
    if isinstance(fm, dict) and isinstance(fm.get("related"), list):
        for rid in fm["related"]:
            if rid == fm.get("id"):
                errs.append("related: a resource cannot relate to itself")
            elif rid not in all_ids:
                errs.append(f"related: no resource has id {rid}")
    qids = set()
    for qm in QUIZ_RE.finditer(text[m.end():]):
        try:
            q = yaml.safe_load(qm.group(1))
        except yaml.YAMLError as e:
            errs.append(f"quiz block is not valid YAML: {e}")
            continue
        errs += [f"quiz {q.get('id', '?') if isinstance(q, dict) else '?'}: {x}" for x in schema_errors(QZ, q)]
        if isinstance(q, dict):
            if q.get("id") in qids:
                errs.append(f"quiz {q['id']}: duplicate question id in this file")
            qids.add(q.get("id"))
            opts, ans = q.get("options"), q.get("answer")
            if q.get("type") == "single-choice" and isinstance(opts, list) and isinstance(ans, int) and ans > len(opts):
                errs.append(f"quiz {q.get('id')}: answer {ans} is outside the {len(opts)} options")
            if q.get("type") == "multiple-select" and isinstance(opts, list) and isinstance(ans, list) and any(isinstance(a, int) and a > len(opts) for a in ans):
                errs.append(f"quiz {q.get('id')}: an answer is outside the {len(opts)} options")
    return errs

def main(root):
    seen, bad = {}, 0
    files = sorted(Path(root).rglob("*.md"))
    all_ids = {fm["id"] for fm in map(front_matter, files) if fm and isinstance(fm.get("id"), str)}
    for p in files:
        errs = check_file(p, seen, all_ids)
        if errs:
            bad += 1
            print(f"ERROR {p}")
            for e in errs:
                print(f"      - {e}")
        else:
            print(f"OK    {p}")
    sys.exit(1 if bad else 0)

if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else HERE / "content")
