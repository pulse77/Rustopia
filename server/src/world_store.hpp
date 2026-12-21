// SPDX-License-Identifier: MIT
#pragma once
#include <filesystem>
#include <fstream>
#include <system_error>
#include <functional>

// Include after modern_social.hpp. One writer per world, on the game thread.
// The item catalog and recipes are installation data, never snapshot data.
namespace world_store {
using World = gameplay::World;
using Specials = std::map<unsigned,social::Special>;
constexpr size_t tiles = 6000;
constexpr uint32_t version = 3;
// Version 3 appends a length-prefixed extension blob for per-world state kept
// outside gameplay::World (containers, door passwords). Hooks are set by
// persistence.hpp; reader returns a commit applied after a successful decode.
inline std::function<wire::Bytes(const std::string&)> extension_writer;
inline std::function<std::function<void()>(const std::string&,const wire::Bytes&)> extension_reader;

inline void check(bool valid) {
    if (!valid) throw std::runtime_error("invalid or incompatible world snapshot");
}
inline uint64_t wall_ms() {
    using namespace std::chrono;
    return uint64_t(duration_cast<milliseconds>(system_clock::now().time_since_epoch()).count());
}
inline void write64(wire::Writer& out, uint64_t n) {
    out.u32(uint32_t(n)); out.u32(uint32_t(n >> 32));
}
inline uint64_t read64(wire::Reader& in) {
    auto low = in.u32();
    return low | (uint64_t(in.u32()) << 32);
}
// Accidental corruption check only. World files must be locally trusted.
inline uint32_t checksum(const wire::Bytes& data) {
    uint32_t value = 2166136261u;
    for (auto b : data) value = (value ^ b) * 16777619u;
    return value;
}
inline wire::Bytes encode(const World& world, const Specials& specials,
                          uint64_t now, uint64_t wall, const std::string& name = {}) {
    wire::Writer out;
    out.str16("GTWORLD"); out.u32(version); write64(out,wall);
    out.u16(world.weather);
    for (const auto* layer : {&world.foreground,&world.background}) {
        check(layer->size()==tiles);
        for (auto item : *layer) out.u16(item);
    }
    auto count = [&](size_t n) { check(n<=tiles); out.u32(uint32_t(n)); };
    auto index = [&](size_t i) { check(i<tiles); out.u16(uint16_t(i)); };
    count(world.fixture_tiles.size());
    for (const auto& [i,t] : world.fixture_tiles) {
        index(i); out.u16(t.flags); out.u16(t.parent);
        check(t.extra.size()<=UINT16_MAX);
        out.u16(uint16_t(t.extra.size())); out.raw(t.extra);
    }
    count(specials.size());
    for (const auto& [i,s] : specials) {
        index(i); out.str16(s.label); out.str16(s.id); out.str16(s.target);
        out.u32(s.owner); out.u32(s.revision); out.u8(s.built_in);
    }
    count(world.trees.size());
    for (const auto& [i,t] : world.trees) {
        index(i); out.u32(World::tree_age(t,now)); out.u32(t.duration);
        out.u8(t.fruit); out.u8(t.mature_sent);
    }
    count(world.damage.size());
    for (const auto& [i,d] : world.damage) {
        index(i); out.u8(d.amount); write64(out,d.expires>now ? d.expires-now : 0);
    }
    out.u32(world.last_uid); count(world.drops.size());
    for (const auto& [uid,d] : world.drops) {
        out.u32(uid); out.f32(d.x); out.f32(d.y); out.u16(d.item); out.u8(d.amount);
    }
    const auto extension = extension_writer && !name.empty() ? extension_writer(name) : wire::Bytes{};
    out.u32(uint32_t(extension.size())); out.raw(extension);
    out.u32(checksum(out.data));
    return std::move(out.data);
}

inline void decode(wire::Bytes data, World& world, Specials& specials,
                   uint64_t now, uint64_t wall, const std::string& name = {}) {
    check(data.size()>=4);
    const auto expected=wire::at32(data.data()+data.size()-4);
    data.resize(data.size()-4);
    check(expected==checksum(data));
    wire::Reader in(data);
    check(in.str16()=="GTWORLD");
    const auto format=in.u32();
    check(format>=2 && format<=version);
    const auto saved=read64(in);
    const auto elapsed=wall>saved ? wall-saved : 0;
    auto count = [&]() { auto n=in.u32(); check(n<=tiles); return n; };
    auto index = [&]() { auto i=in.u16(); check(i<tiles); return i; };
    auto item = [&]() { auto id=in.u16(); check(id<world.item_actions.size()); return id; };
    auto flag = [&]() { auto b=in.u8(); check(b<=1); return b!=0; };
    auto coord = [&](float limit) {
        const auto bits=in.u32(); float value;
        std::memcpy(&value,&bits,sizeof(value));
        check(value>=0 && value<limit); return value;
    };

    // Decode in isolation. Failed reads leave the active world and revision intact.
    World next;
    next.weather=in.u16();
    Specials metadata;
    auto revision=social::revision;
    for (auto* layer : {&next.foreground,&next.background})
        for (auto& id : *layer) id=item();
    for (auto n=count(); n; --n) {
        auto i=index();
        World::FixtureTile tile;
        tile.flags=in.u16(); tile.parent=index();
        auto size=in.u16(); in.need(size);
        tile.extra.assign(in.data+in.pos,in.data+in.pos+size);
        in.skip(size);
        check(next.fixture_tiles.emplace(i,std::move(tile)).second);
    }
    for (auto n=count(); n; --n) {
        auto i=index();
        social::Special s;
        s.label=in.str16(); s.id=in.str16(); s.target=in.str16();
        s.owner=in.u32(); s.revision=in.u32(); s.built_in=flag();
        revision=std::max(revision,s.revision);
        check(metadata.emplace(i,std::move(s)).second);
    }
    for (auto n=count(); n; --n) {
        auto i=index();
        const auto age=std::min<uint64_t>(UINT32_MAX,in.u32()+elapsed/1000);
        World::Tree t{now,in.u32(),in.u8(),flag(),uint32_t(age)};
        check(next.foreground[i] && t.fruit && next.trees.emplace(i,t).second);
    }
    for (auto n=count(); n; --n) {
        auto i=index();
        auto amount=in.u8(); auto remaining=read64(in);
        check(remaining<=uint64_t(UINT32_MAX)*1000);
        if (remaining>elapsed)
            check(next.damage.emplace(i,World::Damage{amount,now+(remaining-elapsed)}).second);
    }
    next.last_uid=in.u32();
    check(next.last_uid<=INT32_MAX);
    for (auto n=count(); n; --n) {
        gameplay::Drop d{in.u32(),coord(3200),coord(1920),item(),in.u8()};
        check(d.uid && d.uid<=next.last_uid && d.item && d.amount && d.amount<=200);
        check(next.drops.emplace(d.uid,d).second);
    }
    wire::Bytes extension;
    if (format>=3) {
        const auto size=in.u32(); in.need(size);
        extension.assign(in.data+in.pos,in.data+in.pos+size); in.skip(size);
    }
    in.end();
    std::function<void()> commit;
    if (extension_reader && !name.empty()) commit=extension_reader(name,extension);
    world.foreground.swap(next.foreground); world.background.swap(next.background);
    world.fixture_tiles.swap(next.fixture_tiles); world.trees.swap(next.trees);
    world.damage.swap(next.damage); world.drops.swap(next.drops);
    world.last_uid=next.last_uid;
    world.weather=next.weather;
    specials.swap(metadata); social::revision=revision;
    if (commit) commit();
}

inline bool load(const std::filesystem::path& file, World& world, Specials& specials, const std::string& name = {}) {
    if (!std::filesystem::exists(file)) return false;
    auto size=std::filesystem::file_size(file);
    check(size && size<=wire::max_payload);
    wire::Bytes data(static_cast<size_t>(size));
    std::ifstream input(file,std::ios::binary);
    input.exceptions(std::ios::failbit | std::ios::badbit);
    input.read(reinterpret_cast<char*>(data.data()),std::streamsize(size));
    decode(std::move(data),world,specials,World::clock_ms(),wall_ms(),name);
    return true;
}
inline void write_snapshot(const std::filesystem::path& file, const wire::Bytes& data) {
    if (file.has_parent_path()) std::filesystem::create_directories(file.parent_path());
    auto temp=file;
    temp += ".tmp";
    try {
        std::ofstream output(temp,std::ios::binary|std::ios::trunc);
        output.exceptions(std::ios::failbit | std::ios::badbit);
        output.write(reinterpret_cast<const char*>(data.data()),std::streamsize(data.size()));
        output.close();
#ifdef _WIN32
        if (!MoveFileExW(temp.c_str(),file.c_str(),MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH))
            throw std::system_error(int(GetLastError()),std::system_category(),"replace snapshot");
#else
        std::filesystem::rename(temp,file);
#endif
    } catch (...) {
        std::error_code ignored;
        std::filesystem::remove(temp,ignored);
        throw;
    }
}
inline void save(const std::filesystem::path& file, const World& world, const Specials& specials, const std::string& name = {}) {
    write_snapshot(file,encode(world,specials,World::clock_ms(),wall_ms(),name));
}
} // namespace world_store
