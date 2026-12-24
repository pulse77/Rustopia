// SPDX-License-Identifier: MIT
#pragma once
// Supporter and Super Supporter status, the IAP and Tapjoy order book, and the player
// side of buying Gems. LOCAL MOCK: no store, bank or web service is contacted and no
// payment data is accepted. Goods arrive only through the two explicit mock purchases:
// a gem pack on the store page, or /mockorder typed by a super moderator.
namespace supporter {
using V=wire::Variant;
// PlayerProgress::stats of this server; 1000-1004 are in seasonal_holidays.hpp, 1008 is
// also read by super_supporter() in session.hpp. Money is in US cents.
enum Stat : uint16_t { spent_total=1005, spent_today=1006, spent_day=1007, super_flag=super_supporter_stat,
                       iap_gems=1009, tapjoy_gems=1011, status_hidden=1012 };
constexpr int64_t supporter_score=3500, super_score=87500;      // 006d017f, 006d030a
constexpr int64_t daily_limit=4995, daily_limit_raised=100000;  // BoughtTooManyCoinsToday @00516710
constexpr int warp_cooldown=15;                                 // GameServer +0xf0, constructor 004f821e
constexpr const char* cash="interface/cash_icon_overlay.rttex";
constexpr const char* failed_icon="interface/atomic_button.rttex";

inline int64_t get_stat(const Session& s,uint16_t id) { const auto f=s.progress.stats.find(id); return f==s.progress.stats.end()?0:f->second; }
inline void set_stat(Session& s,uint16_t id,int64_t n) {
    if(n) s.progress.stats[id]=int32_t(std::clamp<int64_t>(n,0,INT32_MAX)); else s.progress.stats.erase(id);
}
inline void notify(ENetPeer* peer,const std::string& text,const std::string& sound,const std::string& image,int delay) { // AddNotification @00528d10
    send_bytes(peer,wire::update(1,wire::variants({V::str("OnAddNotification"),V::str(image),V::str(text),V::str(sound),V::uint(0)}),-1,delay));
}
// GameClient::GiveSupporterAccessIfNeeded @0053a4f0 and GiveSSupporterAccessIfNeeded @0053a980.
inline void give(ENetPeer* peer,Session& s) {
    if(is_supporter(s)) return;
    notify(peer,"You've unlocked bonus `$skin colors``!","audio/secret.wav",cash,3000);
    notify(peer,"You've unlocked the `$Recycle`` option!","audio/secret.wav",cash,6000);
    achievements::announce(peer,s,achievements::credit(s.progress,30,1,false));
    send_gems(peer,s);
}
inline void give_super(ENetPeer* peer,Session& s) {
    if(super_supporter(s)) return;
    notify(peer,"You've unlocked `5Super Supporter`` `$skin colors``!","audio/secret.wav",cash,3000);
    notify(peer,"You've unlocked the `5Super Supporter`` only command `5/warp``!","audio/secret.wav",cash,6000);
    set_stat(s,super_flag,1);
    send_gems(peer,s);
}
inline int64_t score(const Session& s) { return get_stat(s,spent_total)*3500/100+get_stat(s,tapjoy_gems); }
// CheckRecyclerStuffAndShowNag @006d0110.
inline void check(ENetPeer* peer,Session& s) {
    if(!is_supporter(s)) {
        if(get_stat(s,tapjoy_gems)<supporter_score) {
            say(peer,"`6> Earn `w"+std::to_string(supporter_score-get_stat(s,tapjoy_gems))+"`` more Gems via `5Tapjoy`` or buy `5any IAP`` to unlock the `5Recycler`` option.``");
            return;
        }
        give(peer,s);
    }
    if(super_supporter(s)) return;
    if(score(s)>=super_score) { give_super(peer,s); return; }
    say(peer,"`6> Earn `w"+std::to_string(super_score-score(s))+"`` more Gems via `5Tapjoy`` or buy $25 (usd) worth of IAP total to become a `5Super Supporter``! (includes more skin colors and the /warp command)");
}
// HolidayAdjustGemPurchase @0073c240: a quarter more on St. Patrick's Day, Easter's
// follow-up (4) and the Anniversary; moderators get twice as much.
inline unsigned holiday_gems(unsigned gems,int holiday,bool twice) {
    if(holiday==2 || holiday==4 || holiday==10) gems+=gems/4;
    return twice?gems*2:gems;
}
inline bool too_much_today(const Session& s) {
    return get_stat(s,spent_day)==side::wall_day() && get_stat(s,spent_today)>(moderation::is_mod(s)?daily_limit_raised:daily_limit);
}
inline void disable_iap(ENetPeer* peer) { call(peer,{V::str("OnDisableRemoveIAPScreen")}); } // SendDisableRemoteIAPScreen @005170b0, spelled so
inline void confirm_iap(ENetPeer* peer,uint32_t id) { call(peer,{V::str("OnSendIAPConfirmation"),V::uint(id)}); } // SendIAPConfirmation @0052f8a0
inline void add_gems(ENetPeer* peer,Session& s,unsigned gems) {
    s.mock_gems=unsigned(std::min<uint64_t>(UINT32_MAX>>1,uint64_t(s.mock_gems)+gems));
    send_gems(peer,s);
    achievements::record(peer,s,achievements::gem_balance,s.mock_gems);
}

// ---- orders: OrdersDB @00821f20, ProcessOrder @006d14d0 ----
struct Order { uint32_t id=0; int32_t user=0; unsigned gems=0; std::string product, failure; bool active=true, notified=false; };
inline std::vector<Order> orders; // until the server stops
inline uint32_t queue(int32_t user,unsigned gems,const std::string& product,const std::string& failure="") {
    if(orders.size()>=1000) orders.erase(orders.begin());
    orders.push_back({orders.empty()?1:orders.back().id+1,user,gems,product,failure});
    log("IAP_MOCK order="+std::to_string(orders.back().id)+" user="+std::to_string(user)+" gems="+std::to_string(gems)+" product="+printable(product)+" (no payment)");
    return orders.back().id;
}
// Every open order of this player. `earlier`: it was made while the player was away
// (CheckForPreviouslyProcessedOrders @006d06b0, on entering a world).
inline void process(ENetPeer* peer,Session& s,bool earlier) {
    bool paid=false;
    for(size_t i=0;i<orders.size();++i) {
        auto o=orders[i];
        if(!o.active || o.user!=int32_t(s.user_id())) continue;
        orders[i].active=false; orders[i].notified=true;
        if(!o.failure.empty()) {
            notify(peer,(earlier?"`wA previous IAP order failed, reason: `4":"`wYour IAP order failed: `4")+o.failure+"``","audio/hub_open.wav",failed_icon,0);
            continue;
        }
        add_gems(peer,s,o.gems);
        set_stat(s,tapjoy_gems,get_stat(s,tapjoy_gems)+o.gems);
        notify(peer,"You got `w"+std::to_string(o.gems)+(earlier?"`` Gems``!":"`` Gems from `5Tapjoy``!``!"),"audio/secret.wav",cash,0);
        paid=true;
    }
    if(paid) check(peer,s);
}
// StoreDB::OnBoughtItem @007e90d0 for a gem pack of the store page.
inline unsigned bought(ENetPeer* peer,Session& s,const store_data::Product& p) {
    const std::string code=p.code;
    const auto gems=holiday_gems(p.gems,holidays::legacy,moderation::is_mod(s));
    add_gems(peer,s,gems);
    if(gems) give(peer,s);
    const auto today=side::wall_day();
    if(get_stat(s,spent_day)!=today) { set_stat(s,spent_day,today); set_stat(s,spent_today,0); }
    set_stat(s,spent_today,get_stat(s,spent_today)+p.usd_cents);
    set_stat(s,spent_total,get_stat(s,spent_total)+p.usd_cents);
    set_stat(s,iap_gems,get_stat(s,iap_gems)+gems);
    if(get_stat(s,spent_total)>=2500) give_super(peer,s);
    else if(!super_supporter(s)) {
        char spent[32]; std::snprintf(spent,sizeof spent,"%.2f",double(get_stat(s,spent_total))/100);
        say(peer,std::string("`5TIP:`` After you've bought $25 (usd) or more IAP, this account will become a `5Super Supporter`` and get access to more skin colors and the `5/warp`` command! (Have spent $")+spent+" so far)");
    }
    if(code=="gems_rain") side::give(peer,s,2480,1); // Megaphone
    if(code=="gem_xmas17_bundle") for(const auto& [id,n]:std::initializer_list<std::pair<uint16_t,unsigned>>{{4288,2},{1368,5},{3202,5},{4274,1}}) side::give(peer,s,id,n);
    if(holidays::legacy==2) { // 007e9d98
        if(code=="gems_bag") side::give(peer,s,2412,1);
        else if(code=="gems_chest") side::give(peer,s,2412,2);
        else if(code=="gems_fountain") side::give(peer,s,528,1);
        else if(code=="gems_rain") side::give(peer,s,528,3);
    }
    const auto id=queue(int32_t(s.user_id()),gems,code);
    orders.back().active=false; orders.back().notified=true;
    confirm_iap(peer,id);
    return gems;
}
// ClientStore::OnRequestIAPDialog @005dcac0 / ProcessOrder 006d1efb. True = refused.
inline bool refuse(ENetPeer* peer,const Session& s) {
    if(!too_much_today(s)) return false;
    disable_iap(peer);
    say(peer,"Thanks for supporting us for buying so much IAP! Your daily IAP spending limit has been reached, it will be reset tomorrow.");
    return true;
}
// Wrench menu lines, OnRequestPlayerPopUpDialog @0062bc70.
inline std::string status_line(const Session& s) {
    const char* line=super_supporter(s)?"You are a `5Super Supporter`` and have the `wRecycler`` and `w/warp``."
        :is_supporter(s)?"You are a `5Supporter`` and have the `wRecycler``.":"You are not yet a `2Supporter`` or `5Super Supporter``.";
    return std::string("add_textbox|`o")+line+"``|left|\n";
}

// ---- commands: GameClient::ProcessSlashCommand @00558c30 ----
inline std::map<uint32_t,uint64_t> warp_ready; // GameClient +0x77c, by connection
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text);
    std::string cmd,arg; in>>cmd>>arg;
    cmd=side::lower(cmd);
    if(cmd=="/hidestatus") { // 005599a1
        if(!super_supporter(s)) return false;
        const bool hide=!get_stat(s,status_hidden);
        set_stat(s,status_hidden,hide);
        say(peer,hide?"Super Supporter status hidden!":"Super Supporter status visible!");
        return true;
    }
    if(cmd=="/warp") { // 0055fd29; moderators have their own in moderation.hpp
        if(super_supporter(s) && arg.empty()) { say(peer,"Warping to a world:  `5/warp worldname`` (`5Super Supporter`` only command)"); return true; }
        if(!super_supporter(s)) {
            say(peer,"The `5/warp`` command lets you instantly travel to another world. This command is only available to `5Super Supporters``!  It has a `5"
                +std::to_string(warp_cooldown)+"`` second cooldown.  To warp directly to a door do it like:  `5/warp <worldname>``");
            return true;
        }
        const auto now=side::now_ms();
        if(now<warp_ready[s.id]) { say(peer,"`4Cooldown active`` - You can use `5/warp`` in `5"+std::to_string((warp_ready[s.id]-now)/1000)+" ``seconds."); return true; }
        auto target=social::upper(arg); std::string door;
        if(target[0]=='/') target.erase(0,1);
        if(const auto colon=target.find(':'); colon!=std::string::npos) { door=target.substr(colon+1); target.resize(colon); }
        if(!travel::valid(target)) { say(peer,">`4Invalid world name!``  Look, `5/warp`` is a magical command and all, but it can't go there!"); return true; }
        say(peer,"Magically warping to world `5"+target+"``...");
        warp_ready[s.id]=now+warp_cooldown*1000;
        transfer(peer,s,target,door);
        return true;
    }
    if(cmd=="/mockorder") { // stands in for the web orders of OrdersDB
        if(!moderation::is_smod(s)) return false;
        std::string amount; in>>amount;
        std::string reason; std::getline(in>>std::ws,reason);
        bool ambiguous=false;
        const auto target=side::find_player(arg,ambiguous);
        if(!target || !side::digits(amount,7)) { say(peer,"Usage: /mockorder <name> <gems, or 0> <reason when it fails>  (local mock, no payment)"); return true; }
        const auto gems=unsigned(std::stoul(amount));
        const auto id=queue(int32_t(target->s->user_id()),gems,"tapjoy",gems?"":(reason.empty()?"mock failure":reason));
        say(peer,"Mock order "+std::to_string(id)+" made (no payment).");
        side::in_room(target->world,[&] { process(target->peer,*target->s,false); });
        return true;
    }
    return false;
}
inline const late::Register names({{2480,"Megaphone"},{4288,"Present Goblin Home Edition"},{1368,"Snowball"},{3202,"Giving Tree Stump"},
    {4274,"Hideous Holiday Sweater"},{2412,"Cloverleaf"},{528,"Lucky Clover"}});

inline void self_test() {
    using side::expect;
    expect(holiday_gems(5000,2,false)==6250 && holiday_gems(5000,10,true)==12500 && holiday_gems(5000,9,false)==5000,"holiday gem purchase bonus");
    side::TestWorld t("BUYTEST");
    Session s,other;
    auto* peer=t.add(s,71,"Buyer",20,20);
    auto* second=t.add(other,72,"Earner",22,20);
    const store_data::Product* pack=nullptr;
    for(const auto& p:store_data::products) if(std::string(p.code)=="gems_rain") pack=&p;
    expect(pack && !is_supporter(s),"gem pack on offer");
    const auto before=s.mock_gems;
    bought(peer,s,*pack);
    expect(s.mock_gems>=before+100000 && is_supporter(s) && !super_supporter(s) && s.inventory.quantity(2480)==1
        && t.sent("so far)") && t.sent("OnSendIAPConfirmation") && t.sent("unlocked the `$Recycle`` option"),"gem pack makes a supporter");
    bought(peer,s,*pack); bought(peer,s,*pack);
    expect(super_supporter(s),"25 dollars make a super supporter");
    set_stat(s,spent_today,daily_limit+1);
    t.out.clear();
    expect(refuse(peer,s) && t.sent("OnDisableRemoveIAPScreen"),"daily limit");

    queue(int32_t(other.user_id()),4000,"tapjoy"); queue(int32_t(other.user_id()),0,"tapjoy","no receipt");
    process(second,other,true);
    expect(is_supporter(other) && t.sent("You got `w4000`` Gems``!") && t.sent("reason: `4no receipt``"),"orders made while away");
    const auto gems=other.mock_gems;
    process(second,other,true);
    expect(other.mock_gems==gems,"an order is paid once");
}
} // namespace supporter
