// SPDX-License-Identifier: MIT
#pragma once

inline void check_state(bool ok,const char* what) {
    if(!ok) throw std::runtime_error(std::string("character state: ")+what);
}
inline void character_state_test() {
    Session actor;
    actor.id = 321;
    std::vector<wire::Bytes> updates;
    auto collect = [&](const wire::Bytes& bytes) {
        wire::validate_update(bytes.data(), bytes.size());
        if(wire::at32(bytes.data()+8)!=actor.id) throw std::runtime_error("state recipient");
        updates.push_back(bytes);
    };
    character_state::emit(actor, collect);
    auto& state=updates.at(0);
    if(updates.size()!=1 || state.size()!=60 || state[4]!=20 ||
       state[6]!=128 || state[7]!=128 || wire::at32(state.data()+24)!=0 ||
       wire::at32(state.data()+20)!=0x42fa0000 || wire::at32(state.data()+28)!=0x44960000 ||
       wire::at32(state.data()+32)!=0x43480000 || wire::at32(state.data()+36)!=0x437a0000 ||
       wire::at32(state.data()+40)!=0x447a0000)
        throw std::runtime_error("neutral character parameters");
    updates.clear();
    actor.character_flags=character_state::double_jump;
    actor.jump_mods=5;
    character_state::emit(actor, collect);
    if(updates.size()!=2 || updates[0][4]!=20 || wire::at32(updates[0].data()+24)!=2 ||
       updates[1][4]!=45 || updates[1].size()!=61 || updates[1][60]!=5)
        throw std::runtime_error("character state must precede extra mods");
    updates.clear();
    actor.jump_mods=0;
    character_state::emit(actor, collect);
    if(updates.size()!=1 || updates[0][4]!=20)
        throw std::runtime_error("revoked extra mods must stay cleared");

    // Wings grant double jump, a pickaxe adds punch damage, a mismatched
    // catalog name drops the grant.
    std::vector<std::string> names(1000,"?");
    names[156]="Fairy Wings"; names[98]="Pickaxe"; names[496]="Wrong Name";
    character_state::configure(names);
    Session worn; worn.id=9;
    check_state(character_state::punch_damage(worn)==6 && character_state::stats(worn).flags==0,"neutral");
    worn.clothing[0]=156; worn.clothing[5]=98; worn.clothing[6]=496;
    const auto s=character_state::stats(worn);
    check_state((s.flags&character_state::double_jump) && character_state::punch_damage(worn)==8 && s.speed==250,
                "wings and pickaxe grants");
    auto lines=character_state::changes({},character_state::active(worn));
    check_state(lines.size()==2 && lines[0].find("mod added")!=std::string::npos,"mod added console lines");
    character_state::grants.clear();
}
