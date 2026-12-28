// SPDX-License-Identifier: MIT
#pragma once
// New-player tips, GameClient::ShowTipIfNeeded @00529c60, and the two new-user
// dialogs. Each flag counts once per player; the bits are an extra stat, so they
// are saved with the player. The flags without a caller in the old server (0x80
// messages, 0x100 people, 0x4000 broadcasts) are left out. The pinch-zoom tip
// (0x10000, after 200 punches) is for touch clients, which this server does not
// tell apart, so everybody gets it as in the original.
namespace tips {
constexpr uint16_t shown_stat=1010;
enum Flag : uint32_t { punch=0x1, build=0x2, items=0x4, menus=0x8, wrench=0x10, doors=0x20, locks=0x40, seeds=0x200, splicing=0x400,
    store=0x800, trees=0x1000, full=0x8000, zoom=0x10000, clothing=0x20000, consumable=0x40000, surgery=0x80000, select=0x100000,
    worlds_rated=0x200000, welcome=0x400000 }; // the last one is ours: GameClient +0x410
struct Tip { uint32_t flag; const char* image; const char* text; };
inline constexpr Tip table[]={
    {punch,"tut_punching","Punch the world to get gems, seeds, and blocks!"},
    {build,"tut_build","You just got a block! Tap its icon, then tap where you want to build it."},
    {items,"tut_items","See that handle thing?  You can pull it up to show all your items at once."},
    {menus,"tut_menus","See those?  Use `wDrop`` (or `2Recycle`` if you've earned it) to get rid of items.  `wInfo`` shows how to make stuff."},
    {wrench,"tut_wrench","Some placed blocks have editable properties! Tap the `wFIST`` icon to toggle the wrench tool."},
    {doors,"tut_doors","Doors warp you anywhere. A target of `wmyworld:mydoorid`` will even go to a specific door ID."},
    {locks,"tut_locks","You've punched a locked area!  Try another place or create your own world to start smashing stuff."},
    {seeds,"tut_seeds","You got a seed!  Select the seed, then tap on a nearby spot over the ground to plant it."},
    {splicing,"tut_splicing","Mix two seeds to make a new tree!  Plant your `wDirt Seed``, then plant your `wCave Background Seed`` on top of it."},
    {store,"tut_store","You've earned enough Gems to `wbuy something``! Tap the `4red Gem`` in the upper right for the `wStore``."},
    {trees,"tut_trees","You planted your first tree! Wait until it matures, then harvest it for items, gems, and even more seeds."},
    {full,"tut_outofroom","You can't fit anymore item types in your backpack!  Upgrade it at the store!"},
    {zoom,"tut_zoom","Did you know you can `$pinch`` to zoom in or out?"},
    {clothing,"tut_clothing","You picked a `$wearable item``.  Select it in your inventory, then tap it again to toggle wearing it."},
    {consumable,"tut_consumables","You picked up a `$consumable item``.  Select it, then tap an object or person to use it on!"},
    {surgery,"tut_wrench","Use your wrench on a player sitting in a `wHospital Bed`` to Perform Surgery on them!"},
    {worlds_rated,"tut_worlds","Type /rate to rate this world! You can rate any world with a category. Wrench your own World Lock to choose a category for your world!"}};

inline bool seen(const Session& s,uint32_t flag) { return (uint32_t(supporter::get_stat(s,shown_stat))&flag)!=0; }
inline bool first_time(Session& s,uint32_t flag) {
    if(seen(s,flag)) return false;
    supporter::set_stat(s,shown_stat,supporter::get_stat(s,shown_stat)|int64_t(flag));
    return true;
}
inline void show(ENetPeer* peer,Session& s,uint32_t flag,int delay=1000) {
    if(!first_time(s,flag)) return;
    for(const auto& t:table) if(t.flag==flag)
        supporter::notify(peer,"`o"+std::string(t.text)+"``","audio/tip_start.wav","interface/tutorial/"+std::string(t.image)+".rttex",delay);
}

inline bool new_player(const Session& s) { return seasonal::get_stat(s,seasonal::play_seconds)<4320; }
// OnRequestNewUserDialog @00612ec0.
inline void new_user(ENetPeer* peer) {
    social::dialog(peer,"set_default_color|`o\nadd_label_with_icon|big|`wWelcome!``|left|18|\nadd_spacer|small|\n"
        "add_textbox|`wGreetings, new user!  You've been thrown into a world designed to teach the basics. (`$You can scroll down this text if needed``)``|left|\nadd_spacer|small|\n"
        "add_label_with_icon|small|`wWhen you're ready to visit other new worlds (or make your own!) click the menu button in the top right and then choose `5Exit World``. (Or go through a `5white door``)``|left|24|\n"
        "add_spacer|small|\nadd_url_button|checkpunch|`wContinue``|noflags||0|0|\nend_dialog|generic|||\n");
}
// GameWorld::AddClient @005a9f00 for the world selector, OnRequestNewUserDialogWorldSelect @00612fe0.
inline void world_select(ENetPeer* peer,Session& s) {
    say(peer,"Where would you like to go? (`w"+std::to_string(side::online().size())+"`` online)");
    if(!first_time(s,select) || !new_player(s)) return;
    social::dialog(peer,"set_default_color|`o\nadd_label_with_icon|big|`wWorld Select``|left|18|\nadd_spacer|small|\n"
        "add_textbox|`wOn this screen, you choose which world you'd like to visit.``|left|\nadd_spacer|small|\n"
        "add_label_with_icon|small|`wTo play in your own world with just your friends, enter a custom world name. (`$The world will be created, if it doesn't exist already``)``|left|24|\nadd_spacer|small|\n"
        "add_label_with_icon|small|`wLooking for other people?  Quit back to this world select screen and look for worlds with `$numbers`` after them.``|left|24|\n"
        "add_spacer|small|\nadd_url_button|rules|`wContinue``|noflags||0|0|\nend_dialog|generic|||\n");
}
inline void on_enter(ENetPeer* peer,Session& s) {
    // [I] The old server marks an account as new when it is made; here the first visit to START counts.
    if(travel::world()=="START" && new_player(s) && first_time(s,welcome)) new_user(peer);
}

inline size_t kinds(const Session& s) { return s.inventory.items.size()+(s.inventory.dirt?1:0); }
inline std::map<uint32_t,unsigned> punches; // extra stat 0x67, by connection; not saved
// HandleObjectActivateRequest @0059a2c0, ModItemNetworked @0054d080 and the edit handlers.
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    const auto starts=[&](const char* text) { return r.event.rfind(text,0)==0; };
    if(r.locked_by) show(peer,s,locks);
    if(starts("PLANT ")) show(peer,s,trees);
    if((starts("DAMAGE ") || starts("BREAK ")) && ++punches[s.id]>200) show(peer,s,zoom,300);
    if(r.placed_index>=0 && side::item_action(room().game.foreground[size_t(r.placed_index)])==2) show(peer,s,doors);
    if(starts("REJECT pickup stack full") && kinds(s)+2>=s.inventory.slots) show(peer,s,full);
    if(!starts("PICKUP ")) return;
    if(r.gems && s.mock_gems>=15) show(peer,s,store);
    if(!r.picked_item) return;
    const auto action=side::item_action(r.picked_item);
    if(room().game.flags_of(r.picked_item)&2) show(peer,s,wrench);
    else if(action==17) show(peer,s,build);
    else if(action==19) {
        if(!seen(s,seeds)) show(peer,s,seeds);
        else if(s.inventory.quantity(3) && s.inventory.quantity(15)) show(peer,s,splicing);
    }
    else if(action==20) show(peer,s,clothing);
    else if(action==8) show(peer,s,consumable);
    if(r.picked_item>=0x4ea && r.picked_item<=0x4f6 && !(r.picked_item&1)) show(peer,s,surgery,4000);
    if(kinds(s)>=7) show(peer,s,menus);
    else if(kinds(s)>=4) show(peer,s,items);
}
inline void self_test() {
    using side::expect;
    side::TestWorld t("TIPTEST",{{100,17},{101,19}});
    Session s; auto* p=t.add(s,91,"Ann",20,20);
    show(p,s,punch); const auto sent=t.out.size(); show(p,s,punch);
    expect(sent==1 && t.out.size()==1 && t.sent("interface/tutorial/tut_punching.rttex"),"tip once");
    gameplay::Result r; r.event="PICKUP UID=1"; r.picked_item=101; r.picked_amount=1;
    after_edit(p,s,r); expect(t.sent("You got a seed!"),"seed tip");
    s.inventory.add(3,1); s.inventory.add(15,1); after_edit(p,s,r); expect(t.sent("Mix two seeds"),"splicing tip after the seed tip");
    t.out.clear(); world_select(p,s); expect(t.sent("Where would you like to go?") && t.sent("`wWorld Select``"),"world select help");
    t.out.clear(); world_select(p,s); expect(!t.sent("`wWorld Select``"),"world select help once");
    punches.erase(s.id);
}
} // namespace tips
