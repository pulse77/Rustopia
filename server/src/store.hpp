// SPDX-License-Identifier: MIT
#pragma once
#include "tree_fruit.hpp"

// Store: StoreDB::Init @007dc660 catalogue, ClientStore::OnPurchaseItem
// @005e2c30 and GivePlayerStuffHeBought @005dd880
// (docs/research/server-parity/playmods-store.md 5). Page records use the 5.63
// OnStoreRequest grammar of client/src/dialog_fixtures/modern-store-468.txt.
// Real-money products are a local mock: they always succeed, credit the gems
// and are logged. No payment or external call is made.
namespace store {
using store_data::Product;
using store_data::Payload;
constexpr uint16_t growtoken=1486;
constexpr unsigned first_slots=16, max_slots=196, slot_step=10;
inline std::vector<const Product*> catalogue;
inline std::vector<std::pair<uint16_t,uint16_t>> seeds, clothes; // (item, rarity)
inline std::vector<std::string> names;
inline std::vector<uint8_t> stack_max;
inline bool tokens=false;

// Payload types of ClientStore::ConvertPayloadToList @005df080: 1 random seeds,
// 2 random clothing, 3 Heartstone contents, 4 one Maw of Growganoth gift for
// rarity 75, 5 the item itself, 6 a colour of the item's family, 7 a colour that
// is worn on the same body part, 9 and 10 the assortments below.
inline uint16_t (*heartstone)()=nullptr;                // seasonal_holidays.hpp
inline uint16_t (*maw_gift)(unsigned,unsigned)=nullptr; // growganoth.hpp
constexpr uint16_t sports[]={0xb40,0xb3e,0xb48,0xb46,0xb5a,0xb4a}; // type 10; type 9 is 0xa58..0xa86
inline std::vector<uint8_t> clothing;
inline std::vector<uint16_t> flags;
inline bool supported(const Payload& p) { return p.type<=7 || p.type==9 || p.type==10; }
template<class Random>
inline uint16_t draw(const Payload& p,Random& random) { // 0 = nothing to give
    const auto colour=[&] { return tree_fruit::choose(p.item,p.item<flags.size()?flags[p.item]:0,random); };
    switch(p.type) {
        case 3: return heartstone?heartstone():0;
        case 4: return maw_gift?maw_gift(75,1):0;
        case 6: return colour();
        case 7: {
            const auto part=[](uint16_t id) { return id<clothing.size()?int(clothing[id]):-1; };
            for(int tries=0;tries<10000;++tries) if(const auto id=colour(); part(id)==part(p.item)) return id;
            return p.item;
        }
        case 9: return uint16_t(0xa58+2*int(random(24)));
        case 10: return sports[size_t(random(std::size(sports)))];
        default: return p.item;
    }
}
// OnRequestStoreDialog @005dfb80: which Home products are shown today.
inline bool on_sale(const Product& p) {
    struct Season { const char* code; int holiday; uint16_t heart_item; }; // the item must be unlocked by the Growch too
    static constexpr Season seasons[]={{"valentines",1,0},{"stpats_pack",2,0},{"easter_pack",3,0},{"riding_bee",3,0},{"pinata_whistle",5,0},
        {"summer_pack",6,0},{"harvest_pack",7,0},{"solar_collector",7,0},{"party_box",10,0},{"riding_raven",8,0},{"growganoth",8,0},
        {"spirit_hat",8,0},{"weather_snowy",9,0},{"polar_bear",9,0x572},{"ice_horse",9,0x8a6},{"snow_rod",9,0x8aa}};
    if(std::string(p.page)!="main") return true;
    const std::string code=p.code;
    for(const auto& s:seasons) if(code==s.code)
        return holidays::legacy==s.holiday && (!s.heart_item || (gameplay::World::holiday_splice && gameplay::World::holiday_splice(s.heart_item).empty()));
    if(code=="apocalypse") return holidays::active(holidays::zombie) && !zombies::effects();
    if(code=="cosmic_cape") return holidays::active(holidays::comet);
    if(code=="balloon_pack") return faction_warz::running();
    return true;
}
inline void configure(const wire::Items& items) {
    catalogue.clear(); seeds.clear(); clothes.clear();
    names=items.names; stack_max=items.max_amount; clothing=items.clothing; flags.assign(items.flags.begin(),items.flags.end());
    auto named=[&](uint16_t id,const char* name) { return id<names.size() && names[id]==name; };
    tokens=named(growtoken,"Growtoken");
    for(const auto& product:store_data::products) {
        bool ok=product.cost>=0 || tokens;
        for(uint8_t i=0;i<product.payload_count && ok;++i) {
            const auto& p=product.payload[i];
            ok=supported(p) && (!p.item || named(p.item,p.name));
        }
        bool duplicate=false;
        for(const auto* known:catalogue) duplicate|=std::string(known->code)==product.code && std::string(known->page)==product.page;
        if(ok && !duplicate) catalogue.push_back(&product);
    }
    // StoreDB random pools: seeds and wearable items by rarity, excluding 999.
    for(size_t id=0;id<items.count && id<items.rarity.size();++id) {
        const auto rarity=items.rarity[id];
        if(!rarity || rarity>=999 || (id<items.flags.size() && (items.flags[id]&gameplay::World::untradeable))) continue;
        if(id<items.actions.size() && items.actions[id]==19) seeds.emplace_back(uint16_t(id),rarity);
        else if(id<items.clothing.size() && items.clothing[id]<9) clothes.emplace_back(uint16_t(id),rarity);
    }
}
inline const Product* find(const std::string& code) {
    for(const auto* p:catalogue) if(code==p->code) return p;
    return nullptr;
}
// StoreItem::GetGemCost @007da660.
inline unsigned backpack_cost(unsigned slots) {
    const unsigned steps=(slots>first_slots?slots-first_slots:0)/10;
    return 100+100*steps*steps;
}
inline bool is_backpack(const Product& p) { return std::string(p.code)=="upgrade_backpack"; }
inline int32_t price(const Product& p,const Session& s) {
    return is_backpack(p)?int32_t(backpack_cost(s.inventory.slots)):p.cost;
}
inline std::string item_name(uint16_t id) { return id<names.size()?names[id]:std::to_string(id); }

struct Purchase {
    bool ok=false;
    std::string text, sound;
    unsigned gems_spent=0;
};
// ClientStore::OnPurchaseItem: currency, then free slots and stack room for
// every payload entry, then deduct and grant. Random payloads are drawn first.
template<class Random>
inline Purchase buy(Session& s,const Product& p,Random& random) {
    Purchase r;
    const auto cost=price(p,s);
    const bool token=cost<0;
    const unsigned have=token?s.inventory.quantity(growtoken):s.mock_gems;
    const unsigned need=unsigned(token?-cost:cost);
    const std::string unit=token?"Growtokens":"Gems";
    if(have<need) {
        r.text="You can't afford "+std::string(p.title)+"!  You're `$"+std::to_string(need-have)+"`` "+unit+" short.";
        r.sound="audio/bleep_fail.wav"; return r;
    }
    std::vector<std::pair<uint16_t,unsigned>> grant;
    unsigned add_slots=0;
    for(uint8_t i=0;i<p.payload_count;++i) {
        const auto& entry=p.payload[i];
        if(entry.slots) { add_slots+=entry.slots; continue; }
        if(entry.type==1 || entry.type==2) {
            std::vector<uint16_t> pool;
            for(auto [id,rarity]:entry.type==1?seeds:clothes)
                if(rarity>=entry.rarity_min && rarity<=entry.rarity_max) pool.push_back(id);
            if(pool.empty()) { r.text="That item isn't available on this server."; return r; }
            for(unsigned n=0;n<entry.count;++n) grant.emplace_back(pool[random(pool.size())],1);
        } else if(entry.type==3 || entry.type==4 || entry.type>=9) {
            for(unsigned n=0;n<entry.count;++n) {
                const auto id=draw(entry,random);
                if(!id || id>=names.size()) { r.text="That item isn't available on this server."; return r; }
                grant.emplace_back(id,1);
            }
        } else grant.emplace_back(draw(entry,random),entry.count);
    }
    std::map<uint16_t,unsigned> merged;
    for(auto [id,count]:grant) merged[id]+=count;
    if(add_slots && s.inventory.slots+add_slots>max_slots) {
        r.text="Your backpack can't be expanded anymore or it will technically become a tent."; return r;
    }
    unsigned new_stacks=0;
    for(auto [id,count]:merged) {
        if(!s.inventory.quantity(id)) ++new_stacks;
        const unsigned cap=id<stack_max.size() && stack_max[id]?stack_max[id]:200;
        if(s.inventory.quantity(id)+count>std::min(cap,200u)) { r.text="You can't fit all that in your backpack!"; return r; }
    }
    const unsigned used=unsigned(s.inventory.items.size())+2+(s.inventory.dirt?1:0);
    const unsigned free=s.inventory.slots>used?s.inventory.slots-used:0;
    if(new_stacks>free) {
        r.text="You'll need "+std::to_string(new_stacks)+" slots free to buy that! You have "+std::to_string(free)+" slots.";
        return r;
    }
    auto next=s.inventory;
    if(token && !next.remove(growtoken,need)) return r;
    for(auto [id,count]:merged) if(!next.add(id,count)) { r.text="You can't fit all that in your backpack!"; return r; }
    next.slots+=add_slots;
    s.inventory=next;
    if(!token) { s.mock_gems-=need; r.gems_spent=need; }
    std::string received;
    if(add_slots) received="+"+std::to_string(add_slots)+" Backpack Slots";
    for(auto [id,count]:merged) received+=(received.empty()?"":", ")+std::to_string(count)+" "+item_name(id);
    r.text="You've purchased "+std::string(p.title)+" for `$"+std::to_string(need)+"`` "+unit+".\nYou have `$"
        +std::to_string(token?s.inventory.quantity(growtoken):s.mock_gems)+"`` "+unit+" left.\n\n`5Received: ``"+received;
    r.sound="audio/piano_nice.wav"; r.ok=true;
    return r;
}
// Page selection, ClientStore::GoToPage @005e1f30. 5.63 shows gem packs on Home.
inline std::string page_of(const std::string& code) {
    std::string page=code;
    if(page.size()>5 && page.compare(page.size()-5,5,"_menu")==0) page.resize(page.size()-5);
    if(page=="iap") page="main";
    for(const char* known:{"main","locks","itempack","bigitems","weather","token","vouchers"})
        if(page==known) return page;
    return {};
}
inline std::string payload_text(const Product& p) {
    std::string out;
    for(uint8_t i=0;i<p.payload_count;++i) {
        const auto& e=p.payload[i];
        std::string part;
        if(e.slots) part=std::to_string(e.slots)+" Additional Backpack Slots";
        else if(e.type==1) part=std::to_string(e.count)+" Random Seeds";
        else if(e.type==2) part=std::to_string(e.count)+" Randomly Wearable Items";
        else if(e.type==3) part="A random assortment of Valentine's surprises";
        else if(e.type==4) part="a random Halloween item";
        else if(e.type==9) part=std::to_string(e.count)+" random Fashion Clothing";
        else if(e.type==10) part="randomly one of six `#Rare`` sports items";
        else part=std::to_string(e.count)+" "+item_name(e.item);
        out+=(out.empty()?"":", ")+part;
    }
    if(p.usd_cents) out=std::to_string(p.gems)+" Gems (local mock purchase, no payment)";
    return out;
}
inline std::string page(const Session& s,const std::string& name) {
    // StoreDB page texts: OnRequestLocksPage @005d82b0, OnRequestTokenPage @005ddd60;
    // the Home and Locks wording follows the 5.63 capture.
    std::string description;
    if(name=="main") description="Welcome to the `2Growtopia Store``! Select the item you'd like more info on.`o `wWant to get `5Supporter`` status? Any Gem purchase will make you one.``";
    else if(name=="locks") description="`2Locks And Stuff!``  Select the item you'd like more info on, or BACK to go back.";
    else if(name=="token") description="`2Spend your Growtokens!`` (You have `5"+std::to_string(s.inventory.quantity(growtoken))
        +"``) You earn Growtokens from Crazy Jim and Sales-Man. Tap the item you'd like more info on, or BACK to go back.";
    else if(name=="vouchers") description="`2Voucher Items!`` There are no voucher items on this server.";
    else description="Tap the item you'd like more info on, or BACK to go back.";
    std::string out="set_description_text|"+description+"\nenable_tabs|1\n";
    struct Tab { const char* code; const char* title; int y; const char* text; };
    static const Tab tabs[]={{"main","Home",0,""},{"locks","Locks And Stuff",1,""},{"itempack","Item Packs",3,""},
        {"bigitems","Awesome Items",4,""},{"weather","Weather Machines",5,"Tired of the same sunny sky?  We offer alternatives within..."},
        {"token","Growtoken Items",2,""},{"vouchers","Voucher Items",6,""}};
    for(const auto& tab:tabs)
        out+="add_tab_button|"+std::string(tab.code)+"_menu|"+tab.title+"|interface/large/btn_shop2.rttex|"+tab.text+"|"
            +(name==tab.code?"1":"0")+"|"+std::to_string(tab.y)+"|0|0||||-1|-1|||0|0|CustomParams:|\n";
    auto button=[&](const Product& p) {
        if(!on_sale(p) || (is_backpack(p) && s.inventory.slots+slot_step>=max_slots+1)) return;
        out+="add_button|"+std::string(p.code)+"|"+p.title+"|interface/large/store_buttons/"+p.texture+".rttex|`2You Get:`` "
            +payload_text(p)+".|"+std::to_string(p.frame_x)+"|"+std::to_string(p.frame_y)+"|"+std::to_string(price(p,s))
            +"|0|||-1|-1||-1|-1||1||||||0|0|CustomParams:|\n";
    };
    for(const auto* p:catalogue) if(name=="main" && std::string(p->page)=="iap") button(*p);
    for(const auto* p:catalogue) if(name==p->page) button(*p);
    return out;
}
// action|store, action|buy item|<code>, action|storenavigate item|<code>.
inline bool handle(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    using V=wire::Variant;
    const auto action=field(f,"action");
    if(s.phase!=Phase::world || (action!="store" && action!="buy" && action!="storenavigate")) return false;
    const auto code=action=="store"?std::string("main"):field(f,"item");
    if(const auto target=page_of(code); !target.empty()) {
        call(peer,{V::str("OnStoreRequest"),V::str(page(s,target))}); return true;
    }
    const auto* product=action=="buy"?find(code):nullptr;
    if(!product) { log("Error, "+printable(s.name)+" tried to buy "+printable(code)); return true; }
    if(product->usd_cents) {
        s.mock_gems=unsigned(std::min<uint64_t>(UINT32_MAX>>1,uint64_t(s.mock_gems)+product->gems));
        log("IAP_MOCK code="+std::string(product->code)+" usd_cents="+std::to_string(product->usd_cents)
            +" gems="+std::to_string(product->gems)+" user="+std::to_string(s.user_id())+" (no payment)");
        call(peer,{V::str("OnSetBux"),V::uint(s.mock_gems)});
        call(peer,{V::str("OnStorePurchaseResult"),V::str("You've purchased "+std::string(product->title)
            +" (local mock, no payment).\nYou have `$"+std::to_string(s.mock_gems)+"`` Gems.")});
        call_target(peer,s.id,{V::str("OnPlayPositioned"),V::str("audio/piano_nice.wav")});
        // StoreDB::OnBoughtItem @007e90d0: any purchase grants Supporter.
        achievements::announce(peer,s,achievements::credit(s.progress,30,1,false));
        achievements::record(peer,s,achievements::gem_balance,s.mock_gems);
        return true;
    }
    static std::mt19937 rng{std::random_device{}()};
    auto random=[](size_t n) { return size_t(rng()%n); };
    const auto result=buy(s,*product,random);
    if(result.ok) {
        call(peer,{V::str("OnSetBux"),V::uint(s.mock_gems)});
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        log("STORE bought="+std::string(product->code)+" user="+std::to_string(s.user_id()));
    }
    call(peer,{V::str("OnStorePurchaseResult"),V::str(result.text)});
    if(!result.sound.empty()) call_target(peer,s.id,{V::str("OnPlayPositioned"),V::str(result.sound)});
    if(result.gems_spent) {
        s.progress.gems_spent+=result.gems_spent;
        achievements::record(peer,s,achievements::gems_spent,int64_t(s.progress.gems_spent));
    }
    if(result.ok && is_backpack(*product)) achievements::record(peer,s,achievements::backpack,s.inventory.slots);
    if(result.ok) quests::bought(peer,s,product->code); // OnPurchaseItem @005e347f/@005e41e6: Epic Quests 15, 16
    return true;
}
} // namespace store
