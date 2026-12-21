#pragma once
#include "items/modern.hpp"
#include <filesystem>
#include <fstream>
#include <utility>

namespace wire {
// The checksum and the transmitted catalog both use the original v27 bytes.
struct Items {
    Bytes bytes;
    uint16_t version = 0;
    uint32_t count = 0, checksum = 0;
    std::vector<uint8_t> actions, materials, clothing, durability, collision, max_amount;
    std::vector<uint16_t> flags, rarity;
    std::vector<std::pair<uint16_t,uint16_t>> ingredients;
    std::vector<uint32_t> reset_seconds, grow_seconds, seed_colors, effect_ms;
    std::vector<int32_t> cook_seconds;
    std::vector<std::string> names;

    static Items decode(Bytes source) {
        if (source.size() > max_payload - 60)
            throw std::runtime_error("catalog too large for one update");
        Reader r(source);
        Items db;
        db.version = r.u16();
        if (db.version != 27) throw std::runtime_error("expected v27 items.dat");
        db.count = r.u32();
        if (db.count <= 32 || db.count > 32767)
            throw std::runtime_error("unsupported item count (need 33..32767)");
        for (uint32_t id = 0; id < db.count; ++id) {
            auto item = itemdb::read_record(r, id);
            db.actions.push_back(item.action);
            db.materials.push_back(item.material);
            db.clothing.push_back(item.action == 20 ? item.clothing : 255);
            db.durability.push_back(item.durability);
            db.collision.push_back(item.collision);
            db.flags.push_back(item.flags);
            db.rarity.push_back(item.rarity);
            db.max_amount.push_back(item.max_amount);
            db.ingredients.emplace_back(item.ingredients[0], item.ingredients[1]);
            db.reset_seconds.push_back(item.reset_seconds);
            db.grow_seconds.push_back(item.grow_seconds);
            db.seed_colors.push_back(item.seed_color);
            db.effect_ms.push_back(item.effect_ms);
            db.cook_seconds.push_back(item.cook_seconds);
            db.names.push_back(std::move(item.name));
        }
        r.end();
        db.checksum = hash(source);
        db.bytes = std::move(source);
        return db;
    }

    void load(const std::filesystem::path& path, const std::filesystem::path& /*assets*/) {
        std::ifstream f(path, std::ios::binary | std::ios::ate);
        if (!f) throw std::runtime_error("cannot open catalog " + path.string());
        const auto n = f.tellg();
        if (n < 6 || n > std::streamoff(max_payload - 60))
            throw std::runtime_error("invalid catalog size");
        Bytes source(static_cast<size_t>(n));
        f.seekg(0);
        if (!f.read(reinterpret_cast<char*>(source.data()), n))
            throw std::runtime_error("failed to read catalog");
        *this = decode(std::move(source));
    }
};
} // namespace wire
