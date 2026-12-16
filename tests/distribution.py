"""Check cross-platform packaging contracts without credentials or network access."""
import json
import os
import re
import subprocess
from pathlib import Path
import struct
import xml.etree.ElementTree as ET

manifest = ET.parse('scripts/msix/AppxManifest.xml')
app = manifest.find('.//{*}Application')
assert app.attrib['Executable'] == 'look-at-the-hand.exe'
assert app.attrib['EntryPoint'] == 'Windows.FullTrustApplication'
assert manifest.find('{*}Identity').attrib['ProcessorArchitecture'] == 'x64'
assert [c.attrib['Name'] for c in manifest.findall('.//{*}Capability')] == ['runFullTrust']
task = app.find('.//{*}StartupTask')
assert task.attrib['Enabled'] == 'false'
assert f'"{task.attrib["TaskId"]}"' in Path('src/session.rs').read_text(encoding='utf-8')
langs = {r.attrib['Language'].split('-')[0] for r in manifest.findall('.//{*}Resource')}
catalogs = {p.name for p in Path('translations').iterdir() if p.is_dir()}
assert langs == catalogs | {'en'}

listing = Path('store/README.md').read_text(encoding='utf-8')
for lang in langs:
    for effect in ('attention', 'left', 'right'):
        name = f'{lang}/{effect}.png'
        assert f']({name})' in listing
        with (Path('store') / name).open('rb') as f:
            header = f.read(24)
        assert header[:8] == b'\x89PNG\r\n\x1a\n', name
        width, height = struct.unpack('>II', header[16:24])
        assert width >= 1366 and height >= 768, name

for stage, files in [('components', ['look-at-the-hand.exe', 'Uninstall.exe']),
                     ('setup', ['look-at-the-hand-windows-setup-x86_64.exe'])]:
    policy = ET.parse(f'scripts/signpath/{stage}.xml')
    executables = policy.findall('{*}zip-file/{*}pe-file')
    assert [file.attrib['path'] for file in executables] == files
    assert all(f.find('{*}authenticode-sign') is not None for f in executables)
print(f'Validated desktop identity, startup task, {len(langs)} Store locales and signing inputs.')

# Stop a release tag with stale instructions before publishing any downloads.
if os.environ.get('GITHUB_REF_TYPE') == 'tag':
    metadata = subprocess.check_output(
        ['cargo', 'metadata', '--locked', '--no-deps', '--format-version', '1']
    )
    package = json.loads(metadata)['packages'][0]
    version = package['version']
    tag = f'v{version}'
    assert os.environ['GITHUB_REF_NAME'] == tag, f'Expected release tag {tag}'
    assert tag in Path('docs/badges/version.svg').read_text(encoding='utf-8')
    expected = {
        'SHA256SUMS',
        f'look-at-the-hand-{version}-1-x86_64.pkg.tar.zst',
        'look-at-the-hand-linux-amd64.deb',
        'look-at-the-hand-linux-x86_64.rpm',
        'look-at-the-hand-linux-x86_64.tar.gz',
        'look-at-the-hand-windows-setup-x86_64.exe',
        'look-at-the-hand-windows-x86_64.zip',
        *(f'look-at-the-hand-macos-universal.{ext}' for ext in ('pkg', 'dmg', 'zip')),
    }
    prefix = f"{package['repository']}/releases/download/{tag}/"
    for doc in ('README.md', f'docs/release-{version}.md'):
        links = re.findall(r'https://[^)\s"]+/releases/download/[^)\s"]+', Path(doc).read_text(encoding='utf-8'))
        assert set(links) == {prefix + name for name in expected}, f'Check download links in {doc}'
    print(f'Validated {tag} and the {len(expected)} release downloads.')
