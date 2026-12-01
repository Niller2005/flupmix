#!/usr/bin/env python3
"""Point the AUR PKGBUILDs at a released version.

Usage: update_aur.py <version> --bin-sha <sha256 of the release tarball> \
                               --src-sha <sha256 of the tag source archive>
Sets pkgver, resets pkgrel to 1 and replaces sha256sums in packaging/aur/*/PKGBUILD.
"""
import argparse
import re
import sys
from pathlib import Path

ap = argparse.ArgumentParser()
ap.add_argument("version")
ap.add_argument("--bin-sha", required=True)
ap.add_argument("--src-sha", required=True)
ap.add_argument("--root", default="packaging/aur")
args = ap.parse_args()
version = args.version.removeprefix("v")
if not re.fullmatch(r"\d+\.\d+\.\d+", version):
    sys.exit(f"error: '{version}' is not a plain x.y.z version (AUR pkgver cannot hold '-')")
for sha in (args.bin_sha, args.src_sha):
    if not re.fullmatch(r"[0-9a-f]{64}", sha):
        sys.exit(f"error: '{sha}' is not a sha256")

for pkg, sha in (("flupmix", args.src_sha), ("flupmix-bin", args.bin_sha)):
    path = Path(args.root) / pkg / "PKGBUILD"
    text = path.read_text()
    for pattern, repl in (
        (r"^pkgver=.*$", f"pkgver={version}"),
        (r"^pkgrel=.*$", "pkgrel=1"),
        (r"^sha256sums=.*$", f"sha256sums=('{sha}')"),
    ):
        text, n = re.subn(pattern, repl, text, count=1, flags=re.M)
        if n != 1:
            sys.exit(f"error: {path} has no line matching {pattern}")
    path.write_text(text)
