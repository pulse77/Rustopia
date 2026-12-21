// SPDX-License-Identifier: MIT
// Challenge Timer (item type 85) and the Challenge Start/End Flags (type 86).
// Include after dialogs.hpp and side_systems.hpp.
#pragma once
namespace challenge_timer {
using namespace dialogs;
constexpr uint16_t timer_item=3804, start_flag=3806, end_flag=3808, world_key=1424;
constexpr int max_stock=20000;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {timer_item,"Challenge Timer"},{start_flag,"Challenge Start Flag"},{end_flag,"Challenge End Flag"},{world_key,"World Key"},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names) if(id>=names.size() || names[id]!=name) {
        log("CATALOG challenge id "+std::to_string(id)+" is not "+name); ++bad;
    }
    return bad;
}
// Server-side half of TileExtra type 45 (Init @007957d0: disabled, everything else 0).
// The 5.63 network form of the extra has no payload, so none of this reaches clients.
struct Timer { std::string id; int seconds=0, per_win=0, stock=0; uint16_t prize=0; bool death=false, disabled=true; };
inline std::map<std::string,std::map<unsigned,Timer>> timers;
struct Run { std::string world; unsigned index=0; uint64_t start=0; };
inline std::map<uint32_t,Run> runs;                       // GameClient +0x808/+0x810, by net id
inline Timer& timer(unsigned index) { return timers[travel::world()][index]; }
inline bool is_timer(unsigned index) { return index<6000 && item_action(room().game.foreground[index])==85; }
inline int entrants(unsigned index) {
    int n=0;
    for(const auto& [id,run]:runs) n+=run.world==travel::world() && run.index==index;
    return n;
}
// ClientDialog::ChallengeFlagsExist @00695cd0: bit 1 start, bit 2 end; -1/-2 = more than one.
inline int flags_exist(const std::string& id) {
    int found=0;
    for(unsigned i=0;i<6000;++i) {
        const auto fg=room().game.foreground[i];
        if(fg!=start_flag && fg!=end_flag) continue;
        const auto info=room().specials.find(i);
        if((info==room().specials.end()?std::string():info->second.id)!=id) continue;
        const int bit=fg==start_flag?1:2;
        if(found&bit) return -bit;
        found|=bit;
    }
    return found;
}
inline std::optional<unsigned> flag_tile(uint16_t item,const std::string& id) {
    for(const auto& [i,info]:room().specials) if(i<6000 && room().game.foreground[i]==item && info.id==id) return i;
    return {};
}
inline bool playable(const Timer& t) {
    return !t.id.empty() && t.seconds>=10 && t.stock && t.stock>=t.per_win && t.prize && t.per_win && !t.disabled && flags_exist(t.id)==3;
}
inline void move_to(ENetPeer* peer,Session& s,unsigned index) {
    s.x=float(index%100*32); s.y=float(index/100*32); s.movement.clear();
    session_rules::motion.erase(&s);
    broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)});
    (void)peer;
}
inline void respawn_at(ENetPeer* peer,Session& s,unsigned index) {
    s.checkpoint=index;
    call_target(peer,s.id,{V::str("SetRespawnPos"),V::uint(index)});
}
// BroadcastPlayPositioned: heard at the player's position by the whole world.
inline void sound_at(const Session& s,const std::string& file) {
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED)
        call_target(other,s.id,{V::str("OnPlayPositioned"),V::str(file)});
}
// GameClient::ChallengeTimerFail @00538a20.
enum Reason { out_of_time=0, died=1, cancelled=2, no_prizes=3, modified=4 };
inline void fail(ENetPeer* peer,Session& s,int reason) {
    const auto found=runs.find(s.id);
    if(found==runs.end()) return;
    const auto index=found->second.index;
    runs.erase(found);
    move_to(peer,s,index);
    respawn_at(peer,s,unsigned(room().game.main_door()));
    call_target(peer,s.id,{V::str("OnCountdownEnd")});
    sound_at(s,"audio/race_end.wav");
    static const char* const text[]={"You ran out of time!","No dying allowed in this challenge!","The challenge was cancelled!",
        "The Challenge Timer ran out of prizes!","The Challenge Timer was modified, ask the owner about it!"};
    if(room().game.foreground[index]!=timer_item) bubble(peer,s,"The Challenge Timer was destroyed!");
    else if(reason>=0 && reason<=4) bubble(peer,s,text[reason]);
}
// GameWorld::AllFailChallenge @0058bb00.
inline bool all_fail(unsigned index,int reason) {
    std::vector<std::pair<ENetPeer*,Session*>> losers;
    for(const auto& [peer,s]:room().players) if(const auto r=runs.find(s->id); r!=runs.end() && r->second.world==travel::world() && r->second.index==index)
        losers.emplace_back(peer,s);
    for(const auto& [peer,s]:losers) fail(peer,*s,reason);
    return !losers.empty();
}
// GameClient::StartChallengeTimer @00533370.
inline void start(ENetPeer* peer,Session& s,unsigned index) {
    if(runs.count(s.id)) { bubble(peer,s,"Finish the challenge you're already doing first!"); return; }
    if(room().game.foreground[index]!=timer_item) return;
    const auto t=timer(index);
    if(!playable(t)) return;
    if(!room().game.world_lock()) { bubble(peer,s,"`5Challenge Timers`` can only be used in World Locked worlds!"); return; }
    runs[s.id]={travel::world(),index,side::now_ms()};
    call_target(peer,s.id,{V::str("OnCountdownStart"),V::uint(uint32_t(t.seconds)),V::sint(-1)});
    sound_at(s,"audio/race_start.wav");
    const auto from=flag_tile(start_flag,t.id), to=flag_tile(end_flag,t.id);
    if(from) { respawn_at(peer,s,*from); move_to(peer,s,*from); }
    if(from && to) call_target(peer,s.id,{V::str("OnChallengeFlags"),V::sint(int32_t(*from)),V::sint(int32_t(*to))});
    bubble(peer,s,"`9You have "+playmod_manager::time_left(uint32_t(t.seconds))+" to reach the Challenge End Flag, to win ```2"
        +std::to_string(t.per_win)+" "+side::item_name(t.prize)+"``!");
    side::sfx(peer,"audio/race_start.wav");
}
// GameWorld::GiveItemOrDropIfCant @00599cc0: fills the backpack stack, drops the rest at the tile.
inline int give_or_drop(ENetPeer* peer,Session& s,uint16_t item,int amount,unsigned index) {
    int kept=0;
    while(kept<amount && s.inventory.add(item,1)) ++kept;
    if(kept) send_inventory(peer,s);
    if(kept<amount) {
        gameplay::Result r;
        room().game.spawn_scattered(r,int(index%100),int(index/100),item,unsigned(amount-kept));
        broadcast(r.packets);
    }
    return amount-kept;
}
// GameClient::ChallengeTimerWin @00539030.
inline void win(ENetPeer* peer,Session& s) {
    const auto found=runs.find(s.id);
    if(found==runs.end()) return;
    const auto run=found->second;
    move_to(peer,s,run.index);
    respawn_at(peer,s,unsigned(room().game.main_door()));
    if(room().game.foreground[run.index]==timer_item) {
        const auto taken=uint32_t((side::now_ms()-run.start)/1000);
        world_say(s.name+" finished a challenge in "+playmod_manager::time_left(taken)+"!");
        auto& t=timer(run.index);
        // The reference returns here with the run still active, so the clock keeps going.
        if(!t.prize || t.per_win<1 || t.stock<t.per_win) { bubble(peer,s,"The prizes are all gone, sorry!"); return; }
        const auto amount=t.per_win;
        const auto prize=t.prize;
        const auto dropped=give_or_drop(peer,s,prize,amount,run.index);
        auto text="You won `2"+std::to_string(amount)+" "+side::item_name(prize)+"``";
        if(dropped && dropped<amount) text+=", but you could only carry "+std::to_string(amount-dropped)+" of them!";
        else text+="!";
        bubble(peer,s,text);
        if(dropped<amount) {
            // ThrowItemAtPlayerFromPosition @00587430: subtype 19 kind 5, target at +4, position at +0x18.
            auto b=wire::update(19,{},int32_t(s.id),0);
            b[7]=5; wire::put32(b,8,s.id);
            wire::put_float(b,28,float(run.index%100*32+16)); wire::put_float(b,32,float(run.index/100*32+16));
            wire::put32(b,48,prize); wire::put32(b,52,uint32_t(amount-dropped));
            side::world_packet(b);
        }
        log(s.name+" chalwon in "+std::to_string(taken)+"s, got "+std::to_string(amount)+" "+side::item_name(prize)+" ("
            +std::to_string(dropped)+" dropped) in "+travel::world());
        t.stock-=amount;
        room().dirty=true;
        runs.erase(s.id);
        if(t.stock<amount && all_fail(run.index,no_prizes)) world_say("The Challenge Timer ran out of prizes, so all remaining players lose!");
    } else bubble(peer,s,"The Challenge Timer was destroyed!");
    runs.erase(s.id);
    side::sfx(peer,"audio/race_end.wav");
    call_target(peer,s.id,{V::str("OnCountdownEnd")});
    sound_at(s,"audio/race_end.wav");
}
inline bool access(const Session& s,unsigned index) { return room().game.can_edit(index,int32_t(s.user_id())) || moderation::is_mod(s); }
inline std::string header(unsigned index) {
    const auto id=room().game.foreground[index];
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+side::item_name(id)+"``|left|"+std::to_string(id)+"|\n"+embed_tile(index);
}
// Free backpack room for one item (PlayerItems::CanFitItem).
inline int room_for(const Session& s,uint16_t item) {
    if(!item) return 0;
    auto copy=s.inventory;
    int n=0;
    while(copy.add(item,1)) ++n;
    return n;
}
// ClientDialog::OnRequestChallengeTimerDialog @006acd60.
inline std::string script(const Session& s,unsigned index) {
    const auto& t=timer(index);
    auto out=header(index);
    const auto players="There are currently "+std::to_string(entrants(index))+" players in the challenge.|left|\n";
    if(!access(s,index)) {
        if(!playable(t)) return out+"add_label|small|This challenge is currently disabled!|left|\nend_dialog|chal_edit|Okay||\n";
        out+="add_label|small|Get from the Start Flag to the End Flag in less than `2"+playmod_manager::time_left(uint32_t(t.seconds))
            +"``, and you will win `2"+std::to_string(t.per_win)+" "+side::item_name(t.prize)+"``!|left|\n";
        if(t.death) out+="add_smalltext|Be careful: `4You lose immediately if you die!``|left|\n";
        const auto wins=t.stock/t.per_win;
        out+="add_smalltext|There are enough prizes for "+std::to_string(wins)+" player"+(wins>1?"s":"")
            +" to complete this challenge. If the prizes run out, everybody remaining loses immediately. "+players;
        if(crafting::supporter(s)) return out+"end_dialog|chal_edit|Nevermind|Take the Challenge!|\n";
        // GetSupporterMessage(true) @005d8130 names Tapjoy offers and is kept as recovered.
        return out+"add_smalltext|`4Sorry, only Supporters may enter Challenges.`` To become a `5Supporter``, purchase Gems (or earn `57,000`` "
            "Gems through `5Tapjoy`` offers) - you'll get new skin colors, the `5Recycle`` tool, and more!|\nend_dialog|chal_edit|Ah, Boo||\n";
    }
    const int flags=t.id.empty()?0:flags_exist(t.id);
    std::string why;
    if(t.id.empty()) why="you haven't set an ID.";
    else if(t.seconds<10) why="you haven't set a valid time.";
    else if(!t.per_win) why="you are awarding 0 prizes per win.";
    else if(!t.prize || t.stock<1 || t.stock>max_stock) why="you have no prizes in stock.";
    else if(t.stock<t.per_win) why="you don't have enough prizes for anyone to win.";
    else if(flags>=0 && flags<3) why="you haven't placed a Challenge Start Flag and Challenge End Flag with the same ID as this Timer.";
    else if(flags==-1) why="you have too many Challenge Start Flags with the same ID as this Timer.";
    else if(flags==-2) why="you have too many Challenge End Flags with the same ID as this Timer.";
    else if(t.disabled) why="you set it to be!";
    if(why.empty()) out+="add_button|tryself|`2Try the challenge myself!``|noflags|0|0|\nadd_smalltext|"+players;
    else out+="add_label|small|`4This Challenge is currently disabled because "+why+"``|left|\n";
    out+="add_text_input|chalid|ID|"+t.id+"|128|\nadd_text_input|chaltime|Time Limit (sec)|"+std::to_string(t.seconds)+"|8|\n";
    if(t.stock>=1 && t.stock<=max_stock && t.prize) {
        out+="add_label|small|Prize Bank: "+std::to_string(t.stock)+" "+side::item_name(t.prize)+"|left|\n";
        if(const auto held=s.inventory.quantity(t.prize)) out+="add_button|stock|Add more prizes (you are holding "+std::to_string(held)+")|noflags|0|0|\n";
        const auto fits=room_for(s,t.prize);
        if(fits<1) out+="add_label|small|(You need more inventory space to withdraw the prizes)|left|\n";
        else if(fits<t.stock) out+="add_button|emptyprize|Withdraw "+std::to_string(fits)+" prizes|noflags|0|0|\n";
        else out+="add_button|emptyprize|Withdraw all prizes|noflags|0|0|\n";
    } else out+="add_label|small|Prize Bank is empty.|left|\nadd_item_picker|putprize|Load prize|Select an item to use as a prize|\n";
    return out+"add_text_input|prizeamt|Prizes per win|"+std::to_string(t.per_win)+"|3|\nadd_checkbox|chk_death|Dying fails the challenge|"
        +(t.death?"1":"0")+"\nadd_checkbox|chk_disable|Disable challenge|"+(t.disabled?"1":"0")+"\nend_dialog|chal_edit|Cancel|Update|\n";
}
// The refusals and the confirmation shared by "putprize" and "stock".
inline void offer(ENetPeer* peer,Session& s,unsigned index,uint16_t item) {
    const auto& t=timer(index);
    const int held=int(s.inventory.quantity(item));
    if(!held) { bubble(peer,s,"You don't have that."); return; }
    if(room().game.flags_of(item)&gameplay::World::untradeable) { bubble(peer,s,"You can't award untradeable items."); return; }
    if(item_action(item)==64) { bubble(peer,s,"Fish would die in there!"); return; }
    if(item==world_key) { bubble(peer,s,"No sir."); return; }
    if(t.stock>=max_stock) { bubble(peer,s,"There's no more room in there!"); return; }
    const auto count=std::to_string(std::min(held,max_stock-t.stock)), name=side::item_name(item);
    show(peer,header(index)+"add_textbox|Are you sure you want to put all of your "+name+" into the Challenge Timer?|left|\n"
        "add_textbox|This will remove `4"+count+" "+name+"`` from your inventory.|left|\nembed_data|addprize|"+std::to_string(item)
        +"|\nembed_data|addprizenum|"+count+"|\nend_dialog|chal_edit|No|Yes|\n");
}
// ClientDialog::HandleChallengeTimerDialog @006a95c0.
inline bool reply(ENetPeer* peer,Session& s,const Fields& f) {
    if(value(f,"action")!="dialog_return" || value(f,"dialog_name")!="chal_edit") return false;
    const auto at=tile_from(s,f);
    if(!at || !is_timer(*at)) return true;
    const auto index=*at;
    const auto button=value(f,"buttonClicked");
    auto& t=timer(index);
    if(button=="tryself" || !access(s,index)) {
        if(!playable(t)) bubble(peer,s,"This challenge is disabled!");
        else if(!crafting::supporter(s) && !access(s,index)) bubble(peer,s,"Sorry, only Supporters can enter Challenges!");
        else start(peer,s,index);
        return true;
    }
    auto number=[&](const char* key,int missing) {
        long long n=0;
        return integer(value(f,key),n)?int(std::clamp<long long>(n,INT32_MIN,INT32_MAX)):missing;
    };
    const int add=number("addprize",0), amount=number("addprizenum",0);
    if(add>0 && add<65536 && amount>0) {
        const auto item=uint16_t(add);
        if(int(s.inventory.quantity(item))<amount || (t.prize && t.stock && t.prize!=item) || t.stock>=max_stock) return true;
        // The offer's refusals again: the reference trusts the embedded id here [S].
        if((room().game.flags_of(item)&gameplay::World::untradeable) || item_action(item)==64 || item==world_key) return true;
        if(!s.inventory.remove(item,unsigned(amount))) return true;
        t.stock+=amount; t.prize=item; room().dirty=true;
        send_inventory(peer,s);
        bubble(peer,s,"Placed `2"+std::to_string(amount)+" "+side::item_name(item)+"`` as prizes in your Challenge Timer.");
        return true;
    }
    auto id=strip_colors(strip_dangerous(upper(value(f,"chalid"))));
    if(id.size()>=12) { bubble(peer,s,"That ID is too long!"); return true; }
    t.id=id; // The SwearFilter replacement id "WALT" needs the word list, which this server does not have.
    t.seconds=std::clamp(number("chaltime",-1),10,7200);
    t.per_win=std::clamp(number("prizeamt",-1),1,200);
    room().dirty=true;
    const int put=number("putprize",-1);
    if(put>0 && put<65536) {
        if(t.stock>0 && t.prize) bubble(peer,s,"Empty the prize bank before adding new ones!");
        else offer(peer,s,index,uint16_t(put));
    } else if(button=="stock") {
        if(t.stock<1 || !t.prize) bubble(peer,s,"The prize bank is empty, select a new item to put in as a prize.");
        else offer(peer,s,index,t.prize);
    } else if(button=="emptyprize") {
        if(t.stock<1 || !t.prize) bubble(peer,s,"Nothing to withdraw!");
        else {
            const auto item=t.prize;
            const int n=std::min(room_for(s,item),t.stock);
            if(n>0) s.inventory.add(item,unsigned(n));
            t.stock-=n;
            send_inventory(peer,s);
            bubble(peer,s,"Withdrew "+std::to_string(n)+" "+side::item_name(item)+" from the Challenge Timer prize bank.");
            if(t.stock<1) t.prize=0;
        }
    }
    t.death=value(f,"chk_death")=="1";
    t.disabled=value(f,"chk_disable")=="1";
    if(!playable(t) && all_fail(index,modified)) world_say(s.name+" modified the Challenge Timer, kicking all players out of the challenge!");
    return true;
}
// Wrench on a timer, and the punch checks. Flags open the sign dialog (tile_dialogs.hpp).
struct Punched { std::string world; unsigned index=6000; std::string id; };
inline Punched punched;
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || s.respawn_at) return false;
    const auto index=unsigned(y*100+x);
    const auto fg=room().game.foreground[index];
    if(tool==32 && is_timer(index)) {
        if(lock_reach(s,int(x),int(y))) show(peer,script(s,index));
        return true;
    }
    if(tool!=18) return false;
    if(fg==start_flag || fg==end_flag) {
        const auto info=room().specials.find(index);
        punched={travel::world(),index,info==room().specials.end()?std::string():info->second.id};
    }
    // HandleTileChangeRequest 005b3c49. The reference checks on the breaking hit; here every punch refuses [S].
    if(fg==timer_item && room().game.can_edit(index,int32_t(s.user_id())) && (timer(index).stock>0 || timer(index).prize)) {
        bubble(peer,s,"Remove the prizes before smashing!");
        room().game.damage.erase(index);
        send_bytes(peer,room().game.lock_update(index));
        return true;
    }
    return false;
}
// HandleTileChangeRequest 005b3ca4: a broken flag ends the challenge of every timer with its id.
inline void after_edit(Session& s,const gameplay::Result& r) {
    if(r.broken_index<0) return;
    const auto index=unsigned(r.broken_index);
    if(r.broken==timer_item) { timers[travel::world()].erase(index); return; } // runners fail in tick()
    if((r.broken!=start_flag && r.broken!=end_flag) || punched.world!=travel::world() || punched.index!=index) return;
    const auto known=timers.find(travel::world());
    if(known==timers.end()) return;
    std::vector<unsigned> hit;
    for(const auto& [i,t]:known->second) if(room().game.foreground[i]==timer_item && t.id==punched.id) hit.push_back(i);
    for(const auto i:hit) if(all_fail(i,modified))
        world_say(s.name+" broke a Challenge Flag, so all players are kicked out of the challenge!");
}
// HandleTileActivateRequest @00598450: touching any End Flag finishes the run.
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(x>=100 || y>=60 || s.respawn_at || !within_reach(s,int(x),int(y)) || room().game.foreground[y*100+x]!=end_flag) return false;
    win(peer,s);
    return true;
}
// GameClient::UpdateChallengeTimer @00538f80, for the players of the selected room.
inline void tick(uint64_t now) {
    if(runs.empty()) return;
    const auto players=room().players;
    for(const auto& [peer,s]:players) {
        const auto found=runs.find(s->id);
        if(found==runs.end()) continue;
        const auto run=found->second;
        if(run.world!=travel::world()) { runs.erase(found); continue; }
        if(room().game.foreground[run.index]!=timer_item) { fail(peer,*s,cancelled); continue; }
        const auto& t=timer(run.index);
        if(uint64_t(t.seconds)<(now-run.start)/1000) fail(peer,*s,out_of_time);
        else if(s->respawn_at && t.death) { fail(peer,*s,died); }
    }
}
// GameWorld::RemoveClient @005a1630 calls ChallengeTimerFail(5): no text, and the run is over.
inline void left(const Session& s) { runs.erase(s.id); }

// World-file section (persistence.hpp).
inline bool saved(const std::string& world) { const auto i=timers.find(world); return i!=timers.end() && !i->second.empty(); }
inline void write(wire::Writer& out,const std::string& world) {
    const auto& all=timers.at(world);
    out.u32(uint32_t(all.size()));
    for(const auto& [index,t]:all) {
        out.u16(uint16_t(index)); out.str16(t.id); out.u32(uint32_t(t.seconds)); out.u32(uint32_t(t.per_win));
        out.u32(uint32_t(t.stock)); out.u16(t.prize); out.u8(uint8_t((t.death?2:0)|(t.disabled?1:0)));
    }
}
inline std::map<unsigned,Timer> read(wire::Reader& in) {
    auto check=[](bool ok) { if(!ok) throw std::runtime_error("invalid saved challenge timer"); };
    std::map<unsigned,Timer> all;
    for(auto n=in.u32();n;--n) {
        const auto index=in.u16(); check(index<6000);
        Timer t; t.id=in.str16(); t.seconds=int(in.u32()); t.per_win=int(in.u32()); t.stock=int(in.u32()); t.prize=in.u16();
        const auto bits=in.u8();
        check(t.seconds>=0 && t.seconds<=7200 && t.per_win>=0 && t.per_win<=200 && t.stock>=0 && t.stock<=max_stock && bits<=3);
        t.death=(bits&2)!=0; t.disabled=bits&1;
        check(all.emplace(index,std::move(t)).second);
    }
    return all;
}
}
