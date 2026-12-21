// SPDX-License-Identifier: MIT
// Self-test for the reference dialogs: drives the real handlers with captured
// packets (test_outbox) in a synthetic world and checks the recovered rules.
#pragma once
namespace dialogs_check {
using Fields=std::map<std::string,std::string>;
inline std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> out;
inline bool sent(ENetPeer* p,const std::string& text) {
    for(const auto& [peer,bytes]:out)
        if(peer==p && std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
    return false;
}
inline Fields dialog(const std::string& name,Fields extra) { extra["action"]="dialog_return"; extra["dialog_name"]=name; return extra; }
inline Fields tile(const std::string& name,unsigned x,unsigned y,Fields extra) {
    extra["tilex"]=std::to_string(x)+"|"; extra["tiley"]=std::to_string(y)+"|";
    return dialog(name,std::move(extra));
}
inline void place(Session& s,unsigned x,unsigned y) { s.x=float(x*32+6); s.y=float(y*32+1); }
}

static int dialogs_test() {
    using namespace dialogs_check;
    try {
        test_outbox=&out;
        static wire::Items items;
        items.names.assign(20000,"Thing");
        for(auto [id,name]:std::initializer_list<std::pair<unsigned,const char*>>{{100,"Apple"},{762,"Password Door"},{12,"Door"},
            {1684,"Path Marker"},{20,"Sign"},{4470,"Zombie Sign"},{656,"Mailbox"},{658,"Bulletin Board"},{1452,"Donation Box"},
            {2946,"Display Block"},{2978,"Vending Machine"},{242,"World Lock"},{1796,"Diamond Lock"},{202,"Small Lock"},{3000,"Goldfish"},
            {4516,"Untrade-a-Box"},{60,"Gateway"},{62,"Boombox"},{428,"Race Start Flag"}})
            items.names[id]=name;
        Room fixture;
        auto& game=fixture.game;
        game.item_actions.assign(20000,0);
        game.item_flags.assign(20000,0);
        game.item_collision.assign(20000,0);
        game.item_durability.assign(20000,4);
        for(auto [id,action]:std::initializer_list<std::pair<unsigned,uint8_t>>{{762,2},{12,2},{1684,10},{20,10},{4470,10},
            {656,33},{658,34},{1452,47},{2946,61},{2978,62},{242,3},{202,3},{3000,64},{60,9},{62,12}})
            game.item_actions[id]=action;
        game.item_flags[4516]=gameplay::World::untradeable;
        game.item_rarity.assign(20000,1); game.item_rarity[100]=2; // donation boxes take rarity 2 and up
        game.item_collision[2]=1;
        worlds.rooms.erase("DLGTEST");
        worlds.rooms.emplace("DLGTEST",std::move(fixture));
        worlds.select("DLGTEST");
        worlds.reserved=worlds.next_id+100; // keep account IDs in memory
        ENetPeer pa{}, pb{}, pc{};
        for(auto* p:{&pa,&pb,&pc}) p->state=ENET_PEER_STATE_CONNECTED;
        Session a, b, c;
        a.id=7; a.name="Alice"; b.id=8; b.name="Bob"; c.id=9; c.name="Carol";
        for(auto* s:{&a,&b,&c}) s->phase=Phase::world;
        room().players={{&pa,&a},{&pb,&b},{&pc,&c}};
        auto& world=room().game;
        auto text=[&](ENetPeer* p,Session& s,Fields f) { out.clear(); return dialogs::handle_text(p,s,items,f); };
        auto use=[&](ENetPeer* p,Session& s,unsigned tool,unsigned x,unsigned y) { out.clear(); return dialogs::handle_tile(p,s,tool,x,y); };

        // Section 2: drop and trash (OnDropItem @0054ddb0, OnTrashItem @0054f050).
        place(a,10,24);
        check(a.inventory.add(100,5),"seed inventory");
        check((text(&pa,a,{{"action","drop"},{"itemID","100"}}) && sent(&pa,"end_dialog|drop_item|Cancel|OK|") && sent(&pa,"`4Warning:``"))
              || sent(&pa,"Dropping items is not safe!"),"drop dialog with a scam warning");
        text(&pa,a,dialog("drop_item",{{"itemID","100|"},{"count","3"}}));
        check(a.inventory.quantity(100)==2 && world.drops.size()==1 && gameplay::World::object_tile(world.drops.begin()->second)==24*100+11,
              "drop lands on the facing tile");
        text(&pa,a,dialog("drop_item",{{"itemID","100|"},{"count","-1"}}));
        check(sent(&pa,"Nice try.  You remind me of myself at that age."),"negative drop");
        text(&pa,a,{{"action","drop"},{"itemID","18"}});
        check(sent(&pa,"You can't drop that.") && sent(&pa,"audio/cant_place_tile.wav"),"unlimited fist cannot be dropped");
        check(a.inventory.add(4516,1),"untradeable");
        text(&pa,a,{{"action","drop"},{"itemID","4516"}});
        check(sent(&pa,"You can't drop that."),"untradeable cannot be dropped");
        check(a.inventory.add(3000,4),"fish");
        text(&pa,a,dialog("drop_item",{{"itemID","3000|"},{"count","2"}}));
        check(sent(&pa,"Please don't chop up the fish.") && a.inventory.quantity(3000)==4,"fish are dropped whole");
        world.foreground[24*100+11]=2;
        text(&pa,a,{{"action","drop"},{"itemID","100"}});
        check(sent(&pa,"face somewhere with open space"),"solid facing tile");
        world.foreground[24*100+11]=0;
        place(a,49,24);
        text(&pa,a,{{"action","drop"},{"itemID","100"}});
        check(sent(&pa,"You can't drop items on the white door."),"white door");
        place(a,10,24);
        text(&pa,a,{{"action","trash"},{"itemID","18"}});
        check(sent(&pa,"You'd be sorry if you lost that!"),"fist cannot be trashed");
        text(&pa,a,dialog("trash_item",{{"itemID","3000|"},{"count","1"}}));
        check(sent(&pa,"You can only dispose of whole fish!"),"fish trashed whole");
        text(&pa,a,dialog("trash_item",{{"itemID","100|"},{"count","-2"}}));
        check(sent(&pa,"Hamumu"),"negative trash");
        text(&pa,a,dialog("trash_item",{{"itemID","4516|"},{"count","1"}}));
        check(sent(&pa,"end_dialog|trash_item2|NO!|Yes, I am sure|") && a.inventory.quantity(4516)==1,"untradeable trash confirmation");
        text(&pa,a,dialog("trash_item2",{{"itemID","4516|"},{"count","1|"}}));
        check(!a.inventory.quantity(4516) && sent(&pa,"1 `wUntrade-a-Box`` trashed.") && sent(&pa,"audio/trash.wav"),"confirmed trash");
        text(&pa,a,dialog("trash_item",{{"itemID","100|"},{"count","01"}}));
        check(a.inventory.quantity(100)==1,"ordinary trash");

        // Section 4: signs (HandleSignEdit @00614d10).
        world.foreground[24*100+11]=20; room().specials[24*100+11];
        check(use(&pa,a,32,11,24) && sent(&pa,"add_text_input|sign_text||") && sent(&pa,"end_dialog|sign_edit|Cancel|OK|"),"sign editor");
        text(&pa,a,tile("sign_edit",11,24,{{"sign_text","Hello|there"}}));
        check(room().specials[24*100+11].label=="Hellothere","sign text stored without separators");
        world.foreground[24*100+12]=1684; room().specials[24*100+12];
        text(&pa,a,tile("sign_edit",12,24,{{"sign_text","ABCDEFGHIJKL"}}));
        check(sent(&pa,"That door ID is too long!"),"path marker ID length");
        text(&pa,a,tile("sign_edit",12,24,{{"sign_text","a b"}}));
        check(sent(&pa,"spaces and special characters are not allowed"),"path marker characters");
        text(&pa,a,tile("sign_edit",12,24,{{"sign_text","`4ab"}}));
        check(room().specials[24*100+12].id=="AB" && sent(&pa,"That doorID is easy to guess."),"path marker ID uppercased with a weak-ID warning");
        place(a,12,24);
        world.foreground[24*100+13]=4470; room().specials[24*100+13];
        text(&pa,a,tile("sign_edit",13,24,{{"sign_text","brains"}}));
        check(sent(&pa,"You can't write in zombese!"),"zombie sign");
        text(&pa,a,tile("sign_edit",40,10,{{"sign_text","x"}}));
        check(sent(&pa,"Huh? The sign is gone!"),"sign out of reach");

        // Doors (HandleDoorEdit @00615950).
        world.foreground[24*100+12]=12; room().specials[24*100+12]=social::Special{};
        check(use(&pa,a,32,12,24) && sent(&pa,"add_text_input|door_target|Target World||24|") && sent(&pa,"add_text_input|door_id|ID (optional)||11|")
              && !sent(&pa,"checkbox_locked"),"door editor outside a lock");
        text(&pa,a,tile("door_edit",12,24,{{"door_target","ABCDEFGHIJKLMNOPQRSTUVWXY"},{"door_name","x"},{"door_id",""}}));
        check(sent(&pa,"That target world name is too long!"),"door target length");
        text(&pa,a,tile("door_edit",12,24,{{"door_target","start"},{"door_name",std::string(64,'x')},{"door_id",""}}));
        check(sent(&pa,"That door name is too long!"),"door label length");
        text(&pa,a,tile("door_edit",12,24,{{"door_target","start"},{"door_name","x"},{"door_id","ABCDEFGHIJKL"}}));
        check(sent(&pa,"That door ID is too long!"),"door ID length");
        text(&pa,a,tile("door_edit",12,24,{{"door_target","st art"},{"door_name","x"},{"door_id",""}}));
        check(sent(&pa,"spaces and special characters"),"door target characters");
        text(&pa,a,tile("door_edit",12,24,{{"door_target","start:main"},{"door_name","Go"},{"door_id","door1"}}));
        check(room().specials[24*100+12].target=="START:MAIN" && room().specials[24*100+12].id=="DOOR1" && room().specials[24*100+12].label=="Go"
              && sent(&pa,"easy to guess") && (world.fixture_tiles[24*100+12].flags&0x80),"door saved and public outside a lock");
        world.foreground[24*100+13]=762; room().specials[24*100+13]=social::Special{};
        check(use(&pa,a,32,13,24) && sent(&pa,"add_text_input|door_id|Password||23|"),"password door editor");
        text(&pa,a,tile("door_edit",13,24,{{"door_target",""},{"door_name","Secret"},{"door_id","open sesame"}}));
        check(dialogs::door_passwords["DLGTEST"][24*100+13]=="OPEN SESAME","door password stored");
        place(b,13,24);
        out.clear();
        check(dialogs::activate(&pb,b,13,24) && sent(&pb,"end_dialog|password_reply|Cancel|OK|"),"password prompt for visitors");
        text(&pb,b,tile("password_reply",13,24,{{"password","nope"}}));
        check(sent(&pb,"`4Wrong password!``"),"wrong password");
        text(&pb,b,tile("password_reply",13,24,{{"password","Open Sesame"}}));
        check(sent(&pb,"`2The door opens! But nothing is behind it.``"),"right password without a destination");
        place(b,30,24);
        text(&pb,b,tile("password_reply",13,24,{{"password","Open Sesame"}}));
        check(sent(&pb,"The door can't hear me say the password from this distance."),"password distance");

        // Gateway/boombox checkboxes need a lock; a Small Lock owned by Alice.
        world.foreground[24*100+14]=62;
        check(use(&pa,a,32,14,24) && sent(&pa,"This object has additional properties to edit if in a locked area."),"boombox outside a lock");
        world.foreground[23*100+14]=202;
        world.set_lock(23*100+14,202,int32_t(a.user_id()));
        for(unsigned x=12;x<=16;++x) world.fixture_tiles[24*100+x].parent=uint16_t(23*100+14);
        check(use(&pa,a,32,14,24) && sent(&pa,"add_checkbox|checkbox_public|Usable by public|0") && sent(&pa,"checkbox_silence"),"boombox in a lock");
        text(&pa,a,tile("boombox_edit",14,24,{{"checkbox_public","1"},{"checkbox_silence","1"}}));
        check((world.fixture_tiles[24*100+14].flags&0x280)==0x280,"boombox public and silenced bits");
        check(use(&pa,a,32,12,24) && sent(&pa,"add_checkbox|checkbox_locked|Is open to public|1"),"door editor in a lock");
        place(a,15,24);
        world.foreground[24*100+16]=428;
        check(use(&pa,a,32,16,24) && sent(&pa,"checkbox_playmod") && sent(&pa,"end_dialog|race_edit|Cancel|OK|"),"race flag options");
        text(&pa,a,tile("race_edit",16,24,{{"checkbox_playmod","1"},{"checkbox_death","0"}}));
        check(dialogs::race_options["DLGTEST"][24*100+16]==1,"race flag options stored");
        place(c,14,24);
        check(use(&pc,c,32,14,24) && sent(&pc,"I can't modify that!"),"visitor cannot edit boombox");

        // Section 3: GrowID (HandleGrowIDApply @00613b40).
        auto grow=[&](const std::string& name,const std::string& password,const std::string& verify,const std::string& email) {
            return text(&pc,c,dialog("growid_apply",{{"logon",name},{"password",password},{"password_verify",verify},{"email",email}}));
        };
        grow("a b","secret1","secret1","c@x.io"); check(sent(&pc,"can't have spaces"),"GrowID spaces");
        grow("ab!","secret1","secret1","c@x.io"); check(sent(&pc,"only use letters and numbers"),"GrowID characters");
        grow("Carol","secret1","secret2","c@x.io"); check(sent(&pc,"Passwords don't match."),"GrowID password match");
        grow("Carol","secret1","secret1","bad"); check(sent(&pc,"you'd better enter a real email"),"GrowID email");
        grow("Carol","ab","ab","c@x.io"); check(sent(&pc,"Your password must be between `$3`` and `$12`` characters long."),"GrowID password length");
        grow("Cb","secret1","secret1","c@x.io"); check(sent(&pc,"must be between `$3`` and `$12`` characters long.") && sent(&pc,"GrowID``"),"GrowID name length");
        grow("Admin","secret1","secret1","c@x.io"); check(sent(&pc,"has been `$reserved``"),"GrowID reserved name");
        grow("Carol","password","password","c@x.io"); check(sent(&pc,"That is not a safe password."),"GrowID weak password");
        grow("Carol","secret1","secret1","c@x.io");
        check(sent(&pc,"GrowID GET!") && sent(&pc,"audio/piano_nice.wav") && c.grow_id=="Carol" && c.account_id,"GrowID created");
        grow("Carol2","secret1","secret1","c@x.io");
        check(c.grow_id=="Carol","second GrowID refused");
        Session d; d.phase=Phase::world; d.id=10;
        out.clear(); dialogs::handle_text(&pc,d,items,dialog("growid_apply",{{"logon","carol"},{"password","secret1"},{"password_verify","secret1"},{"email","c@x.io"}}));
        check(sent(&pc,"someone else has already taken it."),"GrowID name taken");

        // Section 7: friends (OnInitiateFriendRequest @0071e5c0).
        place(a,13,24); place(b,14,24); place(c,40,24);
        text(&pa,a,dialog("popup",{{"netID","8|"},{"buttonClicked","friend_add"}}));
        check(sent(&pa,"Friend request sent to Bob") && sent(&pb,"`3FRIEND REQUEST:``"),"friend request");
        text(&pb,b,dialog("popup",{{"netID","7|"},{"buttonClicked","friend_add"}}));
        check(sent(&pa,"`3FRIEND ADDED:`` You're now friends with Bob!") && sent(&pb,"audio/love_in.wav"),"mutual request adds friends");
        text(&pa,a,dialog("popup",{{"netID","8|"},{"buttonClicked","friend_add"}}));
        check(sent(&pa,"That's already my friend!"),"already a friend");
        text(&pa,a,dialog("popup",{{"netID","9|"},{"buttonClicked","friend_add"}}));
        check(sent(&pa,"Too far away"),"friend distance");
        text(&pa,a,dialog("socialportal",{{"buttonClicked","showfriend"}}));
        check(sent(&pa,"1 of 1 `wFriends Online``") && sent(&pa,"`2ONLINE: ``Bob") && sent(&pa,"end_dialog|friends|||"),"friend list");
        text(&pa,a,dialog("friends",{{"buttonClicked",std::to_string(b.user_id())}}));
        check(sent(&pa,"end_dialog|friends_edit|||") && sent(&pa,"add_button|msg|"),"friend page");
        text(&pa,a,dialog("friends_message",{{"friendID",std::to_string(b.user_id())+"|"},{"buttonClicked","send"},{"text","hi bob"}}));
        check(sent(&pb,"From Alice: hi bob"),"friend message");
        text(&pa,a,dialog("friends_remove",{{"friendID",std::to_string(b.user_id())+"|"},{"buttonClicked","remove"}}));
        check(sent(&pa,"you are no longer friends with Bob") && !dialogs::friend_db[a.user_id()].friends.count(b.user_id())
              && !dialogs::friend_db[b.user_id()].friends.count(a.user_id()),"friend removal is mutual");

        // Section 5: other-player menu (OnRequestPlayerPopUpDialog @0062bc70) inside Alice's lock.
        place(b,14,24);
        text(&pa,a,{{"action","wrench"},{"netid","8"}});
        check(sent(&pa,"`wBob (`21``)``") && sent(&pa,"add_button|kick|`4Kick``") && sent(&pa,"add_button|friend_add|"),"player menu with kick");
        text(&pb,b,{{"action","wrench"},{"netid","7"}});
        check(!sent(&pb,"add_button|kick|"),"no kick without a lock");

        place(a,14,24);
        // Section 4: mailbox (HandleMailboxEdit @00653320) in Alice's lock.
        world.foreground[24*100+15]=656; room().specials[24*100+15]; social::write_special(24*100+15);
        check(world.fixture_tiles[24*100+15].extra==wire::Bytes({6,0,0,0,0,0,0,0}),"mailbox 5.63 extra");
        check(use(&pb,b,32,15,24) && sent(&pb,"Want to leave a message for the owner?"),"visitor mailbox");
        text(&pb,b,tile("mailbox_edit",15,24,{{"buttonClicked","send"},{"sign_text","hi"}}));
        check(sent(&pb,"That's not interesting enough to mail."),"short letter");
        for(int n=0;n<3;++n) text(&pb,b,tile("mailbox_edit",15,24,{{"buttonClicked","send"},{"sign_text","hello "+std::to_string(n)}}));
        check(sent(&pb,"You place your letter in the mailbox.") && (world.fixture_tiles[24*100+15].flags&0x40),"letter posted and flag set");
        text(&pb,b,tile("mailbox_edit",15,24,{{"buttonClicked","send"},{"sign_text","hello again"}}));
        check(sent(&pb,"Don't flood the mailbox."),"three letters per visitor");
        check(use(&pa,a,32,15,24) && sent(&pa,"You have `w3`` letters:"),"owner reads letters");
        check(use(&pa,a,18,15,24) && sent(&pa,"Empty it first."),"filled mailbox cannot be broken");
        text(&pa,a,tile("mailbox_edit",15,24,{{"buttonClicked","clear"}}));
        check(sent(&pa,"`2Mailbox emptied.``") && !(world.fixture_tiles[24*100+15].flags&0x40),"mailbox emptied");

        // Bulletin board (HandleBulletinEdit @00659650, HandleRemoveBulletin @00655d10).
        world.foreground[24*100+15]=658; room().specials[24*100+15]; social::write_special(24*100+15);
        text(&pb,b,tile("bulletin_edit",15,24,{{"buttonClicked","send"},{"sign_text","first post"}}));
        check(sent(&pb,"`2Bulletin posted.``"),"bulletin post");
        check(use(&pa,a,32,15,24) && sent(&pa,"edit0") && sent(&pa,"`wOwner Options"),"owner board view");
        text(&pa,a,tile("bulletin_edit",15,24,{{"checkbox_locked","0"},{"checkbox_hide","0"}}));
        text(&pb,b,tile("bulletin_edit",15,24,{{"buttonClicked","send"},{"sign_text","second post"}}));
        check(sent(&pb,"The board was just set to private!"),"private board");
        text(&pa,a,tile("remove_bulletin",15,24,{{"delete_index","0|"}}));
        check(sent(&pa,"`2Bulletin removed.``"),"bulletin removed");

        // Donation box (HandleGiveItem @006622e0).
        world.foreground[24*100+15]=0;
        use(&pa,a,1452,15,24); world.foreground[24*100+15]=1452; room().specials[24*100+15]; social::write_special(24*100+15);
        check(b.inventory.add(100,10),"donor items");
        text(&pb,b,tile("give_item",15,24,{{"itemID","100|"},{"count","4"},{"buttonClicked","give"}}));
        check(sent(&pb,"needs to warm up for 5 seconds"),"donation warm-up");
        containers::box(24*100+15).placed=0;
        text(&pb,b,tile("give_item",15,24,{{"itemID","100|"},{"count","4"},{"buttonClicked","give"},{"sign_text","enjoy"}}));
        check(b.inventory.quantity(100)==6 && sent(&pa,"places `54`` `2Apple`` into the Donation Box"),"donation given");
        text(&pb,b,tile("give_item",15,24,{{"itemID","3000|"},{"count","1"},{"buttonClicked","give"}}));
        check(sent(&pb,"You don't have that to give!"),"donation needs the item");
        text(&pa,a,tile("donation_box_edit",15,24,{{"buttonClicked","clear"}}));
        check(a.inventory.quantity(100)==5 && sent(&pa,"`2Box emptied.``"),"gifts retrieved");

        // Display block (OnDropItemOnDisplayBlock @006658e0).
        world.foreground[24*100+15]=0;
        use(&pa,a,2946,15,24); world.foreground[24*100+15]=2946; social::write_special(24*100+15);
        check(use(&pa,a,100,15,24) && sent(&pa,"Wait a few seconds!"),"display warm-up");
        containers::box(24*100+15).placed=0;
        check(use(&pb,b,100,15,24) && sent(&pb,"Only the block's owner can place items in it."),"display owner only");
        use(&pa,a,100,15,24);
        check(containers::displayed(24*100+15)==100 && a.inventory.quantity(100)==4,"item displayed");
        check(use(&pa,a,100,15,24) && sent(&pa,"Remove what's in there first!"),"display occupied");
        check(use(&pa,a,32,15,24) && sent(&pa,"An Apple is on display here.") && sent(&pa,"Pick it up"),"display view");
        text(&pa,a,tile("displayblock",15,24,{}));
        check(!containers::displayed(24*100+15) && a.inventory.quantity(100)==5,"display picked up");

        // Vending machine (HandleVendingMachineDialog @006912b0).
        world.foreground[24*100+15]=2978; social::write_special(24*100+15);
        text(&pa,a,tile("vending",15,24,{{"stockitem","100|"}}));
        check(containers::vend_item(24*100+15)==100 && !a.inventory.quantity(100) && containers::box(24*100+15).stock==5,"vending stocked");
        text(&pa,a,tile("vending",15,24,{{"setprice","2"},{"chk_peritem","1"},{"chk_perlock","1"}}));
        check(sent(&pa,"You can't have it both ways."),"vending price mode");
        text(&pa,a,tile("vending",15,24,{{"setprice","20001"},{"chk_peritem","1"},{"chk_perlock","0"}}));
        check(sent(&pa,"Well, that's a silly price."),"vending price cap");
        text(&pa,a,tile("vending",15,24,{{"setprice","2"},{"chk_peritem","1"},{"chk_perlock","0"}}));
        check(containers::vend_price(24*100+15)==2 && sent(&pb,"changed the price of"),"vending price set");
        place(b,15,24);
        check(b.inventory.add(242,5),"buyer locks");
        check(use(&pb,b,32,15,24) && sent(&pb,"on sale for 2 World Locks each") && sent(&pb,"buycount"),"customer view");
        const Fields buy={{"expectprice","2|"},{"expectitem","100|"},{"buycount","3"}};
        text(&pb,b,tile("vending",15,24,buy));
        check(sent(&pb,"You can't afford that many!"),"vending affordability");
        auto two=buy; two["buycount"]="2";
        text(&pb,b,tile("vending",15,24,two));
        check(sent(&pb,"Purchase Confirmation") && b.inventory.quantity(242)==5,"two-step purchase");
        auto stale=two; stale["expectprice"]="1|"; stale["verify"]="1|";
        text(&pb,b,tile("vending",15,24,stale));
        check(sent(&pb,"The Vending Machine has changed!"),"vending price change detected");
        two["verify"]="1|";
        text(&pb,b,tile("vending",15,24,two));
        check(b.inventory.quantity(100)==8 && b.inventory.quantity(242)==1 && containers::box(24*100+15).earned==4
              && sent(&pa,"audio/cash_register.wav"),"vending purchase");
        text(&pa,a,tile("vending",15,24,{{"buttonClicked","withdraw"}}));
        check(a.inventory.quantity(242)==4 && !containers::box(24*100+15).earned,"vending earnings withdrawn");
        text(&pa,a,tile("vending",15,24,{{"buttonClicked","pullstock"}}));
        check(a.inventory.quantity(100)==3 && !containers::vend_item(24*100+15),"vending emptied");
        {
            gameplay::Inventory bag; bag.add(1796,2); bag.add(242,3);
            check(containers::pay_locks(bag,150) && bag.quantity(1796)==0 && bag.quantity(242)==53,"diamond lock change");
            check(containers::vend_cost(-5,10)==2u && !containers::vend_cost(-5,7) && containers::vend_cost(3,4)==12u,"vending lot prices");
        }

        // Section 1: trade messages (StartTradingWith, AbortTradeWithMessage).
        place(a,10,24); place(b,11,24);
        out.clear(); modern_trade::handle(&pa,a,{{"action","trade_started"},{"netid","8"}},{});
        check(sent(&pb,"`#TRADE ALERT:``") && sent(&pb,"audio/cash_register.wav"),"trade request alert");
        out.clear(); modern_trade::handle(&pb,b,{{"action","trade_started"},{"netid","7"}},{});
        check(modern_trade::sides.count(&pa) && modern_trade::sides.count(&pb),"mutual trade request starts a trade");
        out.clear(); dialogs::handle_text(&pa,a,items,{{"action","drop"},{"itemID","242"}});
        check(sent(&pb,"Canceling trade since `wAlice`` is so busy.") && !modern_trade::sides.count(&pb),"dropping cancels a trade");
        text(&pa,a,{{"action","drop"},{"itemID","242"}});
        check(sent(&pa,"You can't drop items right now."),"drop cooldown after trade");

        test_outbox=nullptr;
        room().players.clear();
        worlds.select("");
        worlds.rooms.erase("DLGTEST");
        log("SELF-TEST PASS: dialogs (drop, trash, sign, door, password, checkboxes, GrowID, friends, player menu, mailbox, bulletin, donation, display, vending, trade messages).");
        return 0;
    } catch(const std::exception& e) {
        test_outbox=nullptr;
        log(std::string("SELF-TEST FAIL: ")+e.what());
        return 1;
    }
}
