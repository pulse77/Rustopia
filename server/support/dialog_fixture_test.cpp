#include <algorithm>
#include <cassert>
#include <map>
#include <string>
#include <vector>
#include "../../GrowtopiaServer/server/gameplay.hpp"
#include "../../GrowtopiaServer/server/items.hpp"
constexpr int ENET_PEER_STATE_CONNECTED=1;
struct ENetPeer {int state=1;};
enum class Phase { menu, world };
struct Session {
    Phase phase=Phase::world;
    gameplay::Inventory inventory;
    float x=1600,y=768; uint64_t respawn_at=0; wire::Bytes movement;
    std::string fixture_action; uint16_t fixture_item=0;
    unsigned fixture_quantity=0,fixture_amount=0,fixture_token=0; uint64_t fixture_until=0;
    uint32_t user_id() const {return 1;}
};
static gameplay::World test_game;
static std::map<ENetPeer*,Session*> world_players;
static std::vector<wire::Variant> sent;
static void call(ENetPeer*,const std::vector<wire::Variant>& args) {sent=args;}
static void send_bytes(ENetPeer*,const wire::Bytes&) {}
static void say(ENetPeer*,const std::string&) {}
static void log(const std::string&) {}
static std::string field(const std::map<std::string,std::string>& f,const std::string& key) {
    auto i=f.find(key); return i==f.end()?"":i->second;
}
#include "dialog_fixture.hpp"
int main() {
    Session s; wire::Items items; items.count=1000;
    test_game.foreground.resize(6000); test_game.background.resize(6000); s.inventory.add(2,10);
    auto open=[&](std::string action) {sent.clear(); assert(dialog_fixture(nullptr,s,items,{{"action",action},{"itemID","2"}})); assert(sent.size()==2);};
    auto submit=[&](std::string count,std::string name="probe_drop",std::string id="2|") {
        assert(dialog_fixture(nullptr,s,items,{{"action","dialog_return"},{"dialog_name",name},{"itemID",id},{"fixtureToken",std::to_string(s.fixture_token)+"|"},{"count",count}}));
    };
    for(auto count:{"0","-1","201","11","1|","abc","999999"}) {open("drop"); submit(count); assert(s.inventory.quantity(2)==10 && test_game.drops.empty());}
    open("drop"); submit("1","probe_drop","18|"); assert(s.inventory.quantity(2)==10);
    open("drop"); s.inventory.remove(2,1); submit("1"); assert(s.inventory.quantity(2)==9 && test_game.drops.empty()); s.inventory.add(2,1);
    open("drop"); s.fixture_until=0; submit("1"); assert(s.inventory.quantity(2)==10);
    open("drop"); ++s.fixture_token; assert(dialog_fixture(nullptr,s,items,{{"action","dialog_return"},{"dialog_name","probe_drop"},{"itemID","2|"},{"fixtureToken",std::to_string(s.fixture_token-1)+"|"},{"count","1"}})); assert(s.inventory.quantity(2)==10);
    test_game.foreground[0]=242; test_game.set_lock(0,242,2,{},false);
    open("drop"); submit("3"); assert(s.inventory.quantity(2)==10 && test_game.drops.empty());
    test_game.set_lock(0,242,1,{},false);
    open("drop"); submit("3"); assert(s.inventory.quantity(2)==7 && test_game.drops.size()==1 && test_game.drops.begin()->second.amount==3);
    assert(test_game.drops.begin()->second.x==1640 && test_game.drops.begin()->second.y==776); // Default right-facing throw.
    submit("3"); assert(s.inventory.quantity(2)==7 && test_game.drops.size()==1); // Replay consumes nothing.
    open("trash"); submit("4","probe_trash"); assert(s.inventory.quantity(2)==7 && s.fixture_action=="trash_confirm");
    submit("","probe_trash_confirm"); assert(s.inventory.quantity(2)==3 && test_game.drops.size()==1);
    open("trash"); submit("1","probe_trash"); s.inventory.remove(2,1); submit("","probe_trash_confirm"); assert(s.inventory.quantity(2)==2); // Recheck at confirmation.
    open("info"); submit("","probe_info"); assert(s.inventory.quantity(2)==2);
    s.movement=wire::update(0,{}); wire::put32(s.movement,16,0x10);
    open("drop"); submit("1"); assert(s.inventory.quantity(2)==1 && test_game.drops.size()==2);
    assert(test_game.drops.rbegin()->second.x==1576 && test_game.drops.rbegin()->second.y==776);
    s.x=0; open("drop"); submit("1"); assert(s.inventory.quantity(2)==1 && test_game.drops.size()==2); // Reject left edge.
    s.x=3168; wire::put32(s.movement,16,0); open("drop"); submit("1"); assert(s.inventory.quantity(2)==1 && test_game.drops.size()==2); // Reject right edge.
    s.x=1600;
    // Target permissions are evaluated on the throw destination, not actor feet.
    test_game.set_lock(2451,202,2,{},false);
    open("drop"); submit("1"); assert(s.inventory.quantity(2)==1 && test_game.drops.size()==2);
    wire::put32(s.movement,16,0x10); open("drop"); submit("1"); assert(s.inventory.quantity(2)==0 && test_game.drops.size()==3);
    s.phase=Phase::menu; dialog_fixture(nullptr,s,items,{{"action","drop"},{"itemID","2"}}); assert(s.fixture_action.empty());
}
