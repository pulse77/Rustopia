// SPDX-License-Identifier: MIT
#pragma once
// Moderator and super-moderator commands and punishments:
// GameClient::ProcessSlashCommand @00558c30, ProcessMODCommands @0053fa60,
// ProcessSMODCommands @005509f0 (failed to decompile; list from strings),
// GameServer::ApplyPlayModToPerson @004fb950, LogonListener::ApplyMod @006060a0,
// GameWorld::ApplyMassMod @0058fce0, ApplyMassWorldBan @0058eff0,
// DoWorldNuke @00530a40, ClientDialog::OnPunishDialog @006cadd0,
// AdminServer::WarnUser @00502550, AdminServer::RenameWorld @00503dd0.
// Mod status is an in-memory flag (no database), granted by --mod/--smod for
// accounts or, with --test-server, by the reference test-server commands.

namespace moderation {
using V=wire::Variant;
// Profile "Settings" bits (GameClient+0x114).
constexpr uint32_t smod_bit=0x4, mod_bit=0x200, invisible_bit=0x800;
inline std::map<std::string,uint32_t> settings;                 // player key -> bits
inline std::set<std::string> cli_mods, cli_smods;                // lower-case GrowIDs
inline bool test_server=false;
inline std::map<std::string,std::vector<std::string>> notes;     // NotesDB stand-in
inline std::map<std::string,std::set<std::string>> world_bits;   // /setbit: nogo, noevents, norank, nolocks, immune
constexpr unsigned freeze_seconds=20; // "Frozen" of the Freeze Wand, the item HandlePlayerPopUpItem @0062e320 applies

inline uint32_t bits(const Session& s) { auto f=settings.find(side::key_of(s)); return f==settings.end()?0:f->second; }
inline bool is_mod(const Session& s) { return bits(s)&(mod_bit|smod_bit); }
inline bool is_smod(const Session& s) { return bits(s)&smod_bit; }
inline bool world_bit(const std::string& world,const std::string& bit) {
    auto f=world_bits.find(world); return f!=world_bits.end() && f->second.count(bit);
}
inline void add_note(const std::string& key,const std::string& text) { notes[key].push_back(text); }
// Grant CLI roles on login (accounts only: guests choose their names).
inline void on_login(const Session& s) {
    if(s.grow_id.empty()) return;
    const auto name=side::lower(s.grow_id);
    if(cli_mods.count(name)) settings[side::key_of(s)]|=mod_bit;
    if(cli_smods.count(name)) settings[side::key_of(s)]|=smod_bit|mod_bit;
}

// GameClient::SillyMuteChat @00514c80: every letter becomes m, or f one time in
// three; '!'..''' and '?' stay and everything else becomes a space.
inline std::string garble(const std::string& text) {
    std::string out=text;
    for(char& c:out) {
        if(c>='a' && c<='z') c=side::random(3)==0?'f':'m';
        else if(c>='A' && c<='Z') c=side::random(3)==0?'F':'M';
        else if(!(c>' ' && c<'(') && c!='?') c=' ';
    }
    return out;
}
// GameClient::ZombifyChat @00514ec0.
inline std::string zombify(const std::string& text) {
    static const char* const before[]={"BRAINS! ","Brraaiinnss... ","GRRRrr.. "};
    static const char* const after[]={"...BRAINS!","..Brraaiinnss... ","..GRRR!"};
    std::string out="`2";
    if(side::random(10)==0) out+=before[side::random(3)];
    out+=text;
    if(side::random(10)==0) out+=after[side::random(3)];
    return out+"``";
}
// GameClient::TransylvanianChat @00515130.
inline std::string transylvanian(std::string text) {
    for(char& c:text) { if(c=='w') c='v'; else if(c=='W') c='V'; }
    return "`4"+text+"``";
}
// Durations: kick lasts 1 s, freeze 20 s, others minutes*60.
inline uint64_t duration_ms(uint16_t type,long minutes) {
    if(type==playmod_api::kick) return 1000;
    if(type==playmod_api::freeze) return uint64_t(freeze_seconds)*1000;
    return uint64_t(minutes)*60000;
}
constexpr long max_minutes=1051200; // 0x100a40, 730 days

struct Target { std::string key, name; std::optional<side::Online> online; };
// Resolve an online player, else an offline mock account by GrowID.
inline std::optional<Target> resolve(const std::string& query,std::string& error) {
    bool ambiguous=false;
    if(auto found=side::find_player(query,ambiguous))
        return Target{side::key_of(*found->s),side::real_name(*found->s),found};
    if(ambiguous) { error="More than one player matches that, be more specific."; return std::nullopt; }
    MockAuthAccount account{};
    if(!query.empty() && query[0]!='#' && mock_auth_account_by_name(query,account))
        return Target{"a:"+side::lower(account.name),account.name,std::nullopt};
    error="No one online starting with that, or the ID# seems bad.";
    return std::nullopt;
}

// Apply the client-side effect of a playmod to an online target.
inline void enforce(const Target& t,uint16_t type,uint64_t ms) {
    if(!t.online) return;
    ENetPeer* peer=t.online->peer; Session* s=t.online->s; const auto world=t.online->world;
    const auto time=side::duration(ms/1000);
    side::in_room(world,[&] {
        switch(type) {
            case playmod_api::ban:
                say(peer,"You've been `4BANNED`` from `wGrowtopia`` for "+time);
                side::notify(peer,"`4YOU'VE BEEN BANNED``","audio/hub_open.wav","interface/atomic_button.rttex");
                enet_peer_disconnect_later(peer,0);
                break;
            case playmod_api::curse:
                say(peer,"You've been `4cursed`` for "+time);
                // ApplyPlayModToPerson: the cursed player is moved into HELL at once.
                // EnterLocalWorld/AddClient send the ordinary join; the 5.63 client loads
                // map data whenever it arrives (ProcessTankUpdatePacket case 4, 140566b6f).
                transfer(peer,*s,"HELL","");
                break;
            case playmod_api::duct_tape: say(peer,"You've been `4duct-taped`` for "+time); break;
            case playmod_api::freeze: broadcast_target(s->id,{V::str("OnSetFreezeState"),V::sint(1)}); break;
            case playmod_api::kick:
                s->checkpoint=unsigned(room().game.main_door());
                begin_death(*s,"mod kick");
                break;
            default: break;
        }
    });
}
inline void unenforce(const std::string& key,uint16_t type) {
    if(type!=playmod_api::freeze) return;
    if(auto o=side::online_by_key(key)) side::in_room(o->world,[&] {
        broadcast_target(o->s->id,{V::str("OnSetFreezeState"),V::sint(0)});
    });
}
// ApplyPlayModToPerson. issuer empty = `$The Ancients``. Returns the reply.
inline std::string apply(const std::string& issuer,const std::string& issuer_key,uint16_t type,const Target& t,
                         long minutes,bool is_public,const std::string& comment,const std::string& world="") {
    const std::string mod=playmod_api::name(type);
    minutes=std::min(minutes,max_minutes);
    if(minutes<=0) {
        if(!playmod_api::remove(t.key,type)) return "Didn't remove "+mod+" from "+t.name+", they didn't have it.";
        unenforce(t.key,type);
        if(t.online) say(t.online->peer,mod+" was removed ("+comment+")");
        return "Removed "+mod+" from "+t.name+" ("+comment+")";
    }
    const auto ms=duration_ms(type,minutes);
    playmod_api::apply(t.key,type,ms,side::now_ms(),comment,issuer);
    const std::string who=issuer.empty()?"`$The Ancients``":issuer;
    if(is_public) side::global_say("`#** `$The Ancient Ones`` have used `#"+mod+"`` on "+t.name+"`#! **`` (`4/rules`` to see the rules!)");
    else if(!world.empty()) side::in_room(world,[&] { side::world_say("`#** ``"+who+" used `#"+mod+"`` on "+t.name+"`#!**``"); });
    if(type==playmod_api::ban || type==playmod_api::curse || type==playmod_api::duct_tape) {
        add_note(t.key,"Got "+mod+" from "+who+" for "+side::duration(ms/1000)+" ("+comment+")");
        if(!issuer_key.empty()) add_note(issuer_key,"Used "+mod+" on "+t.name+" ("+comment+")");
        log("MOD: "+printable(who)+" used "+mod+" on "+printable(t.name)+" for "+side::duration(ms/1000)+" ("+printable(comment)+")");
    }
    enforce(t,type,ms);
    return "Mod applied to "+t.name+" for "+side::duration(ms/1000)+" - "+std::to_string(minutes)+" minutes.  ("+comment+")";
}
// Ban, curse or tape keyed by user id for /nuke (owners may be offline accounts).
inline std::optional<Target> target_by_user_id(int32_t user) {
    for(const auto& o:side::online()) if(int32_t(o.s->user_id())==user) return Target{side::key_of(*o.s),side::real_name(*o.s),o};
    for(const auto& [name,account]:mock_auth_accounts()) if(int32_t(account.id)==user) return Target{"a:"+side::lower(account.name),account.name,std::nullopt};
    return std::nullopt;
}
// GameWorld::ApplyMassWorldBan: world-ban every non-mod except the caller.
inline unsigned mass_world_ban(const Session& caller) {
    unsigned n=0;
    std::vector<std::pair<ENetPeer*,Session*>> victims;
    side::each_player([&](ENetPeer* p,Session& s) { if(&s!=&caller && !is_mod(s)) victims.emplace_back(p,&s); });
    for(auto [peer,s]:victims) {
        side::world_say(caller.name+" `4world bans`` "+s->name+" from `w"+travel::world()+"``!");
        room().bans[int32_t(s->user_id())]=side::now_ms()+3600000;
        world_menu(peer,*s); ++n;
    }
    if(n>1) side::world_sfx("audio/repair.wav");
    return n;
}
inline long minutes_arg(const std::string& text) { return side::digits(text,7)?std::stol(text):-1; }

// Punish dialog (OnPunishDialog). Buttons convert to `setmod` bans: days + reason.
inline std::string punish_dialog(const Target& t) {
    const auto now=side::now_ms();
    std::string d="set_default_color|`o\nadd_label_with_icon|big|`wEditing "+t.name+"``|left|732|\n";
    d+="add_textbox|"+std::string(t.online?"`2Online`` in `5"+t.online->world+"``":"`4Offline``")+"|left|\n";
    if(auto ms=playmod_api::remaining_ms(t.key,playmod_api::ban,now)) d+="add_textbox|`4Banned`` "+side::duration(ms/1000)+"|left|\n";
    if(auto ms=playmod_api::remaining_ms(t.key,playmod_api::curse,now)) d+="add_textbox|`8Cursed`` "+side::duration(ms/1000)+"|left|\n";
    if(auto ms=playmod_api::remaining_ms(t.key,playmod_api::duct_tape,now)) d+="add_textbox|`7Taped`` "+side::duration(ms/1000)+"|left|\n";
    if(t.online) d+="add_button|warp|Warp To User (in `5"+t.online->world+"``)|noflags|0|0|\n";
    const auto found=notes.find(t.key);
    if(found==notes.end() || found->second.empty()) d+="add_textbox|No user notes yet.|left|\n";
    else { d+="add_textbox|Account notes:|left|\n"; for(const auto& n:found->second) d+="add_smalltext|"+n+"|left|\n"; }
    for(const char* preset:{"ban_14_dgh","ban_30_dgh","ban_60_dgh","ban_750_dgh","ban_750_badstuffonalts",
                            "ban_14_badstuffonalts","ban_750_hacker"})
        d+="add_button|"+std::string(preset)+"|"+preset+"|noflags|0|0|\n";
    d+="add_button|fban|Fake auto-ban (online only)|noflags|0|0|\nembed_data|target|"+t.name+"\nend_dialog|punish|Continue||\n";
    return d;
}

// /renameworld: move the room, its file and every player's world name.
inline std::string rename_world(const std::string& from,const std::string& to) {
    if(from=="TEST" || from.empty()) return "This world can't be renamed.";
    if(!travel::valid(to) || travel::minimum_level(to)) return "That isn't a valid world name.";
    if(travel::population.count(to) || worlds.rooms.count(to) || std::filesystem::exists(worlds.file(to)))
        return "A world with that name already exists.";
    auto node=worlds.rooms.extract(from);
    if(node.empty()) return "This world can't be renamed.";
    node.key()=to;
    worlds.rooms.insert(std::move(node));
    auto pop=travel::population[from]; travel::population.erase(from); travel::population[to]=pop;
    std::error_code error;
    if(std::filesystem::exists(worlds.file(from))) std::filesystem::rename(worlds.file(from),worlds.file(to),error);
    auto& moved=worlds.rooms.at(to); moved.dirty=true;
    for(auto& [peer,player]:moved.players) player->world_name=to;
    if(travel::current==from) travel::current=to;
    ratings::rename(from,to);
    for(auto& e:events::manager.active) if(e.world==from) e.world=to;
    if(auto bits=world_bits.extract(from); !bits.empty()) { bits.key()=to; world_bits.insert(std::move(bits)); }
    return "";
}

inline const char* mod_help=" /warp /warpto /curse /tape /tapecurse /info /infoex /remove /find /nick /invis /ghost /renameworld /banworld /boot"
    " /ban /warn /note /notes /punish /nuke /pnuke /massban /masscurse /masstape /massfreeze /masskick /mwb /pull /reports /unreport /magic"
    " /hourly /reloadworld /saveworld /killsomeghosts /phoenixcrown /checklove /defossil";
inline const char* smod_help=" /transferworld /give /setbit /unsetbit /setweather /resetworld /spawnevent /gimmegems /autoholiday /holiday";

// Returns true when the command was answered. Non-mods fall through to the
// player versions (ProcessSlashCommand order).
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text);
    std::string cmd; in>>cmd;
    cmd=side::lower(cmd);
    std::vector<std::string> args; for(std::string a;in>>a;) args.push_back(a);
    auto rest=[&](size_t from) { std::string r; for(size_t i=from;i<args.size();++i) r+=(i>from?" ":"")+args[i]; return r; };
    const auto key=side::key_of(s);
    if(test_server) {
        // Test-server-only commands of ProcessSlashCommand.
        if(cmd=="/makemeamod101") { settings[key]=(settings[key]&~smod_bit)|mod_bit; say(peer,"You're a mod now."); return true; }
        if(cmd=="/makemeasmod101") { settings[key]|=mod_bit|smod_bit; say(peer,"You're a super mod now."); return true; }
        if(cmd=="/makemeapeon") { settings[key]&=~(mod_bit|smod_bit); say(peer,"You're a peon now."); return true; }
        if(cmd=="/togglemod") { settings[key]^=mod_bit; say(peer,std::string("Mod ")+(settings[key]&mod_bit?"on.":"off.")); return true; }
    }
    if(!is_mod(s)) return false;
    if(cmd=="/help" || cmd=="/?") { say(peer,std::string(">> Mod commands:")+mod_help+(is_smod(s)?smod_help:"")); return false; }
    const auto world=travel::world();
    auto need_target=[&](const std::string& query)->std::optional<Target> {
        std::string error;
        auto t=resolve(query,error);
        if(!t) say(peer,error);
        return t;
    };
    static const std::map<std::string,std::pair<std::vector<uint16_t>,bool>> punishments={
        {"/ban",{{playmod_api::ban},false}},{"/pban",{{playmod_api::ban},true}},{"/aban",{{playmod_api::ban},false}},
        {"/curse",{{playmod_api::curse},false}},{"/pcurse",{{playmod_api::curse},true}},
        {"/tape",{{playmod_api::duct_tape},false}},{"/ptape",{{playmod_api::duct_tape},true}},
        {"/tapecurse",{{playmod_api::duct_tape,playmod_api::curse},false}},{"/ptapecurse",{{playmod_api::duct_tape,playmod_api::curse},true}}};
    if(auto p=punishments.find(cmd);p!=punishments.end()) {
        const long minutes=args.size()>=2?minutes_arg(args[1]):-1;
        if(args.size()<2 || minutes<0) { say(peer,"Usage: "+cmd+" <name> <minutes> <reason>  (0 minutes removes it)"); return true; }
        say(peer,"Working...");
        auto t=need_target(args[0]); if(!t) return true;
        if(t->online && is_smod(*t->online->s) && !is_smod(s)) { say(peer,"You somehow doubt that would be a good idea."); return true; }
        for(auto type:p->second.first) say(peer,apply(s.name,key,type,*t,minutes,p->second.second,rest(2),world));
        return true;
    }
    if(cmd=="/mute" || cmd=="/pmute") { say(peer,"Use /tape instead, get with the times, man."); return true; }
    if(cmd=="/warn") {
        if(args.size()<2) { say(peer,"Usage: /warn <name> <message>"); return true; }
        bool ambiguous=false; auto o=side::find_player(args[0],ambiguous);
        if(!o) { say(peer,"He doesn't seem to be online now."); return true; }
        side::notify(o->peer,"Warning from `4System``: "+rest(1),"audio/hub_open.wav","interface/atomic_button.rttex");
        add_note(side::key_of(*o->s),"Warned by "+s.name+": "+rest(1));
        log("MOD: "+printable(s.name)+" WARNED "+printable(o->s->name)+" -  "+printable(rest(1)));
        say(peer,"`6>>Sent warning to "+o->s->name+"``");
        return true;
    }
    if(cmd=="/note") {
        if(args.size()<2) { say(peer,"Usage: /note <name> <text>"); return true; }
        auto t=need_target(args[0]); if(!t) return true;
        add_note(t->key,s.name+": "+rest(1));
        log("MOD: "+printable(s.name)+" NOTED "+printable(t->name)+" -  "+printable(rest(1)));
        say(peer,"Note added to "+t->name+".");
        return true;
    }
    if(cmd=="/notes" || (cmd=="/undonote" && is_smod(s))) {
        if(args.empty()) { say(peer,"Usage: "+cmd+" <name>"); return true; }
        say(peer,"Getting notes...");
        auto t=need_target(args[0]); if(!t) return true;
        auto& list=notes[t->key];
        if(cmd=="/undonote") { if(list.empty()) say(peer,"No user notes yet."); else { list.pop_back(); say(peer,"Removed the last note."); } return true; }
        if(list.empty()) say(peer,"No user notes yet.");
        for(const auto& n:list) say(peer,n);
        return true;
    }
    if(cmd=="/punish") {
        if(args.empty()) { say(peer,"Usage: /punish <name>"); return true; }
        auto t=need_target(args[0]); if(!t) return true;
        social::dialog(peer,punish_dialog(*t));
        return true;
    }
    static const std::map<std::string,uint16_t> mass={{"/masstape",playmod_api::duct_tape},{"/massban",playmod_api::ban},
        {"/masscurse",playmod_api::curse},{"/massfreeze",playmod_api::freeze},{"/masskick",playmod_api::kick}};
    if(auto m=mass.find(cmd);m!=mass.end()) {
        const bool timed=m->second!=playmod_api::freeze && m->second!=playmod_api::kick;
        long minutes=timed?(args.empty()?-1:minutes_arg(args[0])):1;
        if(minutes<=0) { say(peer,"Error, you need to specify how many minutes.  mass* commands can't be used to remove things, only add."); return true; }
        minutes=std::min(minutes,7200L);
        const auto reason="Mass: "+rest(timed?1:0);
        std::vector<Target> victims;
        side::each_player([&](ENetPeer* p,Session& other) {
            if(&other!=&s && !is_mod(other)) victims.push_back({side::key_of(other),side::real_name(other),side::Online{p,&other,world}});
        });
        for(const auto& t:victims) apply(s.name,key,m->second,t,minutes,false,reason,world);
        say(peer,"Used "+std::string(playmod_api::name(m->second))+" on "+std::to_string(victims.size())+" people in "+world+" ("+reason+")");
        return true;
    }
    if(cmd=="/boot") {
        // Mods skip the owner checks of the player /ban (uncertain: the mod
        // /boot handler body was not traced separately).
        bool ambiguous=false; auto o=side::find_player(args.empty()?"":args[0],ambiguous);
        if(!o || o->world!=world || o->s==&s) { say(peer,"Usage: /boot <name of a player in this world>"); return true; }
        side::world_say(s.name+" `4world bans`` "+o->s->name+" from `w"+world+"``!");
        side::world_sfx("audio/repair.wav");
        room().bans[int32_t(o->s->user_id())]=side::now_ms()+3600000;
        world_menu(o->peer,*o->s);
        return true;
    }
    if(cmd=="/massworldban" || cmd=="/mwb") { say(peer,"World-banned "+std::to_string(mass_world_ban(s))+" people from "+world); return true; }
    if(cmd=="/banworld") {
        auto& bits=world_bits[world];
        if(bits.erase("nogo")) { say(peer,"World is now opened to players again."); return true; }
        bits.insert("nogo");
        say(peer,"World is now CLOSED to players.");
        mass_world_ban(s);
        ratings::clear(world,false);
        room().dirty=true;
        return true;
    }
    if(cmd=="/nuke" || cmd=="/pnuke" || cmd=="/casinoban" || cmd=="/pcasinoban") {
        const bool casino=cmd.find("casino")!=std::string::npos;
        long minutes=casino?80000:(args.empty()?-1:minutes_arg(args[0]));
        const auto note=casino?std::string("casino"):rest(1);
        if(minutes<1 || note.empty()) { say(peer,"Usage: "+cmd+" <bantime minutes> <note>"); return true; }
        std::set<int32_t> owners, admins;
        for(size_t i=0;i<room().game.foreground.size();++i) if(auto lock=room().game.lock_at(i)) {
            owners.insert(lock->owner);
            for(auto user:lock->access) admins.insert(user);
        }
        if(owners.empty()) { say(peer,"Used /nuke in an unlocked world. Assuming that's an accident and doing nothing!"); return true; }
        for(auto user:owners) if(auto t=target_by_user_id(user)) apply(s.name,key,playmod_api::ban,*t,minutes,false,note+" (owner of "+world+")",world);
        for(auto user:admins) if(!owners.count(user)) if(auto t=target_by_user_id(user)) apply(s.name,key,playmod_api::ban,*t,minutes,false,note+" (admin of "+world+")",world);
        if(casino) {
            const auto now=side::now_ms();
            std::vector<Target> players;
            side::each_player([&](ENetPeer* p,Session& other) {
                if(!is_mod(other) && &other!=&s && side::seconds_in_world(other,now)>2560) players.push_back({side::key_of(other),side::real_name(other),side::Online{p,&other,world}});
            });
            for(const auto& t:players) {
                say(t.online->peer,"`4NOTICE: You are being cursed for 8 hours for playing in a casino world. STAY AWAY from casinos!``");
                apply(s.name,key,playmod_api::curse,t,480,false,"playing casino "+world,world);
            }
        }
        mass_world_ban(s);
        world_bits[world].insert("nogo");
        ratings::clear(world,false);
        room().dirty=true;
        if(cmd[1]=='p') {
            side::global_say(">> `4"+world+" was nuked from orbit``. It's the only way to be sure. Play nice, everybody!");
            for(const auto& o:side::online()) side::sfx(o.peer,"audio/bigboom.wav");
        }
        say(peer,"World nuked.");
        return true;
    }
    if(cmd=="/pull") {
        if(args.empty()) { say(peer,"Usage: /pull <name>"); return true; }
        bool ambiguous=false; auto o=side::find_player(args[0],ambiguous);
        if(!o) { say(peer,"No one online starting with that, or the ID# seems bad."); return true; }
        if(o->s==&s) { say(peer,"You can't do that to yourself."); return true; }
        if(is_smod(*o->s)) { say(peer,"`4One does not simply `w'pull'`` an admin.``"); return true; }
        const float x=s.x, y=s.y;
        modern_trade::finish(o->peer,"Trade canceled.");
        // The target is moved into the caller's world (EnterLocalWorld), then to the caller.
        if(o->world!=world) { transfer(o->peer,*o->s,world,""); worlds.select(world); }
        o->s->x=x; o->s->y=y; o->s->movement.clear();
        broadcast_target(o->s->id,{V::str("OnSetPos"),V::vec2(x,y)});
        side::overlay(o->peer,"You were summoned by a mod");
        if(!(bits(*o->s)&invisible_bit)) side::each_player([&](ENetPeer* p,Session&) { side::effect(p,4,x+10,y+15); });
        log("MOD: "+printable(s.name)+" pulled "+printable(o->s->name));
        return true;
    }
    if(cmd=="/warpto") {
        if(args.empty()) { say(peer,"Usage: /warpto <name>"); return true; }
        bool ambiguous=false; auto o=side::find_player(args[0],ambiguous);
        if(!o) { say(peer,"No one online starting with that, or the ID# seems bad."); return true; }
        const float x=o->s->x, y=o->s->y; const auto target_world=o->world;
        say(peer,"Warping to "+o->s->name+"...");
        if(target_world!=world) transfer(peer,s,target_world,"");
        s.x=x; s.y=y; s.movement.clear();
        broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(x,y)});
        return true;
    }
    if(cmd=="/warp") {
        if(args.size()!=1) { say(peer,"Usage: /warp <WORLD[:door]>"); return true; }
        auto target=social::upper(args[0]); std::string door;
        if(auto colon=target.find(':');colon!=std::string::npos) { door=target.substr(colon+1); target=target.substr(0,colon); }
        if(!travel::valid(target)) { say(peer,"That isn't a valid world name."); return true; }
        // The reference freezes the mod until the join completes; this server
        // has no confirmed unfreeze on spawn, so no freeze is sent.
        say(peer,"Warping to world "+target);
        transfer(peer,s,target,door);
        return true;
    }
    if(cmd=="/warptolock") {
        auto lock=room().game.world_lock();
        if(!lock) { say(peer,"This world has no world lock."); return true; }
        s.x=float(*lock%100*32); s.y=float(*lock/100*32); s.movement.clear();
        broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)});
        say(peer,"Poof!");
        return true;
    }
    if(cmd=="/invis") {
        auto& b=settings[key]; b^=invisible_bit;
        const bool on=b&invisible_bit;
        // OnBroadcastInvisState; the 5.63 callback name is assumed to be OnInvis.
        side::each_player([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnInvis"),V::sint(on?1:0)}); });
        say(peer,on?"You are now invisible.":"You are now visible.");
        return true;
    }
    if(cmd=="/ghost") {
        const auto now=side::now_ms();
        if(playmod_api::remove(key,playmod_api::ghost)) say(peer,"Ghost mode disabled.");
        else { playmod_api::apply(key,playmod_api::ghost,uint64_t(max_minutes)*60000,now,"ghost",s.name); say(peer,"Ghost mode enabled."); }
        return true; // the 5.63 character-state bit for noclip is not confirmed, so no packet is sent
    }
    if(cmd=="/nick") {
        const auto real=side::real_name(s);
        std::string nick=args.empty()?"":args[0];
        if(nick.empty() || nick[0]=='@') {
            if(!nick.empty()) say(peer,"@ detected, changing back to real mod name!");
            side::real_names().erase(s.id); s.name=real;
        } else if(nick.size()<3) { say(peer,"Desired nick is too short."); return true; }
        else if(nick.size()>20) { say(peer,"Desired nick is too long."); return true; }
        else if(!valid_grow_name(nick)) { say(peer,"That name is reserved!"); return true; }
        else { side::real_names()[s.id]=real; s.name=nick; }
        side::each_player([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnNameChanged"),V::str(legendary::shown_name(s))}); });
        log("MOD: "+printable(real)+" changed name to "+printable(s.name));
        return true;
    }
    if(cmd=="/info" || cmd=="/infoex" || cmd=="/playerreport") {
        if(args.empty()) { say(peer,"Usage: "+cmd+" <name>"); return true; }
        say(peer,"Working...");
        auto t=need_target(args[0]); if(!t) return true;
        const auto now=side::now_ms();
        say(peer,"`oInfo for `w"+t->name+"`` ("+t->key+")");
        if(t->online) {
            const auto& o=*t->online->s;
            say(peer,"Online in `5"+t->online->world+"`` as "+o.name+", user ID "+std::to_string(o.user_id())+", level "+std::to_string(o.level)
                +", "+std::to_string(o.mock_gems)+" gems, "+std::to_string(o.inventory.items.size()+(o.inventory.dirt?1:0))+" item stacks.");
        } else say(peer,"Offline.");
        for(uint16_t type:{playmod_api::ban,playmod_api::curse,playmod_api::duct_tape,playmod_api::freeze})
            if(auto ms=playmod_api::remaining_ms(t->key,type,now)) say(peer,std::string(playmod_api::name(type))+": "+side::duration(ms/1000)+" left");
        auto b=settings.count(t->key)?settings[t->key]:0;
        if(b&smod_bit) say(peer,"Flags: smod"); else if(b&mod_bit) say(peer,"Flags: mod");
        say(peer,std::to_string(notes[t->key].size())+" account notes.");
        return true;
    }
    if(cmd=="/find" && !args.empty()) {
        // AdminShared::FindPlayer. Without a player match, the item search runs.
        const auto needle=side::lower(rest(0));
        std::string found;
        for(const auto& o:side::online())
            if(side::lower(o.s->name).find(needle)!=std::string::npos) found+=(found.empty()?"":", ")+o.s->name+" ("+o.world+")";
        if(found.empty()) return false;
        say(peer,"Players: "+found);
        return true;
    }
    if(cmd=="/remove") {
        if(args.size()<3 || !side::digits(args[1],3)) { say(peer,"Usage: /remove <name> <count> <item id>"); return true; }
        bool ambiguous=false; auto o=side::find_player(args[0],ambiguous);
        if(!o) { say(peer,"He doesn't seem to be online now."); return true; }
        if(!side::digits(args[2],5)) { say(peer,"Usage: /remove <name> <count> <item id>"); return true; }
        const auto id=uint16_t(std::stoul(args[2]));
        const unsigned want=unsigned(std::stoul(args[1])), have=o->s->inventory.quantity(id);
        const unsigned n=std::min(want,have);
        if(n && o->s->inventory.remove(id,n)) side::send_inventory(o->peer,*o->s);
        say(peer,"Removed "+std::to_string(n)+" "+side::item_name(id)+" from "+o->s->name+".");
        return true;
    }
    if(cmd=="/renameworld") {
        if(args.size()!=1) { say(peer,"Usage: /renameworld <NewName>"); return true; }
        const auto to=social::upper(args[0]);
        log("MOD: "+printable(s.name)+" RENAME WORLD (or tried):"+world+" to "+printable(to));
        const auto error=rename_world(world,to);
        if(!error.empty()) { say(peer,error); return true; }
        add_note(key,"Renamed world "+world+" to "+to);
        side::world_say("This world has just been renamed to `5"+to+"``");
        return true;
    }
    if(cmd=="/reports") { social::dialog(peer,ratings::reports_dialog()); return true; }
    if(cmd=="/unreport") { ratings::clear(world,true); say(peer,"Removed all reports on this world."); return true; }
    if(cmd=="/magic") {
        side::each_player([&](ENetPeer* p,Session&) {
            for(int i=0;i<20;++i) side::effect(p,side::random_range(1,40),s.x+10+float(side::random_range(-64,65)),s.y+15+float(side::random_range(-64,65)));
            side::sfx(p,"audio/magic.wav");
        });
        say(peer,"You cast a spell!");
        return true;
    }
    if(!is_smod(s)) return false;
    // ---------------- SMOD (reconstructed from the help line and string table).
    if(cmd=="/give" && args.size()==3) {
        if(!side::digits(args[1],3) || !side::digits(args[2],5)) { say(peer,"Error.  Example: /give <user name/ID> <count of items> <item name or id>"); return true; }
        bool ambiguous=false; auto o=side::find_player(args[0],ambiguous);
        if(!o) { say(peer,"Error.  Example: /give <user name/ID> <count of items> <item name or id>"); return true; }
        const auto id=uint16_t(std::stoul(args[2])); const unsigned n=unsigned(std::stoul(args[1]));
        if(!id || id>=worlds.base.item_actions.size() || !n || n>200 || !o->s->inventory.add(id,n)) { say(peer,"Couldn't give that."); return true; }
        side::send_inventory(o->peer,*o->s);
        say(o->peer,"Given `w"+std::to_string(n)+" "+side::item_name(id)+"``. Rarity: `w"+std::to_string(worlds.base.rarity_of(id))+"``");
        log("SYS: Gave "+printable(o->s->name)+" "+std::to_string(n)+" (tried "+std::to_string(n)+") "+side::item_name(id));
        say(peer,"Gave "+std::to_string(n)+" "+side::item_name(id)+" to "+o->s->name+".");
        return true;
    }
    if(cmd=="/setbit" || cmd=="/unsetbit") {
        static const std::set<std::string> known={"nolocks","immune","norank","noevents","nogo"};
        if(args.size()!=1 || !known.count(args[0])) { say(peer,"Usage: "+cmd+" <nolocks|immune|norank|noevents|nogo>"); return true; }
        if(cmd=="/setbit") world_bits[world].insert(args[0]); else world_bits[world].erase(args[0]);
        say(peer,"World bit set.");
        return true;
    }
    if(cmd=="/setweather") {
        if(args.size()!=1 || !side::digits(args[0],3) || std::stoi(args[0])>255) { say(peer,"Usage: /setweather <num>"); return true; }
        room().game.weather=uint16_t(std::stoi(args[0])); room().dirty=true;
        side::each_player([&](ENetPeer* p,Session&) { call(p,{V::str("OnSetBaseWeather"),V::sint(room().game.weather)}); });
        say(peer,"Base weather on this world set to "+args[0]);
        return true;
    }
    if(cmd=="/gimmegems") { side::add_gems(peer,s,100000); say(peer,"Dished out 100,000 gems."); return true; }
    if(cmd=="/transferworld") {
        if(args.size()!=1) { say(peer,"Usage: /transferworld <name>"); return true; }
        bool ambiguous=false; auto o=side::find_player(args[0],ambiguous);
        if(!o) { say(peer,"He doesn't seem to be online now."); return true; }
        auto& game=room().game;
        for(size_t i=0;i<game.foreground.size();++i) if(auto lock=game.lock_at(i)) {
            game.set_lock(i,game.foreground[i],int32_t(o->s->user_id()),lock->access,lock->public_access);
            side::world_packet(game.lock_update(i));
        }
        room().dirty=true;
        log("ULTRAMOD: "+printable(s.name)+" transferred "+world+" to "+printable(o->s->name));
        say(peer,"Ok, all locks on this world transferred to "+o->s->name);
        return true;
    }
    if(cmd=="/resetworld") {
        if(world=="TEST") { say(peer,"The fixture world can't be reset."); return true; }
        room().game.generate_default(); room().specials.clear(); room().dirty=true;
        std::vector<std::pair<ENetPeer*,Session*>> everyone;
        side::each_player([&](ENetPeer* p,Session& other) { everyone.emplace_back(p,&other); });
        for(auto [p,other]:everyone) { say(p,"Terraforming world..."); world_menu(p,*other); }
        return true;
    }
    return false;
}
} // namespace moderation
