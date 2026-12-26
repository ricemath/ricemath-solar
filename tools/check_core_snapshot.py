"""Check the vendored copy of the shared number crate against its SNAPSHOT list.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing, extra, changed
or linked file is an error that names the file. Standard library only.
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def _listed(snap):
    """Read the file lines of SNAPSHOT into a path -> sha256 map."""
    listed = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if len(parts) == 3 and parts[0] == "file":
                listed[parts[2]] = parts[1]
    return listed


def _one(folder, rel, want):
    """Return the error for one listed file, or None."""
    path = os.path.join(folder, rel)
    if os.path.islink(path):
        return f"{rel}: is a link"
    if not os.path.isfile(path):
        return f"{rel}: missing"
    with open(path, "rb") as fh:
        got = hashlib.sha256(fh.read()).hexdigest()
    return None if got == want else f"{rel}: changed"


def check(folder):
    """Return a list of error strings for the folder."""
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: SNAPSHOT is missing"]
    listed = _listed(snap)
    errors = [] if listed else ["SNAPSHOT: no file line"]
    for rel, want in sorted(listed.items()):
        err = _one(folder, rel, want)
        if err:
            errors.append(err)
    return errors + _extras(folder, listed)


def _extras(folder, listed):
    """Return errors for links and files that SNAPSHOT does not list."""
    errors = []
    for base, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                errors.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT" and rel not in listed:
                errors.append(f"{rel}: extra file")
    return errors


def self_test():
    """Run the checker on copies below target/."""
    work = os.path.join(ROOT, "target", "check_core_snapshot_selftest")
    shutil.rmtree(work, ignore_errors=True)
    Path(work).mkdir(parents=True)
    try:
        def fresh(name):
            dest = os.path.join(work, name)
            shutil.copytree(DEFAULT, dest)
            return dest

        ok = fresh("ok")
        assert check(ok) == [], check(ok)
        changed = fresh("changed")
        with open(os.path.join(changed, "src", "lib.rs"), "ab") as fh:
            fh.write(b" ")
        assert check(changed) == ["src/lib.rs: changed"], check(changed)
        missing = fresh("missing")
        Path(os.path.join(missing, "src", "rules.rs")).unlink()
        assert check(missing) == ["src/rules.rs: missing"], check(missing)
        extra = fresh("extra")
        with open(os.path.join(extra, "src", "new.rs"), "w", encoding="utf-8") as fh:
            fh.write("x")
        assert check(extra) == ["src/new.rs: extra file"], check(extra)
        linked = fresh("linked")
        target = os.path.join(linked, "src", "rules.rs")
        Path(target).unlink()
        os.symlink(os.path.join(linked, "src", "lib.rs"), target)
        assert "src/rules.rs: is a link" in check(linked), check(linked)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    if errors:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
