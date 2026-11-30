import json
import os
import re
import shutil
import subprocess
import tomllib
import xml.etree.ElementTree as ET

from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / 'generated'
APP_ID = 'au.com.rubixstudios.ntfy'


def run(*args):
    return subprocess.check_output(
        args,
        cwd=ROOT,
        text=True,
    ).strip()


def write_json(path, data):
    path.write_text(
        json.dumps(data, indent=2) + '\n',
        encoding='utf-8',
    )

def prepare_shared_modules(shared):
    destination = OUT / 'shared-modules'

    shutil.copytree(
        shared,
        destination,
        ignore=shutil.ignore_patterns('.git'),
    )

    path = (
        destination
        / 'libayatana-appindicator'
        / 'libayatana-appindicator-gtk3.json'
    )

    ayatana = json.loads(
        path.read_text(encoding='utf-8')
    )

    for module in (ayatana, *ayatana.get('modules', [])):
        if not isinstance(module, dict):
            continue

        if module.get('buildsystem') not in ('cmake', 'cmake-ninja'):
            continue

        options = module.setdefault('config-opts', [])

        options[:] = [
            option
            for option in options
            if not option.startswith('-DCMAKE_INSTALL_LIBDIR=')
        ]

        options.append('-DCMAKE_INSTALL_LIBDIR=lib')

    write_json(path, ayatana)

def main():
    for name in (
        'package.json',
        'pnpm-lock.yaml',
        'src-tauri/Cargo.lock',
        'LICENSE',
    ):
        if not (ROOT / name).is_file():
            raise SystemExit(f'Missing required project file: {name}')

    for name in (
        'flatpak-cargo-generator',
        'flatpak-node-generator',
        'gh',
    ):
        if not shutil.which(name):
            raise SystemExit(f'Missing required tool: {name}')

    shared = HERE / 'shared-modules'

    if not (
        shared / 'libayatana-appindicator/libayatana-appindicator-gtk3.json'
    ).is_file():
        raise SystemExit(
            'Initialize packaging/flatpak/shared-modules with '
            'git submodule update --init --recursive'
        )

    commit = run('git', 'rev-parse', 'HEAD')

    project = json.loads(
        (ROOT / 'package.json').read_text(encoding='utf-8')
    )

    cargo = tomllib.loads(
        (ROOT / 'src-tauri/Cargo.toml').read_text(encoding='utf-8')
    )

    config = json.loads(
        (ROOT / 'src-tauri/tauri.conf.json').read_text(encoding='utf-8')
    )

    version = project['version']

    if version != cargo['package']['version'] or version != config['version']:
        raise SystemExit(
            'Version mismatch between package.json, '
            'Cargo.toml and tauri.conf.json'
        )

    if (
        config['identifier'] != APP_ID
        or cargo['package']['name'] != 'ntfy_app'
    ):
        raise SystemExit(
            'Unexpected application identifier or Cargo binary name'
        )

    pin = re.fullmatch(
        r'pnpm@(12\.\d+\.\d+)(?:\+.*)?',
        project['packageManager'],
    )

    if not pin:
        raise SystemExit(
            'Expected pnpm 12.x with an exact packageManager version'
        )

    pnpm_version = pin.group(1)

    release = json.loads(
        run(
            'gh',
            'api',
            f'repos/pnpm/pnpm/releases/tags/v{pnpm_version}',
        )
    )

    asset = next(
        (
            item
            for item in release['assets']
            if item['name'] == 'pnpm-linux-x64.tar.gz'
        ),
        None,
    )

    if not asset or not re.fullmatch(
        r'sha256:[a-f0-9]{64}',
        asset.get('digest') or '',
    ):
        raise SystemExit(
            'Cannot resolve verified pnpm release asset SHA-256'
        )

    if OUT.exists():
        shutil.rmtree(OUT)

    OUT.mkdir()

    prepare_shared_modules(shared)

    for filename in (
        f'{APP_ID}.desktop',
        'flathub.json',
        'rust-toolchain.json',
    ):
        shutil.copy2(HERE / filename, OUT / filename)

    subprocess.run(
        [
            'flatpak-cargo-generator',
            'src-tauri/Cargo.lock',
            '-o',
            str(OUT / 'cargo-sources.json'),
        ],
        cwd=ROOT,
        check=True,
    )

    subprocess.run(
        [
            'flatpak-node-generator',
            'pnpm',
            'pnpm-lock.yaml',
            '--pnpm-store-version',
            'v11',
            '-o',
            str(OUT / 'node-sources.json'),
        ],
        cwd=ROOT,
        check=True,
    )

    for filename in (
        'cargo-sources.json',
        'node-sources.json',
    ):
        if not json.loads(
            (OUT / filename).read_text(encoding='utf-8')
        ):
            raise SystemExit(f'Empty dependency manifest: {filename}')

    metadata = ET.parse(HERE / f'{APP_ID}.metainfo.xml')
    component = metadata.getroot()

    screenshot = os.environ.get('SCREENSHOT_URL', '').strip()

    if screenshot:
        if not screenshot.startswith('https://'):
            raise SystemExit('NTFY_SCREENSHOT_URL must be HTTPS')

        screenshots = ET.SubElement(component, 'screenshots')

        shot = ET.SubElement(
            screenshots,
            'screenshot',
            {'type': 'default'},
        )

        ET.SubElement(shot, 'image').text = screenshot

    releases = ET.SubElement(component, 'releases')

    ET.SubElement(
        releases,
        'release',
        {
            'version': version,
            'date': run('git', 'show', '-s', '--format=%cs', commit),
        },
    )

    ET.indent(metadata)

    metadata.write(
        OUT / f'{APP_ID}.metainfo.xml',
        encoding='utf-8',
        xml_declaration=True,
    )

    manifest = json.loads(
        (HERE / 'manifest.template.json').read_text(encoding='utf-8')
    )

    manifest['modules'][-1]['sources'] = [
        {
            'type': 'git',
            'url': cargo['package']['repository'] + '.git',
            'commit': commit,
        },
        'cargo-sources.json',
        'node-sources.json',
        {
            'type': 'file',
            'url': asset['browser_download_url'],
            'sha256': asset['digest'].split(':')[1],
            'dest-filename': asset['name'],
        },
        {
            'type': 'file',
            'path': f'{APP_ID}.desktop',
        },
        {
            'type': 'file',
            'path': f'{APP_ID}.metainfo.xml',
        },
    ]

    write_json(
        OUT / f'{APP_ID}.json',
        manifest,
    )

    print(f'Generated {OUT / (APP_ID + ".json")} for {commit}')


if __name__ == '__main__':
    main()
