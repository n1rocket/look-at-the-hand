"""Check cross-platform packaging contracts without credentials or network access."""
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
