"""Check the vendored copy of the shared number crate against its SNAPSHOT list.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing, extra, changed
or linked file is an error that names the file. Standard library only.
"""
import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def _listed(snap: Path) -> dict[str, str]:
    """Read the file lines of SNAPSHOT into a path -> sha256 map."""
    listed = {}
    with snap.open(encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if len(parts) == 3 and parts[0] == "file":
                listed[parts[2]] = parts[1]
    return listed


def _one(folder: Path, rel: str, want: str) -> str | None:
    """Return the error for one listed file, or None."""
    path = folder / rel
    if path.is_symlink():
        return f"{rel}: is a link"
    if not path.is_file():
        return f"{rel}: missing"
    got = hashlib.sha256(path.read_bytes()).hexdigest()
    return None if got == want else f"{rel}: changed"


def check(folder: Path) -> list[str]:
    """Return a list of error strings for the folder."""
    folder = Path(folder)
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    listed = _listed(snap)
    errors = [] if listed else ["SNAPSHOT: no file line"]
    for rel, want in sorted(listed.items()):
        err = _one(folder, rel, want)
        if err:
            errors.append(err)
    return errors + _extras(folder, listed)


def _extras(folder: Path, listed: dict[str, str]) -> list[str]:
    """Return errors for links and files that SNAPSHOT does not list."""
    errors = []
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            errors.append(f"{rel}: is a link")
        elif full.is_file() and rel != "SNAPSHOT" and rel not in listed:
            errors.append(f"{rel}: extra file")
    return errors


def self_test() -> int:
    """Run the checker on copies below target/."""
    work = ROOT / "target" / "check_core_snapshot_selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)

    def fresh(name: str) -> Path:
        dest = work / name
        shutil.copytree(DEFAULT, dest)
        return dest

    try:
        ok = fresh("ok")
        assert check(ok) == [], check(ok)
        changed = fresh("changed")
        with (changed / "src" / "lib.rs").open("ab") as fh:
            fh.write(b" ")
        assert check(changed) == ["src/lib.rs: changed"], check(changed)
        missing = fresh("missing")
        (missing / "src" / "rules.rs").unlink()
        assert check(missing) == ["src/rules.rs: missing"], check(missing)
        extra = fresh("extra")
        (extra / "src" / "new.rs").write_text("x", encoding="utf-8")
        assert check(extra) == ["src/new.rs: extra file"], check(extra)
        linked = fresh("linked")
        target = linked / "src" / "rules.rs"
        target.unlink()
        target.symlink_to(linked / "src" / "lib.rs")
        assert "src/rules.rs: is a link" in check(linked), check(linked)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one folder; return the exit code."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    if errors:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
