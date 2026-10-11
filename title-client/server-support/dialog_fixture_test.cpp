#include <algorithm>
#include <cassert>
#include <cstdint>
#include <map>
#include <string>
#include <vector>
struct ENetPeer {};
enum class Phase { menu, world };
struct Session {
    Phase phase=Phase::world;
    struct Inventory { unsigned quantity(uint16_t id) const { return id==2?10:0; } } inventory;
};
namespace wire {
struct Items { unsigned count=100; };
struct Variant {
    std::string text;
    static Variant str(const std::string& text) { return {text}; }
};
}
static std::vector<wire::Variant> sent;
static void call(ENetPeer*,const std::vector<wire::Variant>& args) { sent=args; }
static void log(const std::string&) {}
static std::string printable(const std::string& s) { return s; }
static std::string field(const std::map<std::string,std::string>& f,const std::string& key) {
    auto i=f.find(key); return i==f.end()?"":i->second;
}
#include "dialog_fixture.hpp"
int main() {
    Session session; wire::Items items;
    for(const std::string action:{"drop","trash","info"}) {
        sent.clear();
        assert(dialog_fixture(nullptr,session,items,{{"action",action},{"itemID","2"}}));
        assert(sent.size()==2 && sent[0].text=="OnDialogRequest");
        assert(sent[1].text.find("end_dialog|probe_"+action+"|")!=std::string::npos);
        assert(sent[1].text.find("embed_data|itemID|2\n")!=std::string::npos);
        assert((sent[1].text.find("add_text_input|count|")!=std::string::npos)==(action!="info"));
        assert(session.inventory.quantity(2)==10);
    }
    sent.clear();
    assert(dialog_fixture(nullptr,session,items,{{"action","drop"},{"","itemID|2"}}));
    assert(sent.size()==2);
    for(const std::string id:{"", "-2", "2|5", "100000", "65538", "999", "18"}) {
        sent.clear();
        assert(dialog_fixture(nullptr,session,items,{{"action","drop"},{"itemID",id}}));
        assert(sent.empty());
    }
    sent.clear();
    assert(dialog_fixture(nullptr,session,items,{{"action","dialog_return"},{"dialog_name","probe_drop"},{"count","10"}}));
    assert(sent.empty() && session.inventory.quantity(2)==10);
    session.phase=Phase::menu;
    assert(!dialog_fixture(nullptr,session,items,{{"action","drop"},{"itemID","2"}}));
    session.phase=Phase::world;
    assert(!dialog_fixture(nullptr,session,items,{{"action","input"}}));
}
