"""Catch untranslated, empty or duplicate messages in our single-line PO catalogs."""
from pathlib import Path
import re

source = Path('ui/panel.slint').read_text(encoding='utf-8')
expected = set(re.findall(r'@tr\("([^"]+)"\)', source))
assert expected
for lang in ('es', 'fr', 'de', 'it', 'pt'):
    catalog = Path('translations', lang, 'LC_MESSAGES/look-at-the-hand.po').read_text(encoding='utf-8')
    items = re.findall(r'^msgid "(.+)"\nmsgstr "(.+)"$', catalog, re.M)
    actual = {key for key, value in items if value.strip()}
    assert len(items) == len(actual), f'Duplicate or blank translation for {lang}'
    assert expected == actual, (lang, expected ^ actual)
print(f'{len(expected)} messages in English with five complete translations.')
