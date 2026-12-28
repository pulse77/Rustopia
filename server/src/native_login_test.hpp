// SPDX-License-Identifier: MIT
// Login sequence of the original 5.63 Windows client (protocol 230): web token,
// OnSendToServer, then a transfer login that carries no usable GrowID.
#pragma once
static void native_login_test() {
    auto check=[](bool ok,const char* what) { if(!ok) test_failed(std::string("native login: ")+what); };
    std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> sent;
    auto saw=[&](const std::string& text) {
        for(const auto& [peer,bytes]:sent) if(std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    auto* previous=test_outbox; test_outbox=&sent;
    Options options; wire::Items items; items.bytes={1};
    ENetPeer first{}, second{};
    Session token, transfer;
    handle_text(&first,token,options,items,2,{{"protocol","230"},{"ltoken","synthetic"}},{});
    check(token.phase==Phase::blocked && saw("OnSendToServer"),"token login is redirected");
    check(sent.size()==1 && wire::parse_variants(sent[0].second.data()+60,sent[0].second.size()-60).size()==7,"seven variants");
    check(wire::parse_variants(sent[0].second.data()+60,sent[0].second.size()-60)[5].number==1,"items load on redirect");
    sent.clear();
    handle_text(&second,transfer,options,items,2,{{"protocol","230"},{"game_version","5.63"},
        {"requestedName",""},{"tankIDName","Somebody"},{"tankIDPass",""},{"aat","2"}},{});
    check(transfer.phase==Phase::accepted && transfer.name=="Guest" && saw("OnSuperMainStartAcceptLogonHrdxs47254722215a"),
        "transfer login is accepted as a guest");
    test_outbox=previous;
}
