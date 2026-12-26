"""Bibliography register tool (standard library only): tools/bibliography.py --check | --write.

Reads docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/missing-citations.txt,
docs/bibliography/first-gaps.txt, docs/methods/*.md and the public functions of src/.
--check fails with the name and what to write. --write makes works.bib, docs/pages/bibliography.md,
the `# References` part of the rustdoc, the Sources lines of docs/pages/functions.md and one
README line.
Option --root DIR works on another tree (used by the tests). Option --list-public prints the
names.
"""

import argparse
import pathlib
import re
import sys
import tomllib
from typing import Any

REPO = pathlib.Path(__file__).resolve().parent.parent
FN = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)")
MACRO = re.compile(r"single_forms!\(\s*\w+,\s*\w+,\s*(\w+),\s*(\w+),")
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
BEGIN, END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"


def public_names(root: pathlib.Path) -> dict[str, str]:
    """Map each public function name (`name` or `Type::method`) to its file."""
    found: dict[str, str] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        rel = path.relative_to(root).as_posix()
        owner = None
        for line in path.read_text(encoding="utf-8").splitlines():
            if line and not line[0].isspace():
                m = IMPL.match(line)
                owner = m.group(1) if m else None
            m = FN.match(line)
            if m and not m.group(2).startswith("$"):
                if m.group(1) == "":
                    found[m.group(2)] = rel
                elif owner:
                    found[f"{owner}::{m.group(2)}"] = rel
        if path.name != "forms_macro.rs":
            for u, p in MACRO.findall(path.read_text(encoding="utf-8")):
                found[u] = found[p] = rel
    return found


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading."""
    s = re.sub(r"[^\w\- ]", "", heading.strip().lower().replace("`", ""))
    return s.replace(" ", "-")


def headings(path: pathlib.Path) -> set[str]:
    """Return the anchors of the headings of a markdown file."""
    if not path.is_file():
        return set()
    return {
        slug(m.group(1))
        for m in re.finditer(r"^#{1,6}\s+(.*)$", path.read_text("utf-8"), re.MULTILINE)
    }


def load(root: pathlib.Path) -> tuple[dict[str, Any], dict[str, Any], dict[str, str], set[str]]:
    """Read the register files."""
    b = root / "docs" / "bibliography"

    def toml(p: pathlib.Path) -> dict[str, Any]:
        return tomllib.loads(p.read_text("utf-8")) if p.is_file() else {}

    def names(p: pathlib.Path) -> dict[str, str]:
        out = {}
        if p.is_file():
            for ln in p.read_text("utf-8").splitlines():
                if ln.strip() and not ln.startswith("#"):
                    key, _, why = ln.partition("\t")
                    out[key.strip()] = why.strip()
        return out

    return (
        toml(b / "works.toml"),
        toml(b / "functions.toml"),
        names(root / "docs" / "missing-citations.txt"),
        set(names(b / "first-gaps.txt")),
    )


def covers(entry_name: str, name: str) -> bool:
    """Return True when the entry name is the function or a `Type::*` that covers it."""
    return entry_name == name or (entry_name.endswith("::*") and name.startswith(entry_name[:-1]))


def entry_of(funcs: dict, name: str) -> dict[str, Any] | None:
    """Return the entry for a function name, or None."""
    if name in funcs:
        return funcs[name]
    return next((e for k, e in funcs.items() if covers(k, name)), None)


def faults_of(entry: dict, works: dict, root: pathlib.Path, name: str) -> list[str]:
    """Structural faults of one entry (no completeness)."""
    out = []
    kind = entry.get("kind")
    if kind not in KINDS:
        return [f"{name}: kind must be one of {sorted(KINDS)}"]
    if kind == "same-as":
        return [] if entry.get("of") else [f"{name}: same-as needs `of` = the plain function"]
    method = entry.get("method", "")
    path, _, head = method.partition("#")
    if not path.startswith("docs/methods/") or not head:
        out.append(f'{name}: write method = "docs/methods/<module>.md#<heading>"')
    elif head not in headings(root / path):
        out.append(f"{name}: heading #{head} is missing in {path}; write the method section")
    for ref in entry.get("refs", []):
        w = ref.get("work")
        if w not in works:
            out.append(f"{name}: ref names no work ({w}); add it to works.toml")
        if ref.get("read") not in READS or ref.get("role") not in ROLES:
            out.append(f"{name}: ref of {w} needs read (direct, via, none) and a valid role")
        if ref.get("read") == "via" and ref.get("via") not in works:
            out.append(
                f"{name}: ref of {w} has read = via; write via = the key of the work that was read"
            )
        if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in (
            "",
            "missing",
        ):
            out.append(f"{name}: ref of {w} is {ref.get('read')} and needs a locator")
    return out


def complete(
    name: str, funcs: dict, works: dict, root: pathlib.Path, seen: tuple[str, ...] = ()
) -> bool:
    """Return True when the function is complete by the rule of the README."""
    entry = entry_of(funcs, name)
    if entry is None or name in seen or faults_of(entry, works, root, name):
        return False
    kind = entry["kind"]
    if kind == "same-as":
        return complete(entry["of"], funcs, works, root, (*seen, name))
    if kind in ("definition", "derived"):
        return True
    return any(
        r["role"] != "see-also"
        and r["read"] in ("direct", "via")
        and r.get("locator", "missing") not in ("", "missing")
        for r in entry.get("refs", [])
    )


def spec_faults(root: pathlib.Path, works: dict, funcs: dict) -> list[str]:
    """Return the faults of spec citations that say more than the register."""
    best: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), RANK.get(r.get("read"), 0))
    out = []
    for p in sorted((root / "spec").glob("*.yaml")):
        for block in re.split(r"^  - source", p.read_text("utf-8"), flags=re.MULTILINE)[1:]:
            w = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            r = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            if w and (
                w.group(1) not in works or (r and RANK.get(r.group(1), 0) > best.get(w.group(1), 0))
            ):
                out.append(
                    f"{p.name}: citation work {w.group(1)} is not in the register or says more"
                )
    return out


def gap_faults(gaps: dict, first: set, pub: dict) -> list[str]:
    """Return the faults of the gap list."""
    out = []
    for name in sorted(gaps):
        if name not in first:
            out.append(f"{name}: gap name is not in first-gaps.txt; the list only gets shorter")
        if name not in pub:
            out.append(f"{name}: gap name does not exist in src/")
        if not gaps[name]:
            out.append(f"{name}: gap line needs a reason after a TAB")
    return out


def listing_faults(
    funcs: dict, works: dict, gaps: dict, pub: dict, root: pathlib.Path
) -> list[str]:
    """Return the faults of the match between the entries and the gap list."""
    out = [
        f"{n}: no entry; write an entry in functions.toml or a gap line"
        for n in sorted(pub)
        if entry_of(funcs, n) is None and n not in gaps
    ]
    for name in sorted(pub):
        has = entry_of(funcs, name) is not None
        done = has and complete(name, funcs, works, root)
        if done and name in gaps:
            out.append(f"{name}: is complete; remove it from missing-citations.txt")
        if has and not done and name not in gaps:
            out.append(f"{name}: is not complete; add `{name}<TAB>reason` to the gap list")
    return out


def check(root: pathlib.Path) -> list[str]:
    """Return all faults of the register."""
    works, funcs, gaps, first = load(root)
    pub = public_names(root)
    out = listing_faults(funcs, works, gaps, pub, root)
    for key, entry in sorted(funcs.items()):
        if not any(covers(key, n) for n in pub):
            out.append(f"{key}: does not exist in src/; remove the entry")
        out += faults_of(entry, works, root, key)
    out += gap_faults(gaps, first, pub)
    out += spec_faults(root, works, funcs)
    if not out:
        out += stale(root, works, funcs, gaps, pub)
    return out


def cite(w: dict) -> str:
    """One work as plain text."""
    au = "; ".join(w.get("authors", []))
    where = " ".join(str(w[k]) for k in ("container", "volume", "issue", "pages") if k in w)
    tail = ", ".join(
        x
        for x in (
            where,
            w.get("publisher", ""),
            f"doi:{w['doi']}" if "doi" in w else w.get("url", ""),
        )
        if x
    )
    return f"{au} ({w.get('year', 'n.d.')}). {w['title']}." + (f" {tail}." if tail else "")


def work_state(key: str, funcs: dict) -> str:
    """Return the read state of a work in plain words."""
    rs = [r for e in funcs.values() for r in e.get("refs", []) if r.get("work") == key]
    if any(r["read"] == "direct" for r in rs):
        return "read directly"
    if any(r["read"] == "via" for r in rs):
        return "taken from another text; the work itself was not read"
    return "not read: no one has read this work for this library"


def ref_lines(entry: dict, works: dict) -> list[str]:
    """Return the text lines of the `# References` part of a function."""
    out = [
        f"Method: `{entry['method']}`"
        + (" (derived in this repository)." if entry["kind"] == "derived" else ".")
    ]
    for r in entry.get("refs", []):
        w = works[r["work"]]
        via = f" via {r['via']}" if r["read"] == "via" else ""
        au = w["authors"][0].split(",")[0] + (" et al." if len(w["authors"]) > 1 else "")
        out.append(
            f"- {au} ({w.get('year', 'n.d.')}), {w['title']}; {r['role']}; "
            f"locator: {r['locator']}; read: {r['read']}{via}."
        )
    return out


def render(root: pathlib.Path, works: dict, funcs: dict, gaps: dict, pub: dict) -> dict[str, str]:
    """Return {relative path: new text} for the generated files."""
    bib = []
    for k, w in sorted(works.items()):
        typ = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
        fields = {
            "author": " and ".join(w.get("authors", [])),
            "title": w["title"],
            "year": w.get("year"),
            "journal": w.get("container") if typ == "article" else None,
            "volume": w.get("volume"),
            "number": w.get("issue"),
            "pages": w.get("pages"),
            "publisher": w.get("publisher"),
            "doi": w.get("doi"),
            "url": w.get("url"),
        }
        body = "".join(f"  {a} = {{{b}}},\n" for a, b in fields.items() if b not in (None, ""))
        bib.append(f"@{typ}{{{k},\n{body}}}\n")
    page = [
        "# Bibliography",
        "",
        "Generated by `tools/bibliography.py --write`; do not edit by hand.",
        "",
    ]
    for k, w in sorted(works.items()):
        users = sorted(n for n, e in funcs.items() for r in e.get("refs", []) if r.get("work") == k)
        page += [
            f"## {k}",
            "",
            cite(w),
            "",
            f"Read state: {work_state(k, funcs)}.",
            "",
            "Functions: " + (", ".join(f"`{u}`" for u in users) or "none") + ".",
            "",
        ]
    done = [
        n for n in sorted(pub) if entry_of(funcs, n) is not None and complete(n, funcs, works, root)
    ]
    line = (
        f"Sources: {len(done)} of {len(pub)} public functions show a complete source and method; "
        f"{len(gaps)} are in the gap list. See [the bibliography](docs/pages/bibliography.md)."
    )
    files = {
        "docs/bibliography/works.bib": "\n".join(bib),
        "docs/pages/bibliography.md": "\n".join(page) + "\n",
    }
    files["README.md"] = readme_text(root, line)
    files.update(rustdoc_files(root, works, funcs, pub))
    pagefile = root / "docs/pages/functions.md"
    if pagefile.is_file():
        files["docs/pages/functions.md"] = sources_page(pagefile.read_text("utf-8"), works, funcs)
    return files


def readme_text(root: pathlib.Path, line: str) -> str:
    """README text with the generated line between its markers."""
    p = root / "README.md"
    text = p.read_text("utf-8") if p.is_file() else ""
    block = f"{BEGIN}\n{line}\n{END}"
    if BEGIN in text:
        return re.sub(
            re.escape(BEGIN) + r".*?" + re.escape(END), lambda _: block, text, flags=re.DOTALL
        )
    return text.rstrip("\n") + "\n\n" + block + "\n"


READ_WORDS = {"none": "not read", "direct": "read directly"}


def source_text(r: dict, works: dict) -> str:
    """Return a short source text for the Sources line of a function."""
    w = works[r["work"]]
    state = READ_WORDS.get(r["read"]) or f"taken via {r.get('via')}"
    return f"{w['authors'][0].split(',')[0]} {w.get('year', 'n.d.')} ({state})"


def sources_page(text: str, works: dict, funcs: dict) -> str:
    """Put a Sources line after the Method line of each documented function."""
    text = re.sub(r"\n\n\*\*Sources:\*\*[^\n]*(?=\n)", "", text)
    out, cur = [], None
    for ln in text.split("\n"):
        out.append(ln)
        if ln.startswith("### "):
            cur = ln[4:].strip()
        elif (
            ln.startswith("**Method:**")
            and cur
            and entry_of(funcs, cur)
            and funcs.get(cur, {}).get("kind") != "same-as"
        ):
            e = funcs[cur]
            refs = "; ".join(source_text(r, works) for r in e.get("refs", []))
            refs = refs or (
                "derived in this repository" if e["kind"] == "derived" else "definition"
            )
            out += ["", f"**Sources:** {refs}; method: `{e['method']}`."]
    return "\n".join(out)


def drop_references(lines: list[str]) -> list[str]:
    """Return the lines without the old `# References` blocks."""
    out: list[str] = []
    i = 0
    while i < len(lines):
        if lines[i] != "/// # References":
            out.append(lines[i])
            i += 1
            continue
        j = i + 1
        while j < len(lines) and lines[j].startswith("///") and not lines[j].startswith("/// # "):
            j += 1
        if (j >= len(lines) or not lines[j].startswith("///")) and out and out[-1] == "///":
            out.pop()
        i = j
    return out


def add_references(lines: list[str], works: dict, funcs: dict, root: pathlib.Path) -> list[str]:
    """Return the lines with a `# References` block in the rustdoc of each complete function."""
    res: list[str] = []
    for ln in lines:
        m = re.match(r"^pub (?:const )?fn (\w+)", ln)
        name = m.group(1) if m else ""
        if (
            m
            and entry_of(funcs, name)
            and funcs[name]["kind"] != "same-as"
            and complete(name, funcs, works, root)
        ):
            d = len(res)
            while d > 0 and res[d - 1].startswith(("#[", "///")):
                d -= 1
            end = next((q for q in range(d, len(res)) if res[q].startswith("#[")), len(res))
            see = next((q for q in range(d, end) if res[q] == "/// # See also"), None)
            text = [f"/// {t}" for t in ref_lines(funcs[name], works)]
            if see is not None:
                res[see:see] = ["/// # References", "///", *text, "///"]
            else:
                res[end:end] = ["///", "/// # References", "///", *text]
        res.append(ln)
    return res


def rustdoc_files(root: pathlib.Path, works: dict, funcs: dict, pub: dict) -> dict[str, str]:
    """Rewrite the `# References` part of the rustdoc of the complete functions."""
    files = {}
    for rel in sorted(set(pub.values())):
        lines = (root / rel).read_text("utf-8").split("\n")
        new = "\n".join(add_references(drop_references(lines), works, funcs, root))
        if new != "\n".join(lines):
            files[rel] = new
    return files


def stale(root: pathlib.Path, works: dict, funcs: dict, gaps: dict, pub: dict) -> list[str]:
    """Written files that differ from what --write gives."""
    return [
        f"{rel}: differs from the generated text; run tools/bibliography.py --write"
        for rel, text in render(root, works, funcs, gaps, pub).items()
        if not (root / rel).is_file() or (root / rel).read_text("utf-8") != text
    ]


def main() -> int:
    """Entry point."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--list-public", action="store_true")
    ap.add_argument("--root", default=str(REPO))
    a = ap.parse_args()
    root = pathlib.Path(a.root)
    if a.list_public:
        print("\n".join(sorted(public_names(root))))
        return 0
    if a.write:
        works, funcs, gaps, _ = load(root)
        for rel, text in render(root, works, funcs, gaps, public_names(root)).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
        return 0
    faults = check(root)
    for f in faults:
        print(f, file=sys.stderr)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
