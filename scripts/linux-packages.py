#!/usr/bin/env python3
"""Generate the AUR recipe from a signed Debian release asset."""

import argparse
import hashlib
import os
import re
import shutil
import subprocess
import tempfile

from pathlib import Path
from urllib.parse import quote


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def field(deb, name):
    return subprocess.check_output(
        ["dpkg-deb", "-f", str(deb), name],
        text=True,
    ).strip()


def write(path, data):
    path.write_text(data, encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)

    for option in (
        "tag",
        "repository",
        "debs",
        "gpg-fingerprint",
        "license-file",
        "output",
    ):
        parser.add_argument(f"--{option}", required=True)

    args = parser.parse_args()

    require(
        re.fullmatch(r"v\d+\.\d+\.\d+", args.tag),
        "Expected a stable release tag vX.Y.Z",
    )

    require(
        re.fullmatch(r"[\w.-]+/[\w.-]+", args.repository),
        "Invalid GitHub repository",
    )

    license_file = Path(args.license_file)

    require(
        license_file.is_file() and license_file.stat().st_size > 0,
        "Provide the actual application license file",
    )

    version = args.tag[1:]

    candidates = [
        p
        for p in Path(args.debs).glob("*.deb")
        if field(p, "Architecture") == "amd64"
    ]

    require(
        len(candidates) == 1,
        "Expected exactly one amd64 Debian release asset",
    )

    deb = candidates[0]

    require(
        field(deb, "Version") in (version, f"{version}-1"),
        "Debian version differs from release tag",
    )

    require(
        re.fullmatch(r"[A-Za-z0-9._+-]+\.deb", deb.name),
        "Unexpected Debian asset filename",
    )

    fingerprint = args.gpg_fingerprint

    require(
        re.fullmatch(r"[A-F0-9]{40}", fingerprint),
        "Set NTFY_GPG_FINGERPRINT to the primary key fingerprint",
    )

    signature = deb.with_name(deb.name + ".asc")
    public_key = deb.parent / "ntfy-release.asc"

    require(
        signature.is_file() and public_key.is_file(),
        "Missing GPG signature or public key",
    )

    with tempfile.TemporaryDirectory() as keyring:
        env = dict(os.environ, GNUPGHOME=keyring)

        subprocess.run(
            [
                "gpg",
                "--batch",
                "--import",
                str(public_key),
            ],
            env=env,
            check=True,
        )

        status = subprocess.check_output(
            [
                "gpg",
                "--batch",
                "--status-fd",
                "1",
                "--verify",
                str(signature),
                str(deb),
            ],
            env=env,
            text=True,
        )

        require(
            any(
                line.split()[-1] == fingerprint
                for line in status.splitlines()
                if line.startswith("[GNUPG:] VALIDSIG ")
            ),
            "GPG signature does not match the pinned primary key",
        )

        key_data = subprocess.check_output(
            [
                "gpg",
                "--batch",
                "--armor",
                "--export",
                fingerprint,
            ],
            env=env,
        )

        require(
            bool(key_data),
            "Unable to export pinned public key",
        )

        subprocess.run(
            ["gpgconf", "--kill", "gpg-agent"],
            env=env,
            check=False,
        )

    with deb.open("rb") as stream:
        sha256 = hashlib.file_digest(stream, "sha256").hexdigest()

    url = (
        f"https://github.com/{args.repository}"
        f"/releases/download/{args.tag}/{quote(deb.name)}"
    )

    output = Path(args.output)

    require(
        not output.exists(),
        f"Output directory already exists: {output}",
    )

    aur = output / "aur"
    aur.mkdir(parents=True)

    keys = aur / "keys" / "pgp"
    keys.mkdir(parents=True)

    (keys / f"{fingerprint}.asc").write_bytes(key_data)

    shutil.copyfile(license_file, aur / "LICENSE")

    license_hash = hashlib.sha256(
        license_file.read_bytes()
    ).hexdigest()

    pkgbuild = f'''# Maintainer: Rubix Studios

pkgname=ntfy-app-bin
pkgver={version}
pkgrel=1
pkgdesc='Desktop client for ntfy.sh and self-hosted ntfy instances'
arch=('x86_64')
url='https://github.com/{args.repository}'
license=('MIT')

depends=(
    'gtk3'
    'webkit2gtk-4.1'
    'libayatana-appindicator'
    'xdotool'
    'libpulse'
    'openssl'
    'libpipewire'
    'libglvnd'
    'libsecret'
    'libxcb'
    'hicolor-icon-theme'
    'desktop-file-utils'
)

provides=('ntfy-app')
conflicts=('ntfy-app')
makedepends=('binutils')
options=('!strip' '!debug')

source=(
    "ntfy-app-${{pkgver}}.deb::{url}"
    "ntfy-app-${{pkgver}}.deb.asc::{url}.asc"
    'LICENSE'
)

validpgpkeys=('{fingerprint}')
noextract=("ntfy-app-${{pkgver}}.deb")

sha256sums=(
    '{sha256}'
    'SKIP'
    '{license_hash}'
)

package() {{
    local archive="$srcdir/ntfy-app-$pkgver.deb"
    local member

    member=$(ar t "$archive" | grep -E '^data\\.tar(\\.(gz|xz|zst|bz2))?$') || return 1

    (
        set -o pipefail
        ar p "$archive" "$member" | bsdtar -xf - -C "$pkgdir"
    ) || return 1

    test -x "$pkgdir/usr/bin/ntfy_app" || return 1
    install -Dm644 /dev/null "$pkgdir/usr/share/ntfy-app/aur"
    install -Dm644 "$srcdir/LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}}
'''

    write(
        aur / "PKGBUILD",
        pkgbuild,
    )

    print(
        f"Generated AUR recipe for {args.tag}: "
        f"{deb.name} ({sha256})"
    )


if __name__ == "__main__":
    main()