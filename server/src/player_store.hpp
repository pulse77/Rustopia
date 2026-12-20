// SPDX-License-Identifier: MIT
#pragma once

// Only the local mock service assigns persistent identities. Guests and
// process-local GrowIDs must never read or overwrite a mock player's inventory.
namespace player_store {
constexpr size_t max_bytes=512;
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
    out.str16("GTPLAYER"); out.u32(3); out.u32(session.account_id);
    out.u8(session.starter); out.u32(session.skin); out.u32(session.mock_gems);
    for(auto id:session.clothing) out.u16(id);
    // Permanent tools are implicit. Dirt is stored as an ordinary stack here.
    const auto& inventory=session.inventory;
    const auto count=inventory.items.size()+(inventory.dirt?1:0);
    check(count<=98);
    out.u8(uint8_t(count));
    if(inventory.dirt) { out.u16(2); out.u8(inventory.dirt); }
    for(auto [id,amount]:inventory.items) { out.u16(id); out.u8(amount); }
    out.u16(uint16_t(session.level)); out.u32(session.xp);
    out.u16(uint16_t(inventory.slots)); // version 3: backpack size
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
    check(version>=1 && version<=3 && in.u32()==session.account_id);
    const auto starter=in.u8();
    check(starter<=1);
    const auto skin=in.u32();
    const auto gems=in.u32();
    uint16_t clothing[9];
    for(auto& id:clothing) { id=in.u16(); check(id<item_count); }
    gameplay::Inventory inventory;
    inventory.slots=196; // validated against the stored size below
    auto count=in.u8();
    check(count<=98);
    for(;count;--count) {
        const auto id=in.u16();
        const auto amount=in.u8();
        check(id<item_count && !inventory.quantity(id) && inventory.add(id,amount));
    }
    unsigned level=1, xp=0;
    if(version>=2) { level=in.u16(); xp=in.u32(); check(level>=1 && level<=100); }
    // Versions 1 and 2 predate backpack upgrades and used a fixed 100 slots.
    inventory.slots=version>=3?in.u16():100;
    check(inventory.slots>=16 && inventory.slots<=196 && (inventory.slots==100 || inventory.slots%10==6)
          && inventory.items.size()+2+(inventory.dirt?1:0)<=inventory.slots);
    in.end();
    // A new session has default shorts before receiving the starter kit.
    if(starter)
        for(auto id:clothing) check(!id || inventory.quantity(id));
    session.inventory=std::move(inventory);
    session.starter=starter!=0;
    session.skin=skin;
    session.mock_gems=gems;
    session.level=level; session.xp=xp;
    std::copy(std::begin(clothing),std::end(clothing),session.clothing);
    return true;
}
} // namespace player_store
