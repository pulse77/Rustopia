// SPDX-License-Identifier: MIT
#pragma once

// Only the local mock service assigns persistent identities. Guests and
// process-local GrowIDs must never read or overwrite a mock player's inventory.
namespace player_store {
constexpr size_t max_bytes=8192;
constexpr uint32_t version=9;
// Version 4 adds the PlayerProgress state: achievements, timed playmods,
// daily bonus, Awesomeness, Life Goals and hair colour. Version 5 adds the
// Daily, Epic and Biweekly quest state (quest_state.hpp), version 6 the worn
// artifact, version 7 the Legendary and Ring quests, version 8 the
// numbered extra stats of the holidays, Valhowla and daily maintenance, version 9
// the names of leashed pets.
inline void write64(wire::Writer& out,uint64_t n) { out.u32(uint32_t(n)); out.u32(uint32_t(n>>32)); }
inline uint64_t read64(wire::Reader& in) { const uint64_t low=in.u32(); return low|(uint64_t(in.u32())<<32); }
inline bool eligible(const Session& session) {
    if(!session.account_id) return false;
    for(const auto& entry:mock_auth_accounts())
        if(entry.second.id==session.account_id) return true;
    return false;
}
inline std::filesystem::path file(const std::filesystem::path& root,const Session& session) {
    if(root.empty()) throw std::runtime_error("Missing player data directory");
    return root/("player-"+std::to_string(session.account_id)+".gtp");
}
inline void check(bool ok) {
    if(!ok) throw std::runtime_error("Invalid or incompatible player snapshot");
}
inline void save(const std::filesystem::path& root,const Session& session) {
    if(!eligible(session)) return;
    wire::Writer out(max_bytes);
    out.str16("GTPLAYER"); out.u32(version); out.u32(session.account_id);
    out.u8(session.starter); out.u32(session.skin); out.u32(session.mock_gems);
    for(auto id:session.clothing) out.u16(id);
    // Permanent tools are implicit. Dirt is stored as an ordinary stack here.
    const auto& inventory=session.inventory;
    const auto count=inventory.items.size()+(inventory.dirt?1:0);
    check(count<=244); // a 246 slot backpack without the fist and the wrench
    out.u8(uint8_t(count));
    if(inventory.dirt) { out.u16(2); out.u8(inventory.dirt); }
    for(auto [id,amount]:inventory.items) { out.u16(id); out.u8(amount); }
    out.u16(uint16_t(session.level)); out.u32(session.xp);
    out.u16(uint16_t(inventory.slots)); // version 3: backpack size
    // Version 4. [I] Timed playmods keep counting while the player is offline
    // (the reference stores their start times); the remaining time is saved
    // with the wall clock of the save.
    const auto& p=session.progress;
    for(auto value:p.achievements) out.u32(uint32_t(value));
    const auto now=gameplay::World::clock_ms();
    write64(out,world_store::wall_ms());
    uint8_t mods=0;
    for(const auto& m:p.mods) mods+=m.mod?1:0;
    out.u8(mods);
    for(const auto& m:p.mods) {
        if(!m.mod) continue;
        const auto elapsed=now>m.start_ms?(now-m.start_ms)/1000:0;
        out.u16(m.mod); out.u16(m.item); out.u32(uint32_t(m.duration>elapsed?m.duration-elapsed:0));
    }
    out.u32(p.daily_bits); write64(out,uint64_t(p.daily_day)); write64(out,p.gems_today); write64(out,p.gems_spent);
    out.u8(uint8_t(p.awesomeness));
    for(auto goal:p.goals) out.u32(goal);
    write64(out,uint64_t(p.goals_day)); out.u32(p.hair);
    const auto& q=p.quests;
    out.u32(q.epic); write64(out,uint64_t(q.daily_done_day)); out.u32(uint32_t(q.weekly_period));
    for(auto slot:q.weekly) out.u32(slot);
    out.u8(q.weekly_done?1:0);
    out.u16(p.artifact); // version 6
    for(auto n:{q.legendary,q.legendary_progress,q.ring_step,q.ring_goal,q.ring_progress}) out.u32(n); // version 7
    out.u8(q.legend?1:0);
    check(p.stats.size()<=64);
    out.u8(uint8_t(p.stats.size())); // version 8
    for(const auto& [id,value]:p.stats) { out.u16(id); out.u32(uint32_t(value)); }
    for(const auto& name:p.pet_names) out.str16(name); // version 9
    out.u32(world_store::checksum(out.data));
    world_store::write_snapshot(file(root,session),out.data);
}
inline bool load(const std::filesystem::path& root,Session& session,size_t item_count) {
    if(!eligible(session)) return false;
    const auto path=file(root,session);
    if(!std::filesystem::exists(path)) return false;
    const auto size=std::filesystem::file_size(path);
    check(size>=4 && size<=max_bytes);
    wire::Bytes bytes(static_cast<size_t>(size));
    std::ifstream input(path,std::ios::binary);
    input.exceptions(std::ios::failbit|std::ios::badbit);
    input.read(reinterpret_cast<char*>(bytes.data()),std::streamsize(size));
    const auto expected=wire::at32(bytes.data()+bytes.size()-4);
    bytes.resize(bytes.size()-4);
    check(expected==world_store::checksum(bytes));
    wire::Reader in(bytes);
    check(in.str16()=="GTPLAYER");
    const auto version=in.u32();
    check(version>=1 && version<=player_store::version && in.u32()==session.account_id);
    const auto starter=in.u8();
    check(starter<=1);
    const auto skin=in.u32();
    const auto gems=in.u32();
    uint16_t clothing[9];
    for(auto& id:clothing) { id=in.u16(); check(id<item_count); }
    gameplay::Inventory inventory;
    inventory.slots=246; // validated against the stored size below
    auto count=in.u8();
    check(count<=244); // a 246 slot backpack without the fist and the wrench
    for(;count;--count) {
        const auto id=in.u16();
        const auto amount=in.u8();
        check(id<item_count && !inventory.quantity(id) && inventory.add(id,amount));
    }
    unsigned level=1, xp=0;
    if(version>=2) { level=in.u16(); xp=in.u32(); check(level>=1 && level<=100); }
    // Versions 1 and 2 predate backpack upgrades and used a fixed 100 slots.
    inventory.slots=version>=3?in.u16():100;
    check(inventory.slots>=16 && inventory.slots<=246 && (inventory.slots==100 || inventory.slots%10==6)
          && inventory.items.size()+2+(inventory.dirt?1:0)<=inventory.slots);
    PlayerProgress progress;
    if(version>=4) {
        for(auto& value:progress.achievements) { value=int32_t(in.u32()); check(value>=-2); }
        const auto saved=read64(in), wall=world_store::wall_ms();
        const auto offline=wall>saved?(wall-saved)/1000:0;
        const auto now=gameplay::World::clock_ms();
        const auto mods=in.u8();
        check(mods<=progress.mods.size());
        for(unsigned i=0;i<mods;++i) {
            TimedMod m; m.mod=in.u16(); m.item=in.u16(); const auto left=in.u32();
            check(m.mod!=0 && m.item<item_count);
            if(left>offline) { m.start_ms=now; m.duration=uint32_t(left-offline); progress.mods[i]=m; }
        }
        progress.daily_bits=in.u32(); progress.daily_day=int64_t(read64(in));
        progress.gems_today=read64(in); progress.gems_spent=read64(in);
        progress.awesomeness=in.u8(); check(progress.awesomeness<=100);
        for(auto& goal:progress.goals) goal=in.u32();
        progress.goals_day=int64_t(read64(in)); progress.hair=in.u32();
    }
    if(version>=5) {
        auto& q=progress.quests;
        q.epic=in.u32(); q.daily_done_day=int64_t(read64(in)); q.weekly_period=int32_t(in.u32());
        for(auto& slot:q.weekly) slot=in.u32();
        const auto done=in.u8(); check(done<=1); q.weekly_done=done!=0;
    }
    if(version>=6) { progress.artifact=in.u16(); check(progress.artifact<item_count && (!progress.artifact || inventory.quantity(progress.artifact))); }
    if(version>=7) {
        auto& q=progress.quests;
        for(auto* n:{&q.legendary,&q.legendary_progress,&q.ring_step,&q.ring_goal,&q.ring_progress}) *n=in.u32();
        check((!q.legendary || (q.legendary>=20 && q.legendary<120)) && q.ring_step%100<10 && q.ring_goal/20000<item_count);
        const auto legend=in.u8(); check(legend<=1); q.legend=legend!=0;
    }
    if(version>=8) {
        const auto stats=in.u8();
        check(stats<=64);
        for(unsigned i=0;i<stats;++i) { const auto id=in.u16(); progress.stats[id]=int32_t(in.u32()); }
    }
    if(version>=9) {
        for(auto& name:progress.pet_names) name=in.str16();
    }
    in.end();
    // A new session has default shorts before receiving the starter kit.
    if(starter)
        for(auto id:clothing) check(!id || inventory.quantity(id));
    session.inventory=std::move(inventory);
    session.starter=starter!=0;
    session.skin=skin;
    session.mock_gems=gems;
    session.level=level; session.xp=xp;
    if(version>=4) session.progress=progress;
    std::copy(std::begin(clothing),std::end(clothing),session.clothing);
    return true;
}
} // namespace player_store
