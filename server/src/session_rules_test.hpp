// SPDX-License-Identifier: MIT
#pragma once

// Pure rules from session_rules.hpp (docs/research/server-parity/player-session.md).
inline void session_rules_test() {
    auto ok=[](bool value,const char* what) { if(!value) throw std::runtime_error(std::string("session rules: ")+what); };
    ok(session_rules::name_problem("GARDEN").empty(),"plain name");
    ok(session_rules::name_problem(std::string(25,'A'))=="`4World name too long, try again.","long name");
    ok(session_rules::name_problem("MY WORLD").rfind("Sorry, spaces",0)==0,"spaces");
    ok(session_rules::name_problem("ADMIN").find("not a valid world name")!=std::string::npos,"reserved name");
    ok(session_rules::name_problem("PORNO").find("not a valid world name")!=std::string::npos,"bad word");
    ok(session_rules::name_problem("HELL")=="That world is beyond you at this time.","hell");
    ok(travel::scale(0)=="0.40" && travel::scale(5)=="0.55" && travel::scale(30)=="0.70","floater scale");
    ok(session_rules::clean("  hi   there  ")=="hi there" && session_rules::clean(std::string(200,'x')).size()==128,"chat cleaning");
    ok(session_rules::rating("hi")==2 && session_rules::rating(std::string(45,'a'))==4 && session_rules::rating(std::string(90,'a'))==5,"spam rating");
    ok(session_rules::looks_like_bot("visit mysite.weebly.com") && !session_rules::looks_like_bot("hello"),"bot text");
    Session s;
    ok(!session_rules::damage(s,1) && !session_rules::damage(s,3) && session_rules::damage(s,1),"health pool of five");
    ok(session_rules::check_move(s,100,100,10,10).empty() && session_rules::check_move(s,900,100,0,0)=="moved too far"
       && session_rules::check_move(s,110,100,9001,0)=="Illegal speed","movement limits");
    session_rules::forget(s);
}
