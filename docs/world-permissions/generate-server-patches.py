"""Retain the authorized private-server delta and regenerate its door-scene adapter.

The baseline is copied before editing; no supplied data or game files are changed.
"""
import difflib
from pathlib import Path

root = Path(__file__).resolve().parents[2]
server = root / 'GrowtopiaServer/server'
client = root / 'title-client'
before = client / 'target/world-permissions-source-before'

def diff(name, old, new):
    return ''.join(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True),
        fromfile='a/' + name, tofile='b/' + name))

patch = ''.join(diff(name, (before/name).read_text(), (server/name).read_text())
    for name in ['gameplay.hpp', 'session.hpp'])
(client/'server-patches/world-permissions.patch').write_text(patch, encoding='utf-8')

session = (server/'session.hpp').read_text()
adapted = session
for old, new in [
    ('uint32_t user_id() const { return id; }', 'uint32_t user_id() const { return id+700; }'),
    ('    int lock_edit_index=-1;', '    int lock_edit_index=-1;\n    int door_edit_index=-1;'),
    ('static void join_test(ENetPeer* peer,Session& s,const Options& options) {',
     '#include "door_fixture.hpp"\nstatic void join_test(ENetPeer* peer,Session& s,const Options& options) {\n    door_fixture_prepare(s);'),
    ('    if(lock_dialog(peer,s,f)) return;', '    if(door_fixture_request(peer,s,f)) return;\n    if(lock_dialog(peer,s,f)) return;'),
    ('    n=frame;', '    n=frame;\n    if(door_fixture_update(peer,s,p,n)) return;'),
]:
    assert adapted.count(old) == 1, old
    adapted = adapted.replace(old, new)
(client/'server-patches/door-fixture.patch').write_text(diff('session.hpp', session, adapted), encoding='utf-8')
