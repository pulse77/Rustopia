// SPDX-License-Identifier: MIT
#pragma once
// Patterns the historical SwearFilter @007238e0 blocks, in its order. "." matches
// any character; a space also matches the end of the text.
inline constexpr const char* swear_words[]={
    "F.UCK", "FU.CK", "FUC.K", "FUCK", "FVCK", "PHUCK", "FUK", "FCK", "FUC ", "F U C K", "CUNT", "KUNT",
    "KIKE", "VAGINA", "DICK", "FAG", "PHAG", "COCKSUCKER", "MASTURBATE", "SHIT", "COCK", "NIGGER", "N1GGER",
    "NIGGA", "NIGER", "BITCH", "BITC.H", "B.ITCH", "BICH ", "ASSHOLE", "ASS HOLE", "PENIS", "PECKER", "CLIT",
    "TWAT", "DILDO", "QUEEF", "PUSSY", "PUSSIES", "SIBAL", "TANGA", "BOBO ", "GAGO", "PORN", "FITTA",
};
// IsSayingSomethingNaaasty @00722ef0: any of these in a broadcast keeps it from
// everyone but the sender. The text is lower case with a space put in front.
inline constexpr const char* nasty_words[]={
    "faggot", "cunt", "nigger", "blowjob", "suck my", "porn", " erection", " twat ", "masturba", " orgy",
    "havesex", "weebly", " hacks", "hack.com", " hacker", "casino", "fuck", "drop game", "dropgame", "amateurz",
    "amatuerz", "judi", "bokep", "scammer", " collected ", "csn", ".tk", ",tk", "pixelworlds", "pixel worlds",
    "portal worlds", "portalworlds",
};
