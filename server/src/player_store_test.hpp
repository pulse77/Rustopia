// SPDX-License-Identifier: MIT
#pragma once
inline void player_store_test() {
    using player_store::check;
    const auto root=std::filesystem::temp_directory_path() /
        ("player-store-test-"+std::to_string(std::chrono::steady_clock::now().time_since_epoch().count()));
    check(std::filesystem::create_directory(root));
    Session source;
    player_store::save(root,source);
    source.account_id=200000;
    player_store::save(root,source);
    check(!player_store::load(root,source,500) && std::filesystem::is_empty(root));
    source.account_id=mock_auth_accounts().at("test1").id;
    check(!player_store::load(root,source,500));
    player_store::save(root,source);
    Session target;
    target.account_id=source.account_id;
    check(player_store::load(root,target,500) && !target.starter);
    source.starter=true;
    source.skin=111;
    source.mock_gems=10;
    source.progress.artifact=410;
    source.progress.stats[seasonal::blarney]=5; source.progress.pet_names[1]="Rex";
    source.progress.quests.legendary=42; source.progress.quests.ring_goal=20000*7+3;
    source.inventory.slots=26;
    check(source.inventory.add(2,100) && source.inventory.add(370,1) && source.inventory.add(410,2));
    player_store::save(root,source);
    target.name="unchanged";
    target.id=123;
    check(player_store::load(root,target,500));
    check(target.starter && target.inventory.quantity(2)==100 && target.inventory.quantity(410)==2);
    check(target.clothing[2]==370 && target.skin==111 && target.mock_gems==10 && target.progress.artifact==410 && target.inventory.slots==26);
    check(target.progress.stats==source.progress.stats && target.progress.pet_names==source.progress.pet_names && target.progress.quests.legendary==42 && target.progress.quests.ring_goal==20000*7+3);
    check(target.name=="unchanged" && target.id==123 && target.inventory.quantity(18)==1);

    {   // a full backpack of the largest size
        const auto kept=source.inventory;
        source.inventory.slots=246;
        for(uint16_t id=20;source.inventory.items.size()+3<246;++id) if(id!=32) source.inventory.add(id,1);
        check(source.inventory.items.size()==243 && source.inventory.serialize().size()==7+4*246);
        player_store::save(root,source);
        check(player_store::load(root,target,500) && target.inventory.items==source.inventory.items && target.inventory.slots==246);
        source.inventory=kept;
        player_store::save(root,source);
        check(player_store::load(root,target,500));
    }
    auto rejected=[&](size_t count) {
        target.mock_gems=42;
        try { player_store::load(root,target,count); }
        catch(const std::runtime_error&) { return target.mock_gems==42; }
        return false;
    };
    check(rejected(410));
    const auto first=player_store::file(root,source);
    target.account_id=mock_auth_accounts().at("test2").id;
    const auto second=player_store::file(root,target);
    std::filesystem::copy_file(first,second);
    check(rejected(500));
    target.account_id=source.account_id;
    std::filesystem::resize_file(first,12);
    check(rejected(500));
    std::filesystem::remove(first);
    std::filesystem::remove(second);
    std::filesystem::remove(root);
}
