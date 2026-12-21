// SPDX-License-Identifier: MIT
#pragma once
// Saves the per-world state that lives outside gameplay::World (container
// contents, door passwords, race options) inside the version-3 world file, and
// friend links plus Birth Certificate renames of persistent accounts in a
// global social file. Include after dialogs.hpp and progress.hpp.
namespace persistence {
inline void check(bool ok) { if(!ok) throw std::runtime_error("invalid persisted state"); }

// ---- World extension: version 1 ----
constexpr uint32_t world_extension_version=1;
inline wire::Bytes write_world(const std::string& world) {
    const auto boxes=containers::boxes.find(world);
    const auto passwords=dialogs::door_passwords.find(world);
    const auto races=dialogs::race_options.find(world);
    const bool any=(boxes!=containers::boxes.end() && !boxes->second.empty())
        || (passwords!=dialogs::door_passwords.end() && !passwords->second.empty())
        || (races!=dialogs::race_options.end() && !races->second.empty()) || challenge_timer::saved(world) || machines::saved(world);
    if(!any) return {};
    wire::Writer out;
    out.u32(world_extension_version);
    out.u32(boxes==containers::boxes.end()?0:uint32_t(boxes->second.size()));
    if(boxes!=containers::boxes.end()) for(const auto& [index,box]:boxes->second) {
        out.u16(uint16_t(index)); out.u16(box.item);
        out.u32(uint32_t(box.letters.size()));
        for(const auto& l:box.letters) { out.u32(l.sender); out.str16(l.name); out.str16(l.text); }
        out.u32(uint32_t(box.gifts.size()));
        for(const auto& g:box.gifts) { out.u32(g.sender); out.str16(g.name); out.str16(g.note); out.u16(g.item); out.u32(g.count); }
        out.u32(box.stock); out.u32(box.earned); out.u8(box.board); out.u32(box.min_rarity);
    }
    out.u32(passwords==dialogs::door_passwords.end()?0:uint32_t(passwords->second.size()));
    if(passwords!=dialogs::door_passwords.end())
        for(const auto& [index,text]:passwords->second) { out.u16(uint16_t(index)); out.str16(text); }
    out.u32(races==dialogs::race_options.end()?0:uint32_t(races->second.size()));
    if(races!=dialogs::race_options.end())
        for(const auto& [index,value]:races->second) { out.u16(uint16_t(index)); out.u8(value); }
    // Optional sections follow, each behind a tag byte.
    if(challenge_timer::saved(world)) { out.u8('C'); challenge_timer::write(out,world); }
    if(machines::saved(world)) { out.u8('M'); machines::write(out,world); }
    return std::move(out.data);
}
// Parses fully before returning the commit, so a bad file changes nothing.
inline std::function<void()> read_world(const std::string& world,const wire::Bytes& data) {
    std::map<unsigned,containers::Box> boxes;
    std::map<unsigned,std::string> passwords;
    std::map<unsigned,uint8_t> races;
    std::map<unsigned,challenge_timer::Timer> challenges;
    std::map<unsigned,machines::Words> machine_words;
    if(!data.empty()) {
        wire::Reader in(data);
        check(in.u32()==world_extension_version);
        auto index=[&]() { const auto i=in.u16(); check(i<6000); return unsigned(i); };
        for(auto n=in.u32();n;--n) {
            check(boxes.size()<6000);
            const auto i=index();
            containers::Box box;
            box.item=in.u16();
            for(auto m=in.u32();m;--m) {
                check(box.letters.size()<1000);
                containers::Letter l; l.sender=in.u32(); l.name=in.str16(); l.text=in.str16();
                box.letters.push_back(std::move(l));
            }
            for(auto m=in.u32();m;--m) {
                check(box.gifts.size()<1000);
                containers::Gift g; g.sender=in.u32(); g.name=in.str16(); g.note=in.str16(); g.item=in.u16(); g.count=in.u32();
                box.gifts.push_back(std::move(g));
            }
            box.stock=in.u32(); box.earned=in.u32(); box.board=in.u8(); box.min_rarity=in.u32();
            check(boxes.emplace(i,std::move(box)).second);
        }
        for(auto n=in.u32();n;--n) { check(passwords.size()<6000); const auto i=index(); check(passwords.emplace(i,in.str16()).second); }
        for(auto n=in.u32();n;--n) { check(races.size()<6000); const auto i=index(); check(races.emplace(i,in.u8()).second); }
        while(in.pos<in.size) {
            const auto tag=in.u8();
            if(tag=='C' && challenges.empty()) challenges=challenge_timer::read(in);
            else if(tag=='M' && machine_words.empty()) machine_words=machines::read(in);
            else check(false);
        }
        in.end();
    }
    return [world,boxes=std::move(boxes),passwords=std::move(passwords),races=std::move(races),challenges=std::move(challenges),machine_words=std::move(machine_words)]() mutable {
        if(machine_words.empty()) machines::store.erase(world); else machines::store[world]=std::move(machine_words);
        // Warm-up clocks restart as already elapsed (placed=0).
        if(boxes.empty()) containers::boxes.erase(world); else containers::boxes[world]=std::move(boxes);
        if(passwords.empty()) dialogs::door_passwords.erase(world); else dialogs::door_passwords[world]=std::move(passwords);
        if(races.empty()) dialogs::race_options.erase(world); else dialogs::race_options[world]=std::move(races);
        if(challenges.empty()) challenge_timer::timers.erase(world); else challenge_timer::timers[world]=std::move(challenges);
    };
}

// ---- Social file: friend links and renames of persistent accounts ----
// Only mock-service accounts have identities that survive a restart; links
// of guests and process-local GrowIDs stay in memory.
inline bool persistent(uint32_t id) {
    for(const auto& entry:mock_auth_accounts()) if(entry.second.id==id) return true;
    return false;
}
inline std::filesystem::path social_file(const std::filesystem::path& root) { return root/"social.gts"; }
constexpr uint32_t social_version=1;
inline wire::Bytes encode_social() {
    wire::Writer out;
    out.str16("GTSOCIAL"); out.u32(social_version);
    std::vector<std::pair<uint32_t,const dialogs::FriendState*>> kept;
    for(const auto& [id,state]:dialogs::friend_db) if(persistent(id)) kept.emplace_back(id,&state);
    out.u32(uint32_t(kept.size()));
    for(const auto& [id,state]:kept) {
        out.u32(id); out.str16(state->name);
        out.u8(uint8_t((state->show_location?1:0)|(state->notifications?2:0)));
        out.u32(persistent(state->pending)?state->pending:0);
        for(const auto* set:{&state->friends,&state->ignored}) {
            std::vector<uint32_t> ids;
            for(auto other:*set) if(persistent(other)) ids.push_back(other);
            out.u32(uint32_t(ids.size()));
            for(auto other:ids) out.u32(other);
        }
    }
    std::vector<std::pair<uint32_t,std::string>> names;
    for(const auto& [id,name]:consumable_effects::renamed) if(persistent(id)) names.emplace_back(id,name);
    out.u32(uint32_t(names.size()));
    for(const auto& [id,name]:names) { out.u32(id); out.str16(name); }
    out.u32(world_store::checksum(out.data));
    return std::move(out.data);
}
inline void decode_social(wire::Bytes data) {
    check(data.size()>=4);
    const auto expected=wire::at32(data.data()+data.size()-4);
    data.resize(data.size()-4);
    check(expected==world_store::checksum(data));
    wire::Reader in(data);
    check(in.str16()=="GTSOCIAL" && in.u32()==social_version);
    std::map<uint32_t,dialogs::FriendState> db;
    for(auto n=in.u32();n;--n) {
        check(db.size()<100000);
        const auto id=in.u32();
        dialogs::FriendState state;
        state.name=in.str16();
        const auto bits=in.u8(); check(bits<=3);
        state.show_location=bits&1; state.notifications=(bits&2)!=0;
        state.pending=in.u32();
        for(auto* set:{&state.friends,&state.ignored})
            for(auto m=in.u32();m;--m) { check(set->size()<=100000); set->insert(in.u32()); }
        check(db.emplace(id,std::move(state)).second);
    }
    std::map<uint32_t,std::string> names;
    for(auto n=in.u32();n;--n) { const auto id=in.u32(); check(names.emplace(id,in.str16()).second); }
    in.end();
    for(auto& [id,state]:db) dialogs::friend_db[id]=std::move(state);
    for(auto& [id,name]:names) consumable_effects::renamed[id]=std::move(name);
}
inline void load_social(const std::filesystem::path& root) {
    const auto file=social_file(root);
    if(!std::filesystem::exists(file)) return;
    const auto size=std::filesystem::file_size(file);
    check(size>=4 && size<=wire::max_payload);
    wire::Bytes data(static_cast<size_t>(size));
    std::ifstream input(file,std::ios::binary);
    input.exceptions(std::ios::failbit|std::ios::badbit);
    input.read(reinterpret_cast<char*>(data.data()),std::streamsize(size));
    decode_social(std::move(data));
}
inline void save_social(const std::filesystem::path& root) {
    if(root.empty()) return;
    world_store::write_snapshot(social_file(root),encode_social());
}
// Installed once; world files and the social file use these from then on.
inline void install() {
    world_store::extension_writer=write_world;
    world_store::extension_reader=read_world;
}
} // namespace persistence
