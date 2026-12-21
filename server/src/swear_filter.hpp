// SPDX-License-Identifier: MIT
#pragma once
// Text rules shared by the dialogs: SwearFilter @007238e0, ReplaceSwear
// @00722b00, IsNameAllowed @00725b40, IsBadWorldName @00723850 and
// IsBadPassword @00513fc0.
#include <random>
#include "../data/swear_words.hpp"

namespace swear {
// Colour codes are skipped, in the text and in the replacement.
inline void replace(std::string& text,const std::string& word) {
    static std::mt19937 rng{std::random_device{}()};
    for(size_t at=0;at<text.size();++at) {
        if(text[at]=='`') { ++at; continue; }
        size_t skipped=0; bool match=true;
        for(size_t k=0;k<word.size() && match;++k) {
            size_t p=at+k+skipped;
            while(p<text.size() && text[p]=='`') { skipped+=2; p+=2; }
            if(p>=text.size()) match=word[k]==' ';
            else match=word[k]=='.' || std::toupper(static_cast<unsigned char>(text[p]))==word[k];
        }
        if(!match) continue;
        unsigned symbol=rng()%4;
        for(size_t p=at,left=word.size();left && p<text.size();++p) {
            if(text[p]=='`') { ++p; continue; }
            text[p]="@!#?"[symbol++%4]; --left;
        }
    }
}
inline std::string filter(std::string text) {
    for(const char* word:swear_words) replace(text,word);
    return text;
}
inline bool clean(const std::string& text) { return filter(text)==text; }
// IsSayingSomethingNaaasty @00722ef0, used by DoBroadcast only.
inline bool nasty(const std::string& text) {
    std::string low=" ";
    for(unsigned char c:text) low+=char(std::tolower(c));
    const auto has=[&](const char* word) { return low.find(word)!=std::string::npos; };
    for(const char* word:nasty_words) if(has(word)) return true;
    if((has("no scam") || has("noscam")) && (has("drop g") || has("dropg"))) return true;
    if((has("quit") && has("drop")) || (has(" min") && has(" bet"))) return true;
    return has(" sex") && !has("sexy") && !has("sexi");
}
// Lower-case input; only letters and digits count.
inline bool name_allowed(const std::string& lower) {
    std::string plain;
    for(char c:lower) if((c>='a' && c<='z') || (c>='0' && c<='9')) plain+=c;
    for(const char* reserved:{"seth","sethr","admin","rtsoft","codedojo","system","skidz","skids","moderator","thegods","god","hamumu",
                              "heroman","sethrobinson","mikehommel","satan","gods"})
        if(plain==reserved) return false;
    return true;
}
// "sexi..." and "sexy" pass.
inline bool bad_world_name(const std::string& lower) {
    const auto has=[&](const char* text) { return lower.find(text)!=std::string::npos; };
    if(has("sex")) return !has("sexi") && !has("sexy");
    return has("porn") || has("bokep") || has("redboner");
}
inline bool bad_password(const std::string& password,const std::string& name) {
    if(password==name || password==name+"1") return true;
    for(const char* weak:{"growtopia","123","1234","0000","password","abc","qwerty"}) if(password==weak) return true;
    return false;
}
} // namespace swear
