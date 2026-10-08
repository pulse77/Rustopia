"""Record Cargo's license metadata without redistributing third-party sources."""
import json
from pathlib import Path
root=Path(__file__).resolve().parents[1]
metadata=json.loads((root/'title-client/validation/dependency-metadata.json').read_text(encoding='utf-8-sig'))
packages=sorted(metadata['packages'],key=lambda p:(p['name'],p['version']))
lines=['# Dependency license inventory','',
       'Generated from `cargo metadata --locked` for Cargo.lock. This lists resolved',
       'packages, including optional and platform-specific dependencies; it is not a',
       'claim that every listed package is linked into the Windows executable.',
       'License identifiers are Cargo package metadata. Consult each dependency\'s',
       'upstream license texts when distributing source or binary packages.','',
       '| Package | Version | Declared license | Upstream |',
       '|---|---|---|---|']
for p in packages:
    url=p.get('repository') or p.get('homepage') or ''
    link=f'[source]({url})' if url else ''
    lines.append(f"| {p['name']} | {p['version']} | {(p.get('license') or 'See upstream license file').replace('|',' / ')} | {link} |")
(root/'title-client/DEPENDENCIES.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
print(f'Recorded {len(packages)} resolved packages')
