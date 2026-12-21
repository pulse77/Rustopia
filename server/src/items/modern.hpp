#pragma once
#include "../protocol.hpp"

// Record boundaries from the supplied offline reader (grow-items 1.3.5,
// Items.ts, MIT), including the additional length-prefixed field in v27.
namespace itemdb {
struct Record {
    std::string name;
    uint16_t flags, rarity;
    uint8_t action, material, collision, durability, clothing, max_amount;
    uint16_t ingredients[2];
    uint32_t reset_seconds, grow_seconds;
    uint32_t seed_color; // raw u32 of the seed appearance's first colour (WormSystem::EatColors)
    uint32_t effect_ms;   // ItemInfo+0x10c: an animation interval, or the weather id of a weather machine
    int32_t cook_seconds; // ItemInfo cooking time: -1 = cannot be cooked (ActivateOven @0063dae0)
};

inline Record read_record(wire::Reader& r, uint32_t id) {
    if (r.u32() != id)
        throw std::runtime_error("expected sequential catalog ID " + std::to_string(id));
    Record item{};
    item.flags = r.u16();
    item.action = r.u8();
    item.material = r.u8(); // wood 0, glass 1, rock 2, metal 3; the Chi is not in this file (data/item_chi.hpp)
    item.name = r.str16();
    constexpr char key[] = "PBG892FXX982ABC*";
    for (size_t i = 0; i < item.name.size(); ++i)
        item.name[i] ^= key[(id + i) % (sizeof(key) - 1)];

    auto skip_string = [&] { r.skip(r.u16()); };
    skip_string(); // texture
    r.skip(5);     // texture hash, visual effect
    item.cook_seconds = int32_t(r.u32());
    r.skip(4);
    item.collision = r.u8();
    item.durability = r.u8();
    item.reset_seconds = r.u32();
    item.clothing = r.u8();
    item.rarity = r.u16();
    item.max_amount = r.u8();
    skip_string(); // extra file
    r.skip(4);     // extra file hash
    item.effect_ms = r.u32();
    for (int i = 0; i < 4; ++i) skip_string(); // pet strings
    r.skip(4); // seed appearance: base, overlay, tree base, tree leaves
    item.seed_color = r.u32();
    r.skip(4); // seed overlay colour
    item.ingredients[0] = r.u16();
    item.ingredients[1] = r.u16();
    item.grow_seconds = r.u32();
    r.skip(4); // FX
    for (int i = 0; i < 3; ++i) skip_string();
    r.skip(80);
    skip_string(); // punch options
    r.skip(13 + 4 + 4 + 25);
    skip_string();
    skip_string();
    r.skip(4 + 4 + 9 + 2);
    skip_string();
    r.skip(4 + 1);
    skip_string();
    r.skip(4 + 1);
    skip_string(); // v27
    return item;
}
} // namespace itemdb
