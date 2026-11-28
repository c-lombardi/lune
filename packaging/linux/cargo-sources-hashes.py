#!/usr/bin/env python3
"""Rewrites cargo-sources-requirements.txt with the sha256 of each pinned
version's pure-Python wheel (`py3-none-any`), so cargo-sources.sh installs
the same files with pip --require-hashes on any Python, OS, and CPU. Compiled
wheels exist only for some of those, and sdists are left out because pip
would fetch their build dependencies without checking any hash.

To change a version, edit its `name==version` line in the requirements file,
then run this and review the diff. Any other line is refused, since the
rewrite would drop it.
"""

import json
import re
import sys
import urllib.request
from pathlib import Path

REQUIREMENTS = Path(__file__).resolve().parent / "cargo-sources-requirements.txt"
PIN = re.compile(r"([A-Za-z0-9._-]+)==([A-Za-z0-9._+!-]+)")
HASH = re.compile(r"--hash=sha256:[0-9a-f]{64}")
HEADER = """\
# The Python packages flatpak-cargo-generator.py needs, as pure-Python
# wheels (cargo-sources.sh installs them with --no-deps --require-hashes
# --only-binary). To change a version, edit it here, then run
# cargo-sources-hashes.py, which rewrites the hashes.
"""


def pins(text):
    header = HEADER.splitlines()
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        entry = line.strip().removesuffix("\\").strip()
        if not entry or line in header or HASH.fullmatch(entry):
            continue
        if not (pin := PIN.fullmatch(entry)):
            sys.exit(f"{REQUIREMENTS}:{number}: not a name==version line, its hash, or the header: {line}")
        found.append(pin.groups())
    if not found:
        sys.exit(f"{REQUIREMENTS}: no name==version lines")
    return found


def hashes(name, version):
    url = f"https://pypi.org/pypi/{name}/{version}/json"
    with urllib.request.urlopen(url, timeout=30) as response:
        files = json.load(response)["urls"]
    if any(f["yanked"] for f in files):
        sys.exit(f"{name}=={version}: yanked on PyPI")
    wheels = [f for f in files if f["filename"].endswith("-py3-none-any.whl")]
    if not wheels:
        sys.exit(f"{name}=={version}: PyPI has no pure-Python wheel")
    return sorted({f["digests"]["sha256"] for f in wheels})


def main():
    lines = [HEADER]
    for name, version in pins(REQUIREMENTS.read_text()):
        entry = [f"{name}=={version}"] + [f"    --hash=sha256:{h}" for h in hashes(name, version)]
        lines.append(" \\\n".join(entry) + "\n")
    REQUIREMENTS.write_text("".join(lines))


if __name__ == "__main__":
    main()
