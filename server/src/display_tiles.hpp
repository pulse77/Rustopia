// SPDX-License-Identifier: MIT
// Display tiles: mannequins, Phone Booths (dressup), the Golden Ticket Booth,
// Achievement Blocks, portraits, the Art Canvas, fish tanks and mounts, Solar
// Collectors, Spotlights, Audio Racks and Display Shelves. Rules cite the historical server export;
// contents live in the tile extras, in the layouts client/src/modern_extra.rs parses.
#pragma once
namespace displays {
using namespace dialogs;
constexpr uint16_t ticket_booth=1902, golden_ticket=1898, savings_ring=3140, achievement_block=982, spotlight=2646;
constexpr uint16_t tank_port=3002, fish_tank=3004, solar_collector=3078, dark_wall=3556;
constexpr uint16_t varnish=3492, buckets[]={3478,3480,3482,3484,3486,3488,3490};
constexpr uint16_t spotlight_mod=107;
constexpr uint8_t stat_ticket_credit=0x72, blank_design=0x7f;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {ticket_booth,"Golden Ticket Booth"},{golden_ticket,"Golden Ticket"},{savings_ring,"Ring Of Savings"},{achievement_block,"Achievement Block"},
    {spotlight,"Spotlight"},{tank_port,"Fish Tank Port"},{fish_tank,"Fish Tank"},{solar_collector,"Solar Collector"},{3528,"Painting Easel"},
    {varnish,"Paint Bucket - Varnish"},{3478,"Paint Bucket - Red"},{3480,"Paint Bucket - Yellow"},{3482,"Paint Bucket - Green"},
    {3484,"Paint Bucket - Aqua"},{3486,"Paint Bucket - Blue"},{3488,"Paint Bucket - Purple"},{3490,"Paint Bucket - Charcoal"},
    {1420,"Mannequin"},{2208,"Phone Booth"},{3818,"Portrait"},{3810,"Fish Wall Mount"},{4630,"Audio Gear"},{4632,"Audio Rack"},{1534,"Cuddly Piranha"},{3794,"Display Shelf"},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG display tile id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}

// --- helpers ----------------------------------------------------------------------
inline gameplay::World& game() { return room().game; }
inline int32_t user(const Session& s) { return int32_t(s.user_id()); }
inline bool access(const Session& s,unsigned index) { return game().can_edit(index,user(s)); }        // Tile::PlayerHasAccessToEdit
inline bool access_or_mod(const Session& s,unsigned index) { return access(s,index) || moderation::is_mod(s); }
inline bool owner_or_mod(const Session& s,unsigned index) { return game().actual_owner(index,user(s)) || moderation::is_mod(s); }
inline bool muted(const Session& s) {                                                                    // IsMutedOrPermaMuted || IsDuctTaped
    return (moderation::bits(s)&0x41) || playmod_api::active(side::key_of(s),playmod_api::duct_tape,side::now_ms());
}
inline wire::Bytes* extra(unsigned index,uint8_t kind) { return families::extra(index,kind); }
inline void changed(unsigned index) { social::publish(index); room().dirty=true; }
inline void set_extra(unsigned index,wire::Bytes bytes) { auto& t=game().fixture_tiles[index]; t.extra=std::move(bytes); t.flags|=1; }
inline std::string text_at(const wire::Bytes& e,size_t at,size_t* end=nullptr) {
    const size_t n=at+2<=e.size()?size_t(e[at]|(e[at+1]<<8)):0;
    if(at+2+n>e.size()) { if(end) *end=e.size(); return ""; }
    if(end) *end=at+2+n;
    return std::string(e.begin()+long(at+2),e.begin()+long(at+2+n));
}
inline std::string icon_header(unsigned id,const std::string& title) {
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+title+"``|left|"+std::to_string(id)+"|\n";
}
inline std::string header(unsigned index,const std::string& title) {
    return icon_header(game().foreground[index],title)+"add_spacer|small|\n"+embed_tile(index);
}
inline int tile_distance(const Session& s,unsigned index) { // GameClient::GetDistToTileInTiles, taken as the larger axis
    const auto at=side::tile_of(s);
    return std::max(std::abs(int(at%100)-int(index%100)),std::abs(int(at/100)-int(index/100)));
}
inline bool undamaged(unsigned index) { // Tile::GetHealthPercent()==1
    const auto d=game().damage.find(index);
    return d==game().damage.end() || !d->second.amount || d->second.expires<now_ms();
}
inline bool would_break(const Session& s,unsigned index) {
    const auto fg=game().foreground[index];
    const unsigned limit=fg<game().item_durability.size()?game().item_durability[fg]:0;
    return limit && (undamaged(index)?0u:unsigned(game().damage.at(index).amount))+character_state::punch_damage(s)>=limit;
}
inline void positioned_sound(const Session& s,const std::string& file) { playmod_manager::play(s,file); }
inline void effect_at(unsigned index,int id) {
    side::each_player([&](ENetPeer* p,Session&) { side::effect(p,id,float(index%100*32+16),float(index/100*32+16)); });
}
inline void take(ENetPeer* peer,Session& s,uint16_t item,unsigned count) { s.inventory.remove(item,count); send_inventory(peer,s); }
inline bool room_for(const Session& s,uint16_t item,unsigned count) { auto copy=s.inventory; return copy.add(item,count); }
// Player text for a tile.
inline std::string clean(const std::string& text,size_t limit) { return swear::filter(strip_dangerous(text).substr(0,limit)); }

// --- mannequins (extra kind 14) ------------------------------------------------------
using Clothes=std::array<uint16_t,9>;
struct Mannequin { std::string label; uint8_t look=0; uint32_t hair=0; Clothes clothes{}; };
inline std::optional<Mannequin> read_mannequin(const wire::Bytes& e) {
    Mannequin m; size_t at=0;
    m.label=text_at(e,1,&at);
    if(at+23>e.size()) return {};
    m.look=e[at]; m.hair=wire::at32(e.data()+at+1);
    for(size_t i=0;i<9;++i) m.clothes[i]=uint16_t(e[at+5+i*2]|(e[at+6+i*2]<<8));
    return m;
}
inline std::optional<Mannequin> mannequin(unsigned index) { const auto* e=extra(index,14); return e?read_mannequin(*e):std::nullopt; }
inline wire::Bytes serialize(const Mannequin& m) {
    wire::Writer e(256);
    e.u8(14); e.str16(m.label); e.u8(m.look); e.u32(m.hair);
    bool look=false;
    for(auto id:m.clothes) { e.u16(id); look|=id==5712 || id==10044; }
    if(look) { e.u32(0); e.u32(0); } // 5.63 look state of Will of the Wild and Golem's Gift; its meaning is unknown, zero sent
    return e.data;
}
inline void put_on_mannequin(ENetPeer* peer,Session& s,unsigned index,uint16_t item,bool confirmed) { // OnDropItemOnMannequin @00643830
    auto refuse=[&](const char* text) { bubble(peer,s,text); };
    const auto traded=modern_trade::ended.find(s.id);
    if(traded!=modern_trade::ended.end() && now_ms()<traded->second+5000) return refuse("`5[`2Wait a few seconds!``]``");
    if(tile_distance(s,index)>=4) return refuse("`5[`2I'll need to get closer``]``");
    if(!access_or_mod(s,index)) return refuse("`5[`2That mannequin isn't yours!``]``");
    if(!game().controlling_lock(index)) return refuse("`5[`2It's not safe to use an unlocked mannequin!``]``");
    if(game().background[index]==dark_wall && !game().actual_owner(index,user(s))) return refuse("`5[`2It's too dark to use this mannequin!``]``");
    if(item_action(item)!=20 || item>=clothing_slots.size() || clothing_slots[item]>=9)
        return refuse("`5[`2That would just be weird.  Try putting clothes on your mannequin instead!``]``");
    if(game().flags_of(item)&0x8400) return refuse("`5[`2That item is just too valuable to part with``]``");
    if(!s.inventory.quantity(item)) return refuse("`5[`2You don't have that item anymore``]``");
    auto m=mannequin(index);
    if(!m) return;
    const auto slot=clothing_slots[item];
    if(m->clothes[slot]==item) return refuse("`5[`2You giggle as you swap two identical items``]``");
    if(!confirmed) {
        show(peer,icon_header(game().foreground[index],"MANNEQUIN")+"add_textbox|Do you really want to put your "+item_name(item)
            +" on the mannequin?|left|\n"+embed_tile(index)+"embed_data|put|"+std::to_string(item)+"\nend_dialog|mannequin_edit|No|Yes|\n");
        return;
    }
    const auto old=m->clothes[slot];
    m->clothes[slot]=item;
    if(slot==7) m->hair=s.progress.hair; // extra stat 0x82
    take(peer,s,item,1);
    positioned_sound(s,"audio/change_clothes.wav");
    if(old) families::give(peer,s,old,1);
    set_extra(index,serialize(*m)); changed(index);
}
inline bool punch_mannequin(ENetPeer* peer,Session& s,unsigned index) { // OnPunchMannequin @0063ec10: one piece per punch
    auto m=mannequin(index);
    if(!m || !access_or_mod(s,index)) return false;
    for(auto& id:m->clothes) {
        if(!id) continue;
        if(!s.inventory.add(id,1)) { bubble(peer,s,"You don't have room for the item!"); return true; }
        send_inventory(peer,s);
        id=0;
        positioned_sound(s,"audio/change_clothes.wav");
        set_extra(index,serialize(*m)); changed(index);
        return true;
    }
    return false;
}
inline std::string mannequin_script(unsigned index) {
    const auto id=game().foreground[index]; const auto m=mannequin(index);
    return icon_header(id,"Edit "+item_name(id))
        +"add_textbox|To dress, tap on a clothing item then tap on the mannequin. To remove clothes, punch it.<CR><CR>It will go into your backpack if you have room.<CR><CR>What would you like to write on its sign?``|left|\n"
        "add_text_input|sign_text||"+(m?m->label:"")+"|128|\n"+embed_tile(index)+"end_dialog|mannequin_edit|Cancel|OK|\n";
}
inline void finish_mannequin(ENetPeer* peer,Session& s,const Fields& f) { // HandleMannequinEdit @0064f640
    const auto index=tile_from(s,f);
    auto m=index?mannequin(*index):std::nullopt;
    if(!m) { bubble(peer,s,"Huh? The mannequin up and walked off."); return; }
    long long put=0;
    if(integer(value(f,"put"),put) && put>0 && put<=65535) { put_on_mannequin(peer,s,*index,uint16_t(put),true); return; }
    if(!access_or_mod(s,*index)) return;
    if(muted(s)) { bubble(peer,s,"You can't do that while muted!"); return; }
    m->label=clean(value(f,"sign_text"),128);
    set_extra(*index,serialize(*m)); changed(*index);
}

// --- dressup, the Phone Booth (extra kind 19) ------------------------------------------
inline std::map<std::string,std::map<unsigned,uint64_t>> dressed;     // SetTimerToNow: last use
inline std::optional<Clothes> dressup(unsigned index) {
    const auto* e=extra(index,19);
    if(!e || e->size()<19) return {};
    Clothes c{};
    for(size_t i=0;i<9;++i) c[i]=uint16_t((*e)[1+i*2]|((*e)[2+i*2]<<8));
    return c;
}
inline void store_dressup(unsigned index,const Clothes& c) {
    wire::Writer e(32); e.u8(19); for(auto id:c) e.u16(id);
    set_extra(index,e.data); changed(index);
}
inline bool empty(const Clothes& c) { return std::all_of(c.begin(),c.end(),[](uint16_t id) { return !id; }); }
inline bool dressup_ready(unsigned index) { // TileExtra::DressupCanBeUsed: 2000 ms
    const auto& world=dressed[travel::world()];
    const auto t=world.find(index);
    return t==world.end() || now_ms()>=t->second+2000;
}
// TakeAllItemsFromDressup @00532ea0; smashing also accepts edit access.
inline bool empty_dressup(ENetPeer* peer,Session& s,unsigned index,bool smashing) {
    const auto c=dressup(index);
    if(!c) { bubble(peer,s,"Huh? The phone booth is gone!"); return false; }
    if(!owner_or_mod(s,index) && !(smashing && access(s,index))) { bubble(peer,s,"Not your phone booth!"); return false; }
    auto copy=s.inventory;
    for(auto id:*c) if(id && !copy.add(id,1)) { bubble(peer,s,"I need more inventory space!"); return false; }
    s.inventory=copy; send_inventory(peer,s);
    store_dressup(index,{});
    bubble(peer,s,"I emptied out my "+item_name(game().foreground[index])+"!");
    return true;
}
inline void punch_dressup(ENetPeer* peer,Session& s,unsigned index) { // OnPunchDressup @00642d90
    const auto c=dressup(index);
    if(!c) return;
    if(!game().actual_owner(index,user(s))) { bubble(peer,s,"Only the owner can use this item."); return; }
    if(!dressup_ready(index)) { bubble(peer,s,"Slow down, you'll break the door."); return; }
    if(!game().controlling_lock(index)) {
        bubble(peer,s,"`5Phone Booths`` can't be used in this world due to a distinct lack of locks.  No privacy!"); return;
    }
    const auto fg=game().foreground[index]; const auto name=item_name(fg);
    auto script=icon_header(fg,name)+embed_tile(index)+"add_textbox|Do you want to `4take off`` all your clothes and ";
    if(empty(*c)) script+="leave them inside this "+name+"?|left|\n";
    else {
        script+="put on: ";
        for(auto id:*c) if(id) script+="[`2"+item_name(id)+"``] ";
        script+="?|left|\n";
    }
    show(peer,script+"end_dialog|dressup_ask|No|Yes|\n");
}
inline void swap_outfit(ENetPeer* peer,Session& s,const Fields& f) { // HandleDressupRequest @00641100
    const auto index=tile_from(s,f);
    const auto c=index?dressup(*index):std::nullopt;
    if(!c || !game().actual_owner(*index,user(s))) return;
    if(!dressup_ready(*index)) { bubble(peer,s,"Slow down, you'll break the door."); return; }
    auto copy=s.inventory;
    for(size_t i=0;i<9;++i) if(const auto worn=s.clothing[i]) {
        if(worn==(*c)[i]) continue;
        if(game().flags_of(worn)&0x8400) { bubble(peer,s,"I can't drop my "+item_name(worn)+"!"); return; }
        copy.remove(worn,1);
    }
    for(size_t i=0;i<9;++i) if(const auto id=(*c)[i]; id && id!=s.clothing[i]) {
        if(copy.quantity(id)>=game().max_stack(id)) { bubble(peer,s,"I can't hold any more "+item_name(id)+"!"); return; }
        if(!copy.add(id,1)) { bubble(peer,s,"I need more inventory space!"); return; }
    }
    std::string on, off; Clothes left{};
    for(size_t i=0;i<9;++i) {
        const auto worn=s.clothing[i], id=(*c)[i];
        left[i]=worn;                      // the same item in both places changes nothing
        if(worn==id) continue;
        if(id) on+=(on.empty()?"":", ")+item_name(id);
        if(worn) off+=(off.empty()?"":", ")+item_name(worn);
        s.clothing[i]=id;
    }
    s.inventory=copy; send_inventory(peer,s);
    store_dressup(*index,left);
    for(auto& player:room().players) social::appearance(player.first,s);
    if(on.empty() && off.empty()) { say(peer,"You kept your clothes on!"); return; }
    if(on.empty()) say(peer,"You removed ["+off+"]!");
    else if(off.empty()) say(peer,"You put on ["+on+"]!");
    else say(peer,"You put on ["+on+"] and removed ["+off+"]!");
    dressed[travel::world()][*index]=now_ms();
    side::smoke_poof(s.x+10,s.y+15);
    positioned_sound(s,"audio/change_clothes.wav");
}
inline std::string dressup_script(const Session& s,unsigned index) { // OnRequestDressupDialog @0064afd0
    const auto id=game().foreground[index]; const auto name=item_name(id);
    auto script=icon_header(id,name)+embed_tile(index);
    if(!owner_or_mod(s,index)) return script+"add_textbox|This is somebody else's "+name+".|left|\nend_dialog|dressup_edit|Exit||\n";
    const auto c=dressup(index).value_or(Clothes{});
    if(empty(c)) return script+"add_textbox|Your "+name+" is empty! Punch it while standing on it to store your outfit into it.|left|\nend_dialog|dressup_edit|Exit||\n";
    script+="add_textbox|Your "+name+" contains a neatly folded outfit:|left|\n";
    for(auto worn:c) if(worn) script+="add_textbox| - "+item_name(worn)+"|left|\n";
    return script+"end_dialog|dressup_edit|Exit|Take All Items|\n";
}

// --- Golden Ticket Booth: OnDropItemOnTicketBooth @0064c7e0, HandleTicketBooth @006444c0 ----
inline int32_t& credit(Session& s) { return s.progress.stats[stat_ticket_credit]; }
inline bool ring(const Session& s) { return families::hand(s)==savings_ring; }
inline int ticket_cost(const Session& s) { return ring(s)?90:100; }
inline int lock_value(const Session& s) { return ring(s)?2970:3000; }
inline std::string credit_line(Session& s) {
    const auto left=credit(s);
    return left>0?"add_textbox|You currently have a credit of "+std::to_string(left)+" Rarity.|left|\n":"";
}
inline void ticket_info(ENetPeer* peer,Session& s) {
    const auto cost=ticket_cost(s);
    show(peer,icon_header(ticket_booth,"Golden Ticket Booth")+"add_textbox|"+(ring(s)?"Ooh, lovely ring! For you, ":"")+"Golden Tickets cost "
        +std::to_string(cost)+" Rarity worth of any items. If you give me extras, I'll keep a record.|left|\nadd_textbox|You can also pay with World Locks. I'll give you "
        +std::to_string(lock_value(s)/cost)+" Tickets per World Lock.|left|\nadd_textbox|Just tap items on me to give them.|left|\n"
        +credit_line(s)+"end_dialog|ticket_booth|Thanks for the info!||\n");
}
inline bool ticket_item(uint16_t item) { return item==world_lock_item || (!(game().flags_of(item)&0x8400) && game().rarity_of(item)<201); }
inline void drop_on_booth(ENetPeer* peer,Session& s,unsigned index,uint16_t item) {
    if(tile_distance(s,index)>=4) { bubble(peer,s,"`5[`2I'll need to get closer``]``"); return; }
    if(!ticket_item(item)) { bubble(peer,s,"`5[`2That item is just too valuable to trade for tickets``]``"); return; }
    const auto held=s.inventory.quantity(item);
    if(!held) { bubble(peer,s,"`5[`2You don't have that item anymore``]``"); return; }
    const auto n=std::to_string(held), cost=std::to_string(ticket_cost(s));
    auto script=icon_header(item,"Give "+item_name(item));
    if(item==world_lock_item) script+="add_textbox|You will get "+std::to_string(lock_value(s)/ticket_cost(s))
        +" Golden Tickets per World Lock.|left|\nadd_textbox|You have "+n+" World Locks.|left|\n";
    else script+="add_textbox|Golden Tickets cost "+cost+" Rarity worth of any items. If you give me extras, I'll keep a record.|left|\nadd_textbox|Those things have "
        +std::to_string(game().rarity_of(item))+" Rarity, and you have "+n+" of them.|left|\n";
    show(peer,script+credit_line(s)+"add_textbox|So... how many you wanna give me?|left|\nadd_text_input|count||"+n+"|5|\nembed_data|itemID|"
        +std::to_string(item)+"\nend_dialog|ticket_booth|Cancel|OK|\n");
}
struct TicketDeal { int tickets=0, left=0; };
inline TicketDeal ticket_deal(int stored,int value,int count,int cost) { const auto total=stored+value*count; return {total/cost,total%cost}; }
inline void finish_booth(ENetPeer* peer,Session& s,const Fields& f) {
    long long item=0,count=0;
    if(!integer(value(f,"itemID"),item) || !integer(value(f,"count"),count) || item<=0 || item>65535 || !count) return;
    if(count<0) { bubble(peer,s,"Nice try, kiddo."); return; }
    const auto id=uint16_t(item);
    if(!ticket_item(id) || unlimited(id)) { bubble(peer,s,"`5[`2That item is just too valuable to trade for tickets``]``"); return; }
    if(count>s.inventory.quantity(id)) { bubble(peer,s,"`5[`2You don't have that many!``]``"); return; }
    const auto deal=ticket_deal(credit(s),id==world_lock_item?lock_value(s):int(game().rarity_of(id)),int(count),ticket_cost(s));
    if(deal.tickets>200) { bubble(peer,s,"`5[`2Whoa, I can't handle that much action!``]``"); return; }
    const auto held=s.inventory.quantity(golden_ticket), most=game().max_stack(golden_ticket);
    if(deal.tickets && held>=most) { bubble(peer,s,"`5[`2You can't carry that many tickets!``]``"); return; }
    take(peer,s,id,unsigned(count));
    credit(s)=deal.left;
    if(deal.tickets) {
        const auto fits=std::min<unsigned>(unsigned(deal.tickets),most-held);
        const auto dropped=unsigned(deal.tickets)-(s.inventory.add(golden_ticket,fits)?fits:0);
        send_inventory(peer,s);
        const auto n=std::to_string(deal.tickets);
        if(dropped) {
            gameplay::Result r; const auto at=side::tile_of(s);
            game().spawn_scattered(r,int(at%100),int(at/100),golden_ticket,dropped); broadcast(r.packets);
            say(peer,"`9You bought "+n+" Golden Tickets, but dropped "+std::to_string(dropped)+" of them because you didn't have room!``");
        } else say(peer,"`9You got "+n+" Golden Ticket"+(deal.tickets==1?"":"s")+".``");
    }
    if(deal.left) say(peer,"`9You have a credit of "+std::to_string(deal.left)+" Rarity.``");
}

// --- Achievement Block (extra kind 10: owner id, design) -------------------------------------
inline const store_data::Achievement* achievement(unsigned id) {
    for(const auto& a:store_data::achievements) if(a.id==id) return &a;
    return nullptr;
}
inline bool block_owner(const Session& s) { return game().world_owner()==std::optional<int32_t>(user(s)) || moderation::is_mod(s); }
inline bool has_earned(const Session& s,unsigned id) { return id<s.progress.achievements.size() && s.progress.achievements[id]==achievements::earned; }
inline void etch_dialog(ENetPeer* peer,Session& s,unsigned index) { // OnRequestDialogAchievementEdit @006224f0
    if(!block_owner(s)) {
        bubble(peer,s,"An `5Achievement Block`` can only be etched by the owner of this world. (Requires `5World Lock``)"); return;
    }
    const auto id=game().foreground[index];
    auto script=icon_header(id,item_name(id))+"add_textbox|Which design do you want to etch into the block? (Tap the icon)|left|\n";
    bool any=false;
    for(const auto& a:store_data::achievements) if(has_earned(s,a.id)) {
        any=true; script+="add_achieve_button|"+std::string(a.name)+"|Earned for "+a.description+"|left|"+std::to_string(a.id)+"|\n";
    }
    if(!any) script+="add_spacer|small|\nadd_textbox|(`4Oops, you haven't earned any achievements yet, come back later!``)|left|\n";
    show(peer,script+embed_tile(index)+"end_dialog|achieve_reply|Cancel|Clear It|\n");
}
inline void finish_etch(ENetPeer* peer,Session& s,const Fields& f) { // HandleAchieveReply @00612250
    const auto index=tile_from(s,f);
    auto* e=index?extra(*index,10):nullptr;
    if(!e || e->size()<6) { bubble(peer,s,"I was looking at something but now it's gone.  Magic is real!"); return; }
    if(!block_owner(s)) { bubble(peer,s,"Only the owner of the `$World Lock`` can etch these blocks."); return; }
    long long pick=blank_design;
    if(!integer(value(f,"buttonClicked"),pick)) pick=blank_design;
    if(pick!=blank_design && (pick<0 || !achievement(unsigned(pick)) || !has_earned(s,unsigned(pick)))) return;
    wire::put32(*e,1,s.user_id()); (*e)[5]=uint8_t(pick);
    changed(*index);
    bubble(peer,s,pick==blank_design?"`5Achievement Block`` cleared.":"Block etched.");
}
inline void read_block(ENetPeer* peer,Session& s,unsigned index) { // HandleTileChangeRequest asm 5b142e
    const auto* e=extra(index,10);
    if(!e || e->size()<6) return;
    const auto id=(*e)[5];
    if(id==blank_design) { bubble(peer,s,"It's blank. Will no hero step up to etch it?!"); return; }
    const auto* a=achievement(id);
    bubble(peer,s,a?"`5"+std::string(a->name)+"`` earned by "+lock_access::user_name(int32_t(wire::at32(e->data()+1))):"Invalid achievement "+std::to_string(id));
}
inline void unset_blocks() { // UnsetAllAchievementBlocks @0059f0b0: the World Lock is gone
    for(auto& [i,tile]:game().fixture_tiles) if(tile.extra.size()>=6 && tile.extra[0]==10 && tile.extra[5]!=blank_design) {
        tile.extra[5]=blank_design; changed(unsigned(i));
    }
}

// --- paint ---------------------------------------------------------------------------------
inline bool has_paint(const Session& s) { return std::all_of(std::begin(buckets),std::end(buckets),[&](uint16_t id) { return s.inventory.quantity(id)>=2; }); }
inline void use_paint(ENetPeer* peer,Session& s) { for(auto id:buckets) s.inventory.remove(id,2); send_inventory(peer,s); }
inline std::string erase_lines(const Session& s) {
    return s.inventory.quantity(varnish)>=4?"add_button|erase|Erase Painting|noflags|0|0|\nadd_smalltext|`5(Erasing costs 4 Paint Bucket - Varnish)``|left|\n"
                                            :"add_textbox|You'll need 4 Paint Bucket - Varnish to erase this.|left|\n";
}

// --- portraits (extra kind 48): OnRequestPortraitDialog @0069aab0, HandlePortraitDialog @006abd90 -----
struct Portrait { std::string title; uint32_t expression=0, flags=0, hair_colour=0, skin=0; uint16_t face=0, hat=0, hair=0; };
inline std::optional<Portrait> read_portrait(const wire::Bytes& e) {
    Portrait p; size_t at=0; p.title=text_at(e,1,&at);
    if(at+22>e.size()) return {};
    p.expression=wire::at32(e.data()+at); p.flags=wire::at32(e.data()+at+4); p.hair_colour=wire::at32(e.data()+at+8); p.skin=wire::at32(e.data()+at+12);
    auto word=[&](size_t o) { return uint16_t(e[at+o]|(e[at+o+1]<<8)); };
    p.face=word(16); p.hat=word(18); p.hair=word(20);
    return p;
}
inline std::optional<Portrait> portrait(unsigned index) { const auto* e=extra(index,48); return e?read_portrait(*e):std::nullopt; }
inline wire::Bytes serialize(const Portrait& p) {
    wire::Writer e(256);
    e.u8(48); e.str16(p.title); e.u32(p.expression); e.u32(p.flags); e.u32(p.hair_colour); e.u32(p.skin);
    e.u16(p.face); e.u16(p.hat); e.u16(p.hair);
    for(auto id:{p.face,p.hat,p.hair}) if(id==5712 || id==10044) { e.u32(0); e.u32(0); break; }
    e.u32(0);                          // 5.63 only, meaning unknown
    if(p.hat==12958) e.str16("");      // 5.63 only
    return e.data;
}
struct Expression { int id; const char* name; };
inline constexpr Expression expressions[]={{1,"Unconcerned"},{2,"Happy"},{3,"Sad"},{4,"Tongue Out"},{5,"Surprised"},{6,"Angry"},{7,"Talking"},
    {9,"Ecstatic"},{11,"Wry"},{12,"Sleeping"},{14,"Winking"},{16,"Trolling"}};
inline std::string portrait_script(const Session& s,unsigned index) {
    const auto p=portrait(index).value_or(Portrait{});
    auto script=header(index,"Edit "+item_name(game().foreground[index]));
    if(!access_or_mod(s,index))
        return script+(p.expression?"add_textbox|This is a lovely portrait of a Growtopian.|left|\n":"add_textbox|The canvas is blank.|left|\n")+"end_dialog|portrait|Cancel||\n";
    if(!p.expression) {
        script+=has_paint(s)?"add_player_picker|playerNetID|`wPaint Someone``|\nadd_smalltext|`5(Painting costs 2 Paint Bucket of each color)``|left|\n"
                            :"add_textbox|You'll need 2 of each color of Paint Bucket to paint someone.|left|\n";
        return script+"end_dialog|portrait|Cancel||\n";
    }
    script+=erase_lines(s)+"add_text_input|artname|Title:|"+p.title+"|60|\nadd_smalltext|If you'd like to touch up the painting slightly, you could change the expression:|left|\n";
    for(const auto& x:expressions) script+="add_checkbox|chk"+std::to_string(x.id)+"|"+x.name+"|"+(p.expression==uint32_t(x.id)?"1":"0")+"|\n";
    return script+"end_dialog|portrait|Cancel|Update|\n";
}
inline void finish_portrait(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    auto p=index?portrait(*index):std::nullopt;
    if(!p || !access_or_mod(s,*index)) return;
    if(muted(s)) { bubble(peer,s,"You can't do that while muted!"); return; }
    if(p->expression) {
        if(value(f,"buttonClicked")=="erase") {
            if(s.inventory.quantity(varnish)<4) { bubble(peer,s,"I need more varnish to erase that!"); return; }
            take(peer,s,varnish,4);
            p->expression=0; p->title.clear();
        } else {
            if(f.count("artname")) p->title=clean(value(f,"artname"),60);
            const auto old=p->expression; // the box already ticked does not win over a new one
            for(const auto& x:expressions) if(uint32_t(x.id)!=old && value(f,"chk"+std::to_string(x.id))=="1") p->expression=uint32_t(x.id);
        }
    } else {
        long long net=0;
        const auto* target=integer(value(f,"playerNetID"),net) && net>0?player_by_net(uint32_t(net)):nullptr;
        if(!target) return;
        if(!has_paint(s)) { bubble(peer,s,"I need more paint buckets to paint them!"); return; }
        use_paint(peer,s);
        p->expression=1; p->title=safe_name(target->name);
        p->hat=target->clothing[0]; p->hair=target->clothing[7]; p->face=target->clothing[4];
        p->skin=character_state::skin(*target); p->flags=target->character_flags; p->hair_colour=target->progress.hair;
    }
    set_extra(*index,serialize(*p)); changed(*index);
}

// --- Art Canvas (extra kind 35): @00675150, HandleArtCanvas @00684b40 ----------------------
inline std::string canvas_script(const Session& s,unsigned index) {
    const auto* e=extra(index,35);
    const auto item=e && e->size()>=7?wire::at32(e->data()+1):0; const auto title=e && e->size()>=7?text_at(*e,5):std::string();
    auto script=header(index,"Art Canvas");
    const auto still="add_textbox|This is a lovely still-life of "+item_name(item)+".|left|\n";
    if(!access(s,index)) {
        if(!item) return script+"add_textbox|The canvas is blank.|left|\nend_dialog|artcanvas|I see||\n";
        script+=still;
        if(!title.empty()) script+="add_textbox|It is signed, \""+title+"\"|left|\n";
        return script+"end_dialog|artcanvas|I see||\n";
    }
    if(!item) script+="add_textbox|The canvas is blank.|left|\n"+std::string(has_paint(s)
        ?"add_item_picker|paint|`wPaint Something``|Select an item to paint|\nadd_smalltext|`5(Painting costs 2 Paint Bucket of each color)``|left|\n"
        :"add_textbox|You'll need 2 of each color of Paint Bucket to paint something.|left|\n");
    else script+=still+erase_lines(s);
    return script+"add_text_input|artname|Signed:|"+title+"|60|\nend_dialog|artcanvas|Cancel|Update|\n";
}
inline void finish_canvas(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    auto* e=index?extra(*index,35):nullptr;
    if(!e || e->size()<7 || !access(s,*index)) return;
    if(muted(s)) { bubble(peer,s,"You can't do that while muted!"); return; }
    auto item=wire::at32(e->data()+1); auto title=text_at(*e,5);
    if(f.count("artname")) title=clean(value(f,"artname"),60);
    long long paint=0;
    if(!item && integer(value(f,"paint"),paint) && paint>0 && paint<=65535 && s.inventory.quantity(uint16_t(paint))) {
        if(!has_paint(s)) bubble(peer,s,"I need more paint buckets to paint that!");
        else { use_paint(peer,s); item=uint32_t(paint); }
    } else if(item && value(f,"buttonClicked")=="erase") {
        if(s.inventory.quantity(varnish)<4) bubble(peer,s,"I need more varnish to erase that!");
        else { take(peer,s,varnish,4); item=0; }
    }
    wire::Writer out(128); out.u8(35); out.u32(item); out.str16(title);
    set_extra(*index,out.data); changed(*index);
}

// --- fish tanks (extra kind 25) and mounts (kind 47) ---------------------------------------
inline int fish_max(uint16_t id) { // FishMaxSize @007c3900
    if(fish(id)) for(const auto& row:fishing::table) if(row.item==id) return row.max;
    return 1;
}
inline bool mountable(uint16_t id) { // ItemInfo::FishIsMountable @00774760: fish, and items 1520, 1522, 1534, 1542
    return !(game().flags_of(id)&0x8000) && (fish(id) || id==1520 || id==1522 || id==1534 || id==1542);
}
struct Tank { uint8_t flags=0; std::vector<uint32_t> words; };  // pairs of fish id and pounds
inline std::optional<Tank> tank(unsigned index) {
    const auto* e=extra(index,25);
    if(!e || e->size()<6) return {};
    Tank t; t.flags=(*e)[1];
    const auto n=wire::at32(e->data()+2);
    if(6+uint64_t(n)*4>e->size()) return {};
    for(uint32_t i=0;i<n;++i) t.words.push_back(wire::at32(e->data()+6+i*4));
    return t;
}
inline void store_tank(unsigned index,const Tank& t) {
    wire::Writer e(128); e.u8(25); e.u8(t.flags); e.u32(uint32_t(t.words.size())); for(auto w:t.words) e.u32(w);
    set_extra(index,e.data); changed(index);
}
// WorldTileMap::FishTankSize @00742110: the largest 3x3 or 2x2 block of tank background holding the port.
inline int tank_size(const std::vector<uint16_t>& bg,unsigned index) {
    const int px=int(index%100), py=int(index/100);
    for(int n=3;n>=2;--n) for(int x=px-n+1;x<=px;++x) for(int y=py-n+1;y<=py;++y) {
        bool all=x>=0 && y>=0 && x+n<=100 && y+n<=60;
        for(int i=0;all && i<n*n;++i) all=bg[size_t((y+i/n)*100+x+i%n)]==fish_tank;
        if(all) return n;
    }
    return 1;
}
inline bool fits_tank(int pounds,int size) { return (pounds<50?float(pounds)/50+0.1f:float(pounds-50)/150+1.1f)<float(size); }
inline std::string tank_script(const Session& s,unsigned index) { // @0066de00
    const auto t=tank(index).value_or(Tank{});
    auto script=header(index,"Fish Tank Port");
    const bool keeper=owner_or_mod(s,index);
    script+=t.words.empty()?"add_textbox|The fish tank is empty!|left|\n":"add_textbox|This tank contains:|left|\n";
    for(size_t i=0;i+1<t.words.size();i+=2) {
        const auto line=std::to_string(t.words[i+1])+" lb. "+item_name(t.words[i]);
        script+=keeper?"add_checkbox|chk_"+std::to_string(i/2)+"|"+line+"|0\n":"add_smalltext|"+line+"|left|\n";
    }
    if(!keeper) return script+"end_dialog|fishtank|Close||\n";
    if(!t.words.empty()) script+="add_button|removefish|Remove checked fish|noflags|0|0|\n";
    if(t.words.size()<20) script+="add_item_picker|addfish|`wAdd a fish``|Choose a fish to put in the tank!|\n";
    return script+"add_checkbox|chk_highlight|Perfect fish glow|"+((t.flags&0x10)?"1":"0")+"\nend_dialog|fishtank|Close|Update|\n";
}
inline void finish_tank(ENetPeer* peer,Session& s,const Fields& f) { // HandleFishTankDialog @0066a510
    const auto index=tile_from(s,f);
    auto t=index?tank(*index):std::nullopt;
    if(!t || !owner_or_mod(s,*index)) return;
    if(f.count("chk_highlight")) t->flags=uint8_t((t->flags&~0x10)|(value(f,"chk_highlight")=="1"?0x10:0));
    std::string note;
    if(value(f,"buttonClicked")=="removefish") {
        std::vector<uint32_t> kept;
        for(size_t i=0;i+1<t->words.size();i+=2) {
            const auto id=uint16_t(t->words[i]); const auto lbs=t->words[i+1];
            const auto line=std::to_string(lbs)+" lb. "+item_name(id)+".";
            if(value(f,"chk_"+std::to_string(i/2))=="1") {
                if(s.inventory.add(id,lbs)) { note="You fished out a "+line; continue; }
                note="You don't have room to carry a "+line;
            }
            kept.push_back(id); kept.push_back(lbs);
        }
        t->words=kept; send_inventory(peer,s);
    } else if(long long pick=0; integer(value(f,"addfish"),pick)) {
        const auto id=pick>0 && pick<=65535?uint16_t(pick):uint16_t(0); const auto lbs=s.inventory.quantity(id);
        if(t->words.size()>=20) note="Too many fish in here already!";
        else if(!id || !lbs) note="Invalid fish.";
        else if(!fish(id)) note="Err, that's not a fish.";
        else if(!fits_tank(int(lbs),tank_size(game().background,*index))) note="The tank isn't big enough to hold that fish!";
        else {
            t->words.push_back(id); t->words.push_back(lbs); take(peer,s,id,lbs);
            note="You put in a "+std::to_string(lbs)+" lb. "+item_name(id)+".";
        }
    }
    if(!note.empty()) bubble(peer,s,note);
    store_tank(*index,*t);
}
struct Mount { std::string name; uint32_t item=0; uint8_t pounds=0; };
inline std::optional<Mount> mount(unsigned index) {
    const auto* e=extra(index,47);
    if(!e) return {};
    Mount m; size_t at=0; m.name=text_at(*e,1,&at);
    if(at+5>e->size()) return {};
    m.item=wire::at32(e->data()+at); m.pounds=(*e)[at+4];
    return m;
}
inline std::string mount_script(unsigned index) { // OnRequestFishMountDialog @00699ed0
    const auto m=mount(index).value_or(Mount{});
    auto script=header(index,item_name(game().foreground[index]));
    if(!m.item) return script+"add_textbox|This is a blank plaque for mounting a fish. If you have any `9Perfect`` or `9Massive`` fish, you could display them on here!|left|\n"
        "add_item_picker|pickfish|Select Fish|Choose any Perfect or Massive fish to display|\nend_dialog|fishmount|I like it blank||\n";
    std::string kind="`9Real Nice`` ";
    if(fish(m.item)) kind=(int(m.pounds)>fish_max(uint16_t(m.item))?"`9Massive ":"`9Perfect ")+std::to_string(m.pounds)+"lb.`` ";
    return script+"add_textbox|You have stuffed and mounted a "+kind+item_name(m.item)+" on this plaque. Its glassy eyes stare deeply into your soul. You cannot look away. Is that a fishy heartbeat you hear? Will someone stop that infernal beating!?|left|\n"
        "add_smalltext|You can't ever remove a mounted fish. It will continue to stare at you until you go mad. You can however give it an adorable nickname!|left|\nadd_text_input|setname|Name:|"
        +m.name+"|24|\nend_dialog|fishmount|I'm perfectly sane|Rename|\n";
}
inline void finish_mount(ENetPeer* peer,Session& s,const Fields& f) { // HandleFishMountDialog @006a8c70
    const auto index=tile_from(s,f);
    auto m=index?mount(*index):std::nullopt;
    if(!m || !access_or_mod(s,*index)) return;
    if(muted(s)) { bubble(peer,s,"You can't do that while muted!"); return; }
    if(m->item) {
        if(!f.count("setname")) return;
        m->name=clean(strip_colors(value(f,"setname")),24);
        bubble(peer,s,"You renamed your fish \""+m->name+"\".");
    } else {
        long long pick=0;
        if(!integer(value(f,"pickfish"),pick) || pick<=0 || pick>65535) return;
        const auto id=uint16_t(pick); const auto held=s.inventory.quantity(id);
        if(!held) return;
        if(!mountable(id)) { bubble(peer,s,"That's not a fish."); return; }
        if(int(held)<fish_max(id)) { bubble(peer,s,"You can't bring yourself to display an imperfect fish!"); return; }
        m->item=id; m->pounds=uint8_t(fish(id)?held:1);
        take(peer,s,id,m->pounds);
        bubble(peer,s,"You mounted your "+item_name(id)+" on the wall!");
    }
    wire::Writer e(64); e.u8(47); e.str16(m->name); e.u32(m->item); e.u8(m->pounds);
    set_extra(*index,e.data); changed(*index);
}

// --- Solar Collector (extra kind 26): @0066ee90, @00666340, FindNextFullSolar @00741d40 ----------
constexpr uint8_t solar_splice=8, solar_plant=0x10;
constexpr uint32_t solar_full=86400;
inline std::string solar_script(unsigned index) {
    const auto* e=extra(index,26); const auto bits=e && e->size()>=6?(*e)[1]:0;
    return header(index,"Solar Collector")+"add_checkbox|chk_splice|Speeds growth when splicing|"+((bits&solar_splice)?"1":"0")
        +"\nadd_checkbox|chk_plant|Speeds growth when planting|"+((bits&solar_plant)?"1":"0")+"\nend_dialog|solar|Close|Update|\n";
}
inline void finish_solar(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    auto* e=index?extra(*index,26):nullptr;
    if(!e || e->size()<6 || !access(s,*index)) return;
    const bool splice=value(f,"chk_splice")=="1", plant=value(f,"chk_plant")=="1";
    (*e)[1]=uint8_t(((*e)[1]&~(solar_splice|solar_plant))|(splice?solar_splice:0)|(plant?solar_plant:0));
    bubble(peer,s,!splice && !plant?"Solar Collector disabled."
        :std::string("Solar Collector now works when ")+(splice?plant?"splicing and planting":"splicing":"planting")+".");
    changed(*index);
}
// A planted seed or fresh splice takes one full collector's energy: a quarter of its growing time.
inline void solar_boost(const gameplay::Result& r) {
    if(r.planted<0) return;
    auto& g=game();
    const auto tree=g.trees.find(size_t(r.planted));
    if(tree==g.trees.end()) return;
    const auto want=r.event.rfind("SPLICE",0)==0?solar_splice:solar_plant;
    const auto now=now_ms();
    for(auto& [i,tile]:g.fixture_tiles) {
        if(tile.extra.size()!=6 || tile.extra[0]!=26 || !(tile.extra[1]&want) || g.timed_value(i,now)<solar_full) continue;
        g.set_timed(i,0,now); changed(unsigned(i));
        tree->second.initial_age=uint32_t(std::min<uint64_t>(tree->second.duration,uint64_t(g.tree_age(tree->second,now))+tree->second.duration/4));
        tree->second.planted=now;
        effect_at(unsigned(r.planted),0x99);
        changed(unsigned(r.planted));
        return;
    }
}

// --- Spotlight: @0066b8a0, HandleSpotlight @00665450 ------------------------------------------
inline std::map<std::string,std::map<unsigned,uint32_t>> stars;  // netID per spotlight, memory only as in the reference
inline void unlight(uint32_t net) {
    if(auto* star=player_by_net(net)) playmod_manager::apply(playmod_manager::peer_of(*star),*star,playmod_manager::remove(*star,spotlight_mod));
}
inline std::string spotlight_script(unsigned index) {
    const auto net=stars[travel::world()][index]; const auto* star=net?player_by_net(net):nullptr;
    auto script=header(index,"Shine the Spotlight!");
    if(star) script+="add_textbox|The light is shining on "+safe_name(star->name)+".|left|\nadd_spacer|small|\nadd_player_picker|playerNetID|`wChoose a new star``|\nadd_button|off|Turn it off|noflags|0|0|\n";
    else script+="add_player_picker|playerNetID|`wChoose a superstar``|\n";
    return script+"end_dialog|spotlight|Nevermind||\n";
}
inline void finish_spotlight(ENetPeer* peer,Session& s,const Fields& f) { // the reference checks no access here
    const auto index=tile_from(s,f);
    if(!index || item_action(game().foreground[*index])!=59) return;
    auto& lights=stars[travel::world()]; auto& star=lights[*index];
    if(value(f,"buttonClicked")=="off") {
        if(star && player_by_net(star)) { unlight(star); star=0; bubble(peer,s,"Lights out!"); }
        return;
    }
    long long net=0;
    if(!integer(value(f,"playerNetID"),net) || net<=0) return;
    ENetPeer* target_peer=nullptr; auto* target=player_by_net(uint32_t(net),&target_peer);
    if(!target) return;
    if(star) unlight(star);
    star=target->id;
    if(!playmod_manager::has(*target,spotlight_mod))
        playmod_manager::apply(target_peer,*target,playmod_manager::add(*target,spotlight,spotlight_mod,0,now_ms()));
    for(auto& [other,id]:lights) if(other!=*index && id==target->id) id=0;
    bubble(peer,s,"You shine the light on "+(target==&s?std::string("yourself"):safe_name(target->name))+"!");
}

// --- Audio Gear and Racks (extra kind 56): OnRequestSuperMusic @006bdeb0, HandleSuperMusic @006c1370 ----
inline std::string music_script(unsigned index,const std::string& notes,int volume,bool manual,const std::string& error) {
    auto script=header(index,item_name(game().foreground[index]));
    if(manual) script+="add_textbox|This block will play up to 5 music notes simultaneously when the Sheet Music Marker reaches its position. It can play notes of any pitch.|left|\n"
        "add_textbox|In the `2Volume`` box, enter a volume level for these notes, from 1-100. 100 is the normal volume of music notes.|left|\n"
        "add_textbox|In the `2Notes`` box, enter up to 5 music notes to play. For each note, you enter 3 symbols:|left|\n"
        "add_smalltext|- First, the instrument to play: `2P`` for Piano, `2B`` for Bass, `2S`` for Sax, or `2D`` for Drums.|left|\n"
        "add_smalltext|- Next, the note to play, `2A to G``, as in normal music notation. Lowercase for lower octave, uppercase for higher.|left|\n"
        "add_smalltext|- Last, a `2#`` for a sharp note, a `2-`` for a natural note, or a `2b`` for a flat note.|left|\nadd_spacer|small|\n"
        "add_textbox|Example: `3\"PA# DB- BCb\"`` will simultaneously play an A# on the Piano, a bass drum on the Drums, and a Cb on the Bass.|left|\n"
        "add_smalltext|Spaces are optional, but sure make it easier to read.|left|\nadd_spacer|small|\n";
    if(!error.empty()) script+="add_textbox|`4"+error+"``|left|\n";
    if(!manual) script+="add_button|manual|Instructions|noflags|0|0|\n";
    return script+"add_text_input|volume|Volume|"+std::to_string(volume)+"|3|\nadd_text_input|text|Notes|"+notes+"|20|\nend_dialog|supermusic|Cancel|Update|\n";
}
struct Notes { std::string text, error; };
inline Notes parse_notes(const std::string& typed) {
    Notes n; std::string t;
    for(char c:typed.substr(0,22)) if(c!=' ') t+=c;
    for(size_t i=0;i<t.size();i+=3) {
        if(i+1>=t.size()) { n.error="Your last note is missing its note!"; return n; }
        if(i+2>=t.size()) { n.error="Your last note is missing its modifier (#, -, or b)!"; return n; }
        const char ins=char(std::toupper(static_cast<unsigned char>(t[i]))), note=t[i+1], mod=t[i+2];
        if(ins!='P' && ins!='B' && ins!='D' && ins!='S') { n.error="The only valid instruments are P, B, S, and D!"; return n; }
        if((note|0x20)<'a' || (note|0x20)>'g') { n.error="Notes must be from A to G!"; return n; }
        if(mod!='-' && mod!='#' && mod!='b') { n.error="Valid modifiers are -, #, or b!"; return n; }
        if(!n.text.empty()) n.text+=" ";
        n.text+=ins; n.text+=note; n.text+=mod;
    }
    return n;
}
inline void open_music(ENetPeer* peer,Session& s,unsigned index) {
    const auto* e=extra(index,56);
    if(!e || !access_or_mod(s,index)) return;
    size_t at=0; const auto notes=text_at(*e,1,&at);
    show(peer,music_script(index,notes,at+4<=e->size()?int(wire::at32(e->data()+at)):0,false,""));
}
inline void finish_music(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    if(!index || !extra(*index,56) || !access_or_mod(s,*index)) return;
    long long volume=0; integer(value(f,"volume"),volume); volume=std::clamp<long long>(volume,0,100);
    const auto typed=clean(value(f,"text"),22);
    if(value(f,"buttonClicked")=="manual") { show(peer,music_script(*index,typed,int(volume),true,"")); return; }
    const auto n=parse_notes(typed);
    if(!n.error.empty()) { show(peer,music_script(*index,typed,int(volume),false,n.error)); return; }
    wire::Writer e(64); e.u8(56); e.str16(n.text); e.u32(uint32_t(volume));
    set_extra(*index,e.data); changed(*index);
    bubble(peer,s,"Updated "+item_name(game().foreground[*index])+"!");
}

// --- hooks -------------------------------------------------------------------------------------
inline bool body_in_tile(unsigned index) { // somebody's avatar rectangle touches the tile
    const float x=float(index%100*32), y=float(index/100*32);
    for(const auto& [peer,p]:room().players) if(p->x+20>x && p->x<x+32 && p->y+30>y && p->y<y+32) return true;
    return false;
}
inline std::string shelf_script(const Session&,unsigned);
inline bool wrench(ENetPeer* peer,Session& s,unsigned index) { // OnRequestEditTile @00624d50
    const auto fg=game().foreground[index];
    switch(item_action(fg)) {
        case 40: etch_dialog(peer,s,index); return true;
        case 49: if(access_or_mod(s,index)) show(peer,mannequin_script(index)); return true;
        case 55: show(peer,dressup_script(s,index)); return true;
        case 59: show(peer,spotlight_script(index)); return true;
        case 63: show(peer,tank_script(s,index)); return true;
        case 65: if(access(s,index)) show(peer,solar_script(index)); return true;
        case 76: show(peer,canvas_script(s,index)); return true;
        case 83: show(peer,shelf_script(s,index)); return true;
        case 87: if(access_or_mod(s,index)) show(peer,mount_script(index)); return true;
        case 88: show(peer,portrait_script(s,index)); return true;
        case 99: open_music(peer,s,index); return true;
    }
    if(fg==ticket_booth) { ticket_info(peer,s); return true; }
    return false;
}
inline bool refuse_break(ENetPeer* peer,Session& s,unsigned index,const std::string& why) {
    if(!why.empty()) bubble(peer,s,why);
    game().damage.erase(index);          // the reference restores the tile's health
    families::reconcile(peer,s,index);
    return true;
}
// --- Display Shelf (item action 83, extra kind 43): four items ------------------------------
// OnWrenchDisplayShelf @00698e30, HandleDisplayShelf @006a3910. The four values are
// written in slot order; the 5.63 order is an inference. [I]
using Shelf=std::array<uint32_t,4>;
inline std::optional<Shelf> shelf(unsigned index) {
    const auto* e=extra(index,43);
    if(!e || e->size()<17) return {};
    Shelf v{};
    for(size_t i=0;i<4;++i) v[i]=wire::at32(e->data()+1+i*4);
    return v;
}
inline void set_shelf(unsigned index,const Shelf& v) {
    wire::Writer e(17); e.u8(43); for(auto id:v) e.u32(id);
    set_extra(index,e.data); changed(index);
}
inline bool shelf_empty(const Shelf& v) { return std::all_of(v.begin(),v.end(),[](uint32_t id) { return !id; }); }
inline std::string shelf_script(const Session& s,unsigned index) {
    const auto v=shelf(index).value_or(Shelf{});
    std::string out=header(index,item_name(game().foreground[index]));
    if(access_or_mod(s,index)) {
        for(size_t i=0;i<4;++i) out+="add_item_picker|replace"+std::to_string(i+1)+"|"
            +(v[i]?"Item "+std::to_string(i+1)+": `2"+item_name(uint16_t(v[i]))+"``":std::string("`4Display an item``"))+"|Select any item to display|\n";
        return out+"add_button|remove|Take All Items|noflags|0|0|\nend_dialog|dispshelf|Okay||\n";
    }
    out+="add_textbox|Items on display here:|left|\n";
    for(auto id:v) if(id) out+="add_smalltext|`2"+item_name(uint16_t(id))+"``|left|\n";
    if(shelf_empty(v)) out+="add_smalltext|None!|left|\n";
    return out+"end_dialog|dispshelf|Okay||\n";
}
inline bool take_from_shelf(ENetPeer* peer,Session& s,uint32_t& slot) {
    if(!slot) return true;
    const auto id=uint16_t(slot);
    if(!room_for(s,id,1)) { bubble(peer,s,"No room to take "+item_name(id)+"."); return false; }
    s.inventory.add(id,1); send_inventory(peer,s);
    say(peer,"Picked up 1 "+item_name(id)+".");
    slot=0;
    return true;
}
inline void finish_shelf(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    if(!index || !access_or_mod(s,*index)) return;
    auto v=shelf(*index);
    if(!v) return;
    bool dirty=false;
    const auto place=[&](uint32_t& slot,long long wanted) {
        if(wanted<=0 || wanted>65535 || !s.inventory.quantity(uint16_t(wanted))) { bubble(peer,s,"You don't have that."); return false; }
        const auto item=uint16_t(wanted);
        const char* why=(game().flags_of(item)&0x8000)?"You can't display untradeable items."
            :(item==3000 && playmod_manager::has(s,0x83)) || (item==4364 && playmod_manager::has(s,0xa9))?"You're too wolfy."
            :item_action(item)==64?"If you wanna display a fish, use a fish tank!":item==1424?"No sir.":nullptr;
        if(why) { bubble(peer,s,why); return false; }
        if(!take_from_shelf(peer,s,slot)) return false;
        slot=item; take(peer,s,item,1);
        say(peer,"Put "+item_name(item)+" on display.");
        return true;
    };
    bool going=true;
    for(size_t i=0;i<4 && going;++i) {
        long long wanted=0;
        if(!integer(value(f,"replace"+std::to_string(i+1)),wanted) || wanted==-1) continue;
        const auto old=(*v)[i];
        going=place((*v)[i],wanted);
        dirty|=going || (*v)[i]!=old;
    }
    if(going && value(f,"buttonClicked")=="remove") for(auto& slot:*v) {
        if(!slot) continue;
        if(!take_from_shelf(peer,s,slot)) break;
        dirty=true;
    }
    if(dirty) set_shelf(*index,*v);
}
inline bool punch(ENetPeer* peer,Session& s,unsigned index) { // HandleTileChangeRequest @005afa70, fist
    const auto fg=game().foreground[index];
    switch(item_action(fg)) {
        case 40: if(undamaged(index)) read_block(peer,s,index); return false;
        case 49: return undamaged(index) && punch_mannequin(peer,s,index);
        case 55:
            if(undamaged(index) && side::tile_of(s)==index) { punch_dressup(peer,s,index); return true; }
            if(access(s,index) && would_break(s,index)) if(const auto c=dressup(index); c && !empty(*c) && !empty_dressup(peer,s,index,true))
                return refuse_break(peer,s,index,"");
            return false;
        case 63: {
            const auto t=tank(index);
            if(!t || t->words.empty()) return false;
            if(!owner_or_mod(s,index)) return refuse_break(peer,s,index,"Only the world owner can mess with fishies!");
            return would_break(s,index) && refuse_break(peer,s,index,"Empty the fish tank before smashing!");
        }
        case 83: {
            const auto v=shelf(index);
            return v && !shelf_empty(*v) && access(s,index) && would_break(s,index) && refuse_break(peer,s,index,"Empty the Display Shelf before smashing!");
        }
    }
    if(fg==ticket_booth && undamaged(index)) ticket_info(peer,s);
    return false;
}
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || s.respawn_at || tool>65535) return false;
    const auto index=unsigned(y*100+x);
    const auto fg=game().foreground[index];
    if(tool==32) return fg && lock_reach(s,int(x),int(y)) && !game().lock_at(index) && wrench(peer,s,index);
    if(!within_reach(s,int(x),int(y))) return false;
    if(tool==18) return fg && punch(peer,s,index);
    const auto item=uint16_t(tool); const auto action=item_action(item);
    if(!s.inventory.quantity(item)) return false;
    if(item_action(fg)==49 && action!=18 && action!=28 && action!=8) {
        if(body_in_tile(index)) overlay(peer,"Somebody is in the way of the mannequin!");
        else put_on_mannequin(peer,s,index,item,false);
        families::reconcile(peer,s,index); return true;
    }
    if(fg==ticket_booth) { drop_on_booth(peer,s,index,item); families::reconcile(peer,s,index); return true; }
    if(!fg && action==63 && game().background[index]!=fish_tank) {
        bubble(peer,s,"Fish Tank Ports need to be on Fish Tanks."); families::reconcile(peer,s,index); return true;
    }
    return false;
}
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    solar_boost(r);
    if(r.broken_index>=0 && item_action(r.broken)==59) { // breaking a Spotlight frees its star
        auto& lights=stars[travel::world()];
        if(const auto at=lights.find(unsigned(r.broken_index)); at!=lights.end()) {
            if(at->second && player_by_net(at->second)) { unlight(at->second); bubble(peer,s,"Lights out!"); }
            lights.erase(at);
        }
    }
    if(r.event.rfind("BREAK lock=",0)==0 && !game().world_lock()) unset_blocks();
    if(r.placed_index>=0) if(auto* e=extra(unsigned(r.placed_index),10); e && e->size()>=6) { // the block remembers who placed it
        wire::put32(*e,1,s.user_id()); changed(unsigned(r.placed_index));
    }
}
inline void on_leave(Session& s) { // private policy: the light does not follow its star out of the world
    for(auto& [index,net]:stars[travel::world()]) if(net==s.id) net=0;
    playmod_manager::remove(s,spotlight_mod);
}
inline bool reply(ENetPeer* peer,Session& s,const Fields& f) {
    const auto name=value(f,"dialog_name");
    if(name=="mannequin_edit") { finish_mannequin(peer,s,f); return true; }
    if(name=="dressup_ask") { swap_outfit(peer,s,f); return true; }
    if(name=="dressup_edit") { if(const auto index=tile_from(s,f)) empty_dressup(peer,s,*index,false); return true; } // HandleDressupEdit @006409b0
    if(name=="ticket_booth") { finish_booth(peer,s,f); return true; }
    if(name=="achieve_reply") { finish_etch(peer,s,f); return true; }
    if(name=="portrait") { finish_portrait(peer,s,f); return true; }
    if(name=="artcanvas") { finish_canvas(peer,s,f); return true; }
    if(name=="fishtank") { finish_tank(peer,s,f); return true; }
    if(name=="fishmount") { finish_mount(peer,s,f); return true; }
    if(name=="dispshelf") { finish_shelf(peer,s,f); return true; }
    if(name=="solar") { finish_solar(peer,s,f); return true; }
    if(name=="spotlight") { finish_spotlight(peer,s,f); return true; }
    if(name=="supermusic") { finish_music(peer,s,f); return true; }
    return false;
}
inline void shelf_self_test() {
    using side::expect;
    side::TestWorld t("SHELFTEST",{{3794,83},{3000,17},{836,64}});
    Session a; auto* p=t.add(a,821,"Shel",20,20);
    a.inventory.add(2,3); a.inventory.add(836,1);
    auto& g=game(); g.foreground[2021]=3794;
    const auto start=g.initial_extra(83,2021);
    expect(start && start->size()==17,"shelf extra");
    set_extra(2021,*start);
    const auto answer=[&](Fields f) { t.out.clear(); f["dialog_name"]="dispshelf"; f["tilex"]="21"; f["tiley"]="20"; reply(p,a,f); };
    expect(tile(p,a,32,21,20) && t.sent("Display an item"),"shelf dialog");
    answer({{"replace2","2"}});
    expect((*shelf(2021))[1]==2 && a.inventory.quantity(2)==2 && t.sent(" on display."),"shelf takes an item");
    answer({{"replace2","836"}}); expect(t.sent("use a fish tank!") && (*shelf(2021))[1]==2,"no fish on a shelf");
    answer({{"replace1","9999"}}); expect(t.sent("You don't have that."),"missing item");
    g.item_durability[3794]=1;
    t.out.clear(); expect(tile(p,a,18,21,20) && t.sent("Empty the Display Shelf before smashing!"),"full shelf stays");
    answer({{"buttonClicked","remove"}});
    expect(shelf_empty(*shelf(2021)) && a.inventory.quantity(2)==3 && t.sent("Picked up 1 "),"shelf emptied");
}
} // namespace displays
// Session hook declared in session.hpp.
static void displays_on_leave(Session& s) { displays::on_leave(s); }
