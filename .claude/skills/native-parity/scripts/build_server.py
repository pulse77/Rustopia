"""Copy the supplied private server and add a file-driven control channel to the copy."""
import shutil
import subprocess
from pathlib import Path

FILES = ("main.cpp gameplay.hpp items.hpp protocol.hpp self_test.hpp session.hpp "
         "splice-recipes.hpp traffic_log.hpp build.ps1").split()

CONTROL = r'''// Parity fixture only: one command per line, consumed by rename.
static void control_tick(const std::filesystem::path& path) {
    std::error_code ec; if(!std::filesystem::exists(path,ec)) return;
    const auto taken=path.string()+".taken"; std::filesystem::rename(path,taken,ec); if(ec) return;
    std::ifstream file(taken); std::string line;
    auto hex=[](const std::string& t){ wire::Bytes b; for(size_t i=0;i+1<t.size();i+=2) b.push_back(uint8_t(std::stoi(t.substr(i,2),nullptr,16))); return b; };
    while(std::getline(file,line)) {
        std::istringstream in(line); std::string op; in>>op;
        try {
        if(op=="pos") { float x,y; in>>x>>y; for(const auto& p:world_players) { p.second->x=x; p.second->y=y; broadcast_target(p.second->id,{wire::Variant::str("OnSetPos"),wire::Variant::vec2(x,y)}); } }
        else if(op=="cur"||op=="base") { int n; in>>n; (op=="cur"?test_game.current_weather:test_game.base_weather)=uint16_t(n);
            for(const auto& p:world_players) call(p.first,{wire::Variant::str(op=="cur"?"OnSetCurrentWeather":"OnSetBaseWeather"),wire::Variant::sint(n)}); }
        else if(op=="machine") { int fg,id; in>>fg>>id; test_game.machines[uint16_t(fg)]=id; }
        else if(op=="tile") { int x,y,fg,bg,flags; std::string extra; in>>x>>y>>fg>>bg>>flags>>extra; const size_t i=size_t(y*100+x);
            test_game.foreground.at(i)=uint16_t(fg); test_game.background.at(i)=uint16_t(bg); test_game.fixture_tiles[i]={uint16_t(flags),0,hex(extra)};
            const auto b=test_game.lock_update(i); for(const auto& p:world_players) send_bytes(p.first,b); }
        else if(op=="give") { int id,n; in>>id>>n; for(const auto& p:world_players) { p.second->inventory.add(uint16_t(id),unsigned(n)); send_bytes(p.first,wire::update(9,p.second->inventory.serialize())); } }
        else if(op=="raw") { std::string t; in>>t; const auto b=hex(t); for(const auto& p:world_players) { auto c=b; if(c.size()>=12 && wire::at32(c.data()+8)==0xffffffffu) wire::put32(c,8,p.second->id); send_bytes(p.first,c); } }
        else throw std::runtime_error("unknown command");
        log("CONTROL "+line);
        } catch(const std::exception& e) { log("CONTROL_ERROR "+line+": "+e.what()); }
    }
    file.close(); std::filesystem::remove(taken,ec);
}
int main(int argc, char** argv) {'''

EDITS = {
    "gameplay.hpp": [
        ("        for(int i=0;i<4;++i) w.u16(0);\n        w.u32(0); return w.data;",
         "        w.u16(base_weather); w.u16(0); w.u16(current_weather); w.u16(0);\n        w.u32(0); return w.data;"),
        ("    std::map<size_t,FixtureTile> fixture_tiles;",
         "    std::map<size_t,FixtureTile> fixture_tiles;\n    uint16_t base_weather=0,current_weather=0;\n    std::map<uint16_t,int> machines;"),
        ("        // No reach checks. A punch removes foreground first, then background.",
         '''        if(item==18 && machines.count(fg)) {
            auto& tile=fixture_tiles[index]; tile.flags^=0x40;
            const int id=machines[fg]; const bool on=(tile.flags&0x40)!=0;
            r.packets.push_back(lock_update(index));
            if(id>=0) {
                current_weather=uint16_t(on?id:0);
                r.packets.push_back(wire::update(1,wire::variants({wire::Variant::str("OnSetCurrentWeather"),wire::Variant::sint(current_weather)})));
            }
            r.event="SWITCH item="+std::to_string(fg)+" on="+std::to_string(on); return r;
        }
        // No reach checks. A punch removes foreground first, then background.'''),
    ],
    "main.cpp": [
        ("break; }\n        int result = enet_host_service(host, &event, 100);",
         'break; }\n        control_tick(capture_session.parent_path()/"control.txt"); enet_host_flush(host);\n        int result = enet_host_service(host, &event, 5);'),
        ("int main(int argc, char** argv) {", CONTROL),
    ],
}


def build(root, out):
    """Build once per instance directory; the supplied server is only read."""
    exe = out / "login-listener-capture.exe"
    if exe.exists():
        return exe
    source = root / "GrowtopiaServer/server"
    out.mkdir(parents=True, exist_ok=True)
    for name in FILES:
        shutil.copy2(source / name, out / name)
    for name in ("vendor", "items"):
        shutil.copytree(source / name, out / name, dirs_exist_ok=True)
    for name, edits in EDITS.items():
        text = (out / name).read_text(encoding="utf-8").replace("\r\n", "\n")
        for old, new in edits:
            if text.count(old) != 1:
                raise RuntimeError(f"Server source changed; update the edit in {name}: {old[:60]!r}")
            text = text.replace(old, new)
        (out / name).write_text(text, encoding="utf-8", newline="\n")
    run = subprocess.run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(out / "build.ps1"),
                          "-OutputPath", str(exe)], capture_output=True, text=True)
    if not exe.exists():
        raise RuntimeError((run.stdout + run.stderr)[-3000:])
    return exe
