#!/usr/bin/env python3
"""Keep install-policy.json in step with the installer sources.

The policy file is what check-install-policy.ps1 compares the compiled MSI against. Two of its
sections are mechanical: every registry row the package writes, and the identity values that name
the product in more than one place. Reading them out of the WiX sources by eye is how a rename
reaches one side and not the other, and the mismatch only shows up as a build failure an hour in.

  python3 sync-install-policy.py            # report what differs, change nothing
  python3 sync-install-policy.py --write    # rewrite those two sections from the sources

Values that cannot be generated are left alone: the OCR model file names come from what
`cargo xtask models` fetches, not from the WiX sources, so the policy is where they live.
"""
import html
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = os.path.join(HERE, 'install-policy.json')
SOURCES = ('pdfcraft.wxs', 'install-policy.wxi')
ROOTS = {'HKCR': '0', 'HKCU': '1', 'HKLM': '2', 'HKMU': '-1'}


def read(path):
    return open(os.path.join(HERE, path), encoding='utf-8-sig').read()


def attrs(tag):
    return {k: html.unescape(v) for k, v in re.findall(r'(\w+)="([^"]*)"', tag)}


def registry_rows():
    rows = []
    for name in SOURCES:
        for m in re.finditer(r'<RegistryValue\b([^>]*)/?>', read(name)):
            a = attrs(m.group(1))
            value = a.get('Value', '')
            if a.get('Type') == 'integer':
                value = '#%d' % int(value)
            rows.append([ROOTS.get(a.get('Root', ''), '-1'), a.get('Key', ''), a.get('Name', ''), value])
    return rows


def directory_tree():
    """id -> (parent id, name) for every Directory in the sources."""
    tree = {}
    for name in SOURCES:
        text = read(name)
        for m in re.finditer(r'<Directory\b([^>]*)>', text):
            a = attrs(m.group(1))
            if 'Id' in a and 'Name' in a:
                parent = None
                before = text[:m.start()]
                opens = [x for x in re.finditer(r'<Directory\b([^>]*)>|</Directory>', before)]
                depth = []
                for token in opens:
                    if token.group(0) == '</Directory>':
                        if depth:
                            depth.pop()
                    else:
                        pa = attrs(token.group(1))
                        depth.append(pa.get('Id') if 'Id' in pa else None)
                if depth:
                    parent = depth[-1]
                tree[a['Id']] = (parent, a['Name'])
    return tree


def identity():
    wxs = read('pdfcraft.wxs')
    package = attrs(re.search(r'<Package\b([^>]*)>', wxs).group(1))
    dirs = directory_tree()
    install = 'INSTALLFOLDER'
    suite = dirs[install][0]

    exe_id, exe_name = None, None
    for m in re.finditer(r'<File\b([^>]*)/?>', wxs):
        a = attrs(m.group(1))
        if a.get('Id') == 'PdfcraftExe':
            exe_id, exe_name = a['Id'], a['Source'].replace('\\', '/').rsplit('/', 1)[-1]

    shortcut_file = None
    for m in re.finditer(r'<FileSearch\b([^>]*)/?>', wxs):
        shortcut_file = attrs(m.group(1)).get('Name')
        break

    shortcuts = []
    components = {}
    for m in re.finditer(r'<Component\b([^>]*)>', wxs):
        a = attrs(m.group(1))
        if 'Id' in a:
            components[a['Id']] = a.get('Directory', '')
    for m in re.finditer(r'<Component\b([^>]*)>(.*?)</Component>', wxs, re.S):
        a = attrs(m.group(1))
        if 'Id' not in a:
            continue
        for s in re.finditer(r'<Shortcut\b([^>]*)/?>', m.group(2)):
            sa = attrs(s.group(1))
            shortcuts.append({
                'id': sa.get('Id'),
                'name': sa.get('Name'),
                'component': a['Id'],
                'directory': a.get('Directory', ''),
            })

    detection = []
    for m in re.finditer(r'<UpgradeVersion\b([^>]*)/?>', wxs):
        a = attrs(m.group(1))
        detection.append({'property': a.get('Property'), 'minimum': a.get('Minimum', '')})

    upgrade_codes = {attrs(m.group(1)).get('Id') for m in re.finditer(r'<Upgrade\b([^>]*)>', wxs)}

    return {
        'productName': package.get('Name'),
        'manufacturer': package.get('Manufacturer'),
        'upgradeCode': package.get('UpgradeCode'),
        'upgradeDetectionCodes': sorted(c for c in upgrade_codes if c),
        'suiteFolder': {'id': suite, 'name': dirs[suite][1]},
        'installFolder': {'id': install, 'name': dirs[install][1]},
        'executable': {'id': exe_id, 'name': exe_name},
        'shortcutFile': shortcut_file,
        'shortcuts': shortcuts,
        'upgradeDetection': detection,
    }


def main():
    write = '--write' in sys.argv
    policy = json.loads(read(POLICY))
    generated = {'registry': registry_rows(), 'identity': identity()}
    # The model file names come from what `cargo xtask models` fetches, not from the sources,
    # so the policy owns them and they carry across untouched.
    generated['identity']['ocrModels'] = policy.get('identity', {}).get('ocrModels', [])

    differences = []
    for key, value in generated.items():
        if policy.get(key) != value:
            differences.append(key)

    if not differences:
        print('install-policy.json matches the sources: %d registry rows, identity up to date.'
              % len(generated['registry']))
        return 0

    for key in differences:
        print('--- %s differs' % key)
        if key == 'registry':
            old = {(str(e[0]), e[1], e[2]) for e in policy.get('registry', [])}
            new = {(str(e[0]), e[1], e[2]) for e in generated['registry']}
            for row in sorted(new - old):
                print('  package writes, policy lacks: %s / %s' % (row[1], row[2] or '(default)'))
            for row in sorted(old - new):
                print('  policy expects, package lacks: %s / %s' % (row[1], row[2] or '(default)'))
            by_key = {(str(e[0]), e[1], e[2]): e[3] for e in generated['registry']}
            for e in policy.get('registry', []):
                k = (str(e[0]), e[1], e[2])
                if k in by_key and by_key[k] != e[3]:
                    print('  value differs: %s / %s policy %r package %r' % (e[1], e[2] or '(default)', e[3], by_key[k]))
        else:
            old = policy.get(key) or {}
            for field in sorted(set(old) | set(value)):
                if old.get(field) != value.get(field):
                    print('  %s: policy %r -> package %r' % (field, old.get(field), value.get(field)))

    if not write:
        print('\nRun with --write to regenerate those sections from the sources.')
        return 1

    for key, value in generated.items():
        policy[key] = value
    order = ['id', 'name', 'upgradeCode', 'sources', 'icon', 'localization', 'extensions', 'payloads',
             'identity', 'registry', 'mode']
    with open(POLICY, 'w', encoding='utf-8') as handle:
        json.dump({k: policy[k] for k in order if k in policy}, handle, indent=2, ensure_ascii=False)
        handle.write('\n')
    print('\nrewrote %s' % POLICY)
    return 0


if __name__ == '__main__':
    sys.exit(main())
