// SPDX-License-Identifier: MIT
#pragma once
inline void world_store_test() {
    using world_store::check;
    gameplay::World source, restored;
    source.weather=17;
    source.item_actions.resize(243);
    restored.item_actions.resize(243);
    source.set_lock(2449,242,71,{72});
    source.foreground[9]=5;
    source.trees[9]={1000,10,3,false,1};
    source.damage[2500]={6,4500};
    source.damage[2501]={6,3500};
    source.fixture_tiles[11]={1,0,{1,1,0,'A',0}};
    source.last_uid=22;
    source.drops[22]={22,100.25f,45.5f,2,3};
    const auto revision=social::revision;
    world_store::Specials metadata{{11,{"A","DOOR","WORLD",7,42,true}}}, output;
    auto bytes=world_store::encode(source,metadata,2000,5000);
    world_store::decode(bytes,restored,output,50,7000);
    check(restored.foreground==source.foreground && restored.background==source.background);
    check(restored.weather==17);
    check(restored.trees.at(9).initial_age==4 && restored.trees.at(9).planted==50);
    check(restored.damage.size()==1 && restored.damage.at(2500).expires==550);
    check(restored.last_uid==22 && restored.drops.at(22).x==100.25f);
    check(restored.fixture_tiles.at(11).extra==source.fixture_tiles.at(11).extra);
    check(restored.can_edit(17,71) && restored.can_edit(17,72) && !restored.can_edit(17,73));
    check(output.at(11).target=="WORLD" && output.at(11).built_in && social::revision>=42);
    social::revision=revision;
    restored.foreground[9]=0;
    auto rejected=[&]() {
        try { world_store::decode(bytes,restored,output,50,7000); }
        catch (const std::runtime_error&) { return restored.foreground[9]==0; }
        return false;
    };
    bytes.back()^=1;
    check(rejected());
    bytes.resize(bytes.size()-5);
    wire::Writer truncated;
    truncated.raw(bytes); truncated.u32(world_store::checksum(bytes));
    bytes=std::move(truncated.data);
    check(rejected());

    const auto dir=std::filesystem::temp_directory_path() /
        ("world-store-test-"+std::to_string(std::chrono::steady_clock::now().time_since_epoch().count()));
    check(std::filesystem::create_directory(dir));
    const auto file=dir/"test.world";
    check(!world_store::load(file,restored,output));
    world_store::save(file,source,metadata);
    source.foreground[13]=2;
    world_store::save(file,source,metadata);
    check(world_store::load(file,restored,output) && restored.foreground[13]==2);
    social::revision=revision;
    std::filesystem::remove(file);
    std::filesystem::remove(dir);
}
