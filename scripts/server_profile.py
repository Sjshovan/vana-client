"""Print a Vana HTTPS profile for an authorized base ZIP and ordered patches.

This does not create, upload, or modify the ZIPs. See docs/android-server-installs.md.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import stat
import sys
from urllib.parse import quote, urlsplit
import zipfile


GAME = "SquareEnix/FINAL FANTASY XI/"


def check_archive(path, first):
    required = {name.lower() for name in ("VTABLE.DAT", "FTABLE.DAT", "FFXiMain.dll")}
    seen = set()
    has_rom = False
    with zipfile.ZipFile(path) as z:
        entries = z.infolist()
        if len(entries) > 250_000 or sum(i.file_size for i in entries) >= 64_000_000_000:
            raise ValueError(f"{path.name} is too large")
        for entry in entries:
            name = entry.filename.replace("\\", "/")
            if (stat.S_ISLNK(entry.external_attr >> 16) or entry.flag_bits & 1
                    or any(not s or s.endswith((".", " ")) or re.search(r'[:<>|"*?\x00-\x1f]', s)
                           for s in name.removesuffix("/").split("/"))):
                raise ValueError(f"Unsafe or encrypted entry in {path.name}")
            if entry.is_dir():
                continue
            rel = name.removeprefix(GAME).lower()
            if (name == name.removeprefix(GAME) or rel in seen
                    or rel.split("/")[0] in {"user", "vana-client", "temp", "screenshots"}
                    or (rel.endswith((".exe", ".dll")) and rel != "ffximain.dll")):
                raise ValueError(f"Unexpected or duplicate game file in {path.name}: {name}")
            seen.add(rel)
            if entry.file_size:
                required.discard(rel)
                has_rom |= bool(re.fullmatch(r"rom[0-9]*/[0-9]+/[0-9]+\.dat", rel))
    if not seen or (first and (required or not has_rom)):
        raise ValueError(f"{path.name} needs game data under {GAME} (provide the full base first)")


def profile(name, host, url, paths):
    parsed = urlsplit(url)
    if (not url.startswith("https://") or not parsed.hostname or any(c in url for c in "@?#\\")
            or any(c.isspace() for c in url)):
        raise ValueError("Supply a public HTTPS folder URL without credentials or query parameters")
    if not 1 <= len(name.strip()) <= 32 or not name.isprintable():
        raise ValueError("Supply a printable name of 1–32 characters")
    if (len(host) > 253 or host.lower() in {"playonline", "play.horizonxi.com", "connect.catseyexi.com", "server.catseyexi.com", "play.edenxi.com"}
            or any(not re.fullmatch(r"[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?", s) for s in host.split("."))):
        raise ValueError("Use a custom DNS hostname or IPv4 address without a port")
    if not 1 <= len(paths) <= 512 or len({p.name.lower() for p in paths}) != len(paths):
        raise ValueError("Supply 1–512 ZIP files with distinct filenames, base first")
    archives = []
    for build, path in enumerate(paths, 1):
        size = path.stat().st_size
        if not 0 < size < 64_000_000_000 or path.suffix.lower() != ".zip":
            raise ValueError("Expected a nonempty ZIP under 64 GB")
        check_archive(path, build == 1)
        with path.open("rb") as f:
            digest = hashlib.file_digest(f, "sha256").hexdigest()
        archives.append({"build": build, "version": str(build), "url": url.rstrip("/") + "/" + quote(path.name),
                         "size": size, "sha256": digest})
    return {"format": 1, "name": name.strip(), "server": host.lower(), "archives": archives}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--name", required=True)
    parser.add_argument("--host", required=True)
    parser.add_argument("--url", required=True, help="Public HTTPS directory containing the ZIPs")
    parser.add_argument("archives", type=Path, nargs="+", help="base.zip [patch-2.zip ...]")
    try:
        args = parser.parse_args()
        print(json.dumps(profile(args.name, args.host, args.url, args.archives), indent=2))
    except (ValueError, OSError, zipfile.BadZipFile) as exc:
        sys.exit(str(exc))
