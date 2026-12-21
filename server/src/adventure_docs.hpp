// SPDX-License-Identifier: MIT
#pragma once
// Adventure documentation pages: ClientAdventure::GetDocs @00786b10 (13 pages),
// transcribed in order. Text entries use AddDocsText [constprop] @00786760
// (icon 0: add_smalltext, else add_label_with_icon|small), buttons use
// AddDocsButton @00786040, spacers are add_spacer|small|.
namespace adventure_docs {
struct Entry { char kind; const char* text; int value; }; // 't' text (value icon), 'b' button (value page), 's' spacer
struct Page { const char* title; int icon; std::vector<Entry> entries; };
inline const std::vector<Page>& pages() {
    static const std::vector<Page> table={
        {"How To Use Adventure Items",4722,{
            {'b',"Adv. Items In General",12},
            {'b',"The Adv. Begins/Adventure\'s End",1},
            {'b',"Gateway To Adv.",2},
            {'b',"Tomb Robber/Tomb Gate",3},
            {'b',"Locked Adv. Door",4},
            {'b',"Adv. Rope Piton",5},
            {'b',"Barriers and Braziers",6},
            {'b',"Pedestals and Idol Gates",7},
            {'b',"Angry Adv. Gorilla",8},
            {'b',"Adv. Item - Crystal Goblet",9},
        }},
        {"The Adventure Begins!",4722,{
            {'t',"Use the items `2The Adventure Begins`` and `2Adventure\'s End`` to set up your overall adventure. You don\'t need to use either one to make an adventure, but they can set up a specific challenge. Players try to get from `2The Adventure Begins`` to `2Adventure\'s End`` before time or lives run out.",0},
            {'t',"`2The Adventure Begins``",4722},
            {'t',"When players step here, their `3Adventure Inventory`` is reset. Wrench this item to specify a limit of time or lives. If the player runs out of either time or lives, their `3Adventure Inventory`` is reset again, and they\'ll lose their current checkpoint, respawning at the white door.",0},
            {'t',"`2Adventure\'s End``",4740},
            {'t',"This does nothing if the player hasn\'t begun their adventure at `2The Adventure Begins``. But if they have, and they step here, then they win! All players in the world are notified of how much time they took and how many lives they have left, and their `3Adventure Inventory`` and checkpoint are reset.",0},
        }},
        {"Gateway To Adventure",1682,{
            {'t',"This item works like a `2Door``, but it has up to 5 different destinations the player can choose by tapping buttons. However, not all of the buttons are visible to each player. It depends on which Adventure Items they have collected.",0},
            {'t',"There are also 5 lines of text you can show. These lines can be hidden based on the player\'s Adventure Items as well.",0},
            {'t',"To limit a line or button\'s appearance, you begin the text of the line with special Item Codes.  An Item Code is made of two symbols. The first symbol can be -, +, or #. The second symbol is a letter which says which item you are referring to (such as `3R`` for `2Adventure Item - Rope``).",0},
            {'b',"Adventure Item Codes",10},
            {'t',"You may put multiple Item Codes on the same line, such as `3[+G-R-TYay]``. This line will say \"Yay\" if they are carrying the `2Crystal Goblet``, or they aren\'t carrying the `2Rope`` or the `2Torch``.",0},
            {'t',"Using multiple Item Codes is a lot more useful if you start the line with an `3&``. This symbol means \"AND\". So if you change the above example to `3[&+G-R-TYay]``, now it will only say \"Yay\" if you are carrying the `2Crystal Goblet`` AND you aren\'t carrying the `2Rope`` AND you aren\'t carrying the `2Torch``.",0},
            {'s',"",0},
            {'b',"Examples",11},
        }},
        {"Tomb Robber/Tomb Gate",4742,{
            {'t',"A `2Tomb Robber`` is somebody who wants to steal from the player! Or perhaps wants to help them... A Robber will take items from the player, and in return, can open or close Tomb Gates or Idol Gates.",0},
            {'t',"As the world owner, wrench your `2Tomb Robber`` to adjust its settings. The most significant setting is \"`3Friendly``\". If your Robber is `3Friendly``, it is not so much a Robber as a quest NPC. It won\'t do anything unless the player has all the items it wants. If they do, it will take the items and open/close gates according to the settings. If they don\'t, it will tell them what items it wants.",0},
            {'t',"An `3Unfriendly`` Robber will always trigger its effects when the player steps on it, regardless of whether they have the requested items. It will also take everything it can from the list of items it wants.",0},
            {'b',"Adventure Item Codes",11},
            {'t',"To describe what the Robber wants, fill in the text box with a series of Item Codes. Remember, an `3Unfriendly`` Robber will take anything on the list that you have. A `3Friendly`` Robber won\'t take anything, unless you have all the items listed - then it will take them all!",0},
            {'t',"Examples:",0},
            {'t',"[`3RKT``] - The Robber wants a Rope, Key, and Torch.",0},
            {'t',"[`3III``] - The Robber wants 3 Golden Idols.",0},
            {'s',"",0},
            {'t',"`2One-Use``: If you check this box, the Robber will disappear as soon as it is triggered. It only disappears for the person who triggered it. If you have multiple `3One-Use`` Robbers in your world, only one can be vanished at a time, and the others will re-appear when it vanishes.",0},
            {'t',"The remaining options for a `2Tomb Robber`` are what the Robber will do once it steals from you. It can operate on either `2Idol Gates`` or `2Tomb Gates``, or both. ",0},
            {'t',"The terms `3Open`` and `3Shut`` might be confusing. When a Robber `3Opens`` gates, what that really means is that it is changing the gates from their \'natural\' state. So if a gate is set to be open by the world owner, `3Open``ing it is actually going to close it for the player who triggered the Robber.",0},
            {'t',"Similarly, `3Shut`` means returning the gates to their natural state.  If you check both `3Open Tomb Gates`` and `3Shut Tomb Gates``, the Robber will switch the gates from whatever state they are in to the opposite. You can use this to make a Robber that can change things back and forth for the player.",0},
            {'t',"To picture this puzzling concept, just remember that your world is in a `3Shut`` state when you haven\'t done anything with Adventure Items. `3Open`` is the opposite of that.",0},
        }},
        {"Locked Adventure Door",4698,{
            {'t',"This special door is impassable by players normally. It might as well be a solid block. But if they are carrying `2Adventure Item - Key``, they can walk through it!",0},
        }},
        {"Adventure Rope Piton",4700,{
            {'t',"Place a column of these blocks next to a solid wall, just as you would a `2Climbing Wall``. It will function like a `2Climbing Wall``, except that you can climb it when you are carrying `2Adventure Item - Rope``, rather than wearing `2Climbing Boots``. `2Climbing Boots`` do not help you climb this at all.",0},
            {'t',"Note that the appearance of this item changes when you have a Rope in your `3Adventure Inventory``.",0},
        }},
        {"Braziers and Barriers",4706,{
            {'t',"`2Adventure Brazier``",4704},
            {'t',"This consumes a Torch from a player\'s `3Adventure Inventory`` if they step on it. This ignites the Brazier (and all Braziers in the world) for 10 seconds, but only for the player who lit it.",0},
            {'s',"",0},
            {'t',"`2Adventure Barrier``",4706},
            {'t',"These may be used as blocks. Punch them to switch them from solid to passable. While an `2Adventure Brazier`` is lit, all `2Adventure Barriers`` in the world are switched for the player who lit it. You can use this to make temporary walls, bridges, or passageways that are only usable as long as the `2Adventure Brazier`` is lit.",0},
        }},
        {"Pedestals and Idol Gates",4708,{
            {'t',"`2Adventure Pedestal``",4708},
            {'t',"This consumes a Golden Idol from a player\'s `3Adventure Inventory`` if they step on it. This permanently places an Idol on the Pedestal (and on all Pedestals in the world), but only for the player who stepped there. The only way to remove the idol is to either reset the player\'s `3Adventure Inventory`` (with `2The Adventure Begins``, `2Adventure\'s End``, or just plain leaving the world), or with a `2Tomb Robber``.",0},
            {'s',"",0},
            {'t',"`2Adventure Idol Gate``",4710},
            {'t',"These may be used as blocks. Punch them to switch them from solid to passable. Once an Idol has been placed on a Pedestal, all `2Adventure Idol Gates`` in the world are switched for that player. You can use this to make temporary walls, bridges, or passageways that are only activated once the Idol has been placed.",0},
        }},
        {"Angry Adventure Gorilla",4712,{
            {'t',"These gorillas are deadly, crushing any player who touches them!",0},
            {'t',"But if you punch one while carrying a `2Banana`` in your `3Adventure Inventory``, it will happily eat the Banana for 10 seconds, leaving you safe to pass!",1700},
            {'t',"Like all `2Adventure Items``, the Gorilla is only friendly for the person who punched it. Everybody else is gonna get smashed!",0},
            {'t',"Only one `2Gorilla`` can be eating at a time, so if you feed a second `2Gorilla``, the first one will instantly return to being angry!",0},
        }},
        {"Adventure Item - Crystal Goblet",4738,{
            {'t',"This item works just like all other Adventure Items - you can punch it to collect it into your `3Adventure Inventory``, and `2Gateway to Adventure`` or `2Tomb Robber`` can take it from you.",0},
            {'t',"The only difference is that the Crystal Goblet is extremely `3fragile``! If you get hurt at all while carrying one, it will shatter, and you\'ll have to collect it again!",0},
            {'t',"Use this in your adventure worlds to create an extra special challenge - even getting poked by a `2Cactus`` or singed by `2Lava`` is enough to break the Goblet.",0},
        }},
        {"Adventure Item Codes",1700,{
            {'t',"Each different `2Adventure Item`` has a unique one-letter code you use to reference it in `2Tomb Robber`` and `2Gateway To Adventure`` settings.",0},
            {'s',"",0},
            {'t',"`2Rope``: R",1694},
            {'t',"`2Key``: K",1696},
            {'t',"`2Torch``: T",1702},
            {'t',"`2Banana``: B",1700},
            {'t',"`2Golden Idol``: I",1698},
            {'t',"`2Crystal Goblet``: G",4738},
            {'t',"`2Pineapple``: P",4716},
            {'s',"",0},
            {'t',"In the `2Gateway To Adventure``, you must precede the Item Code with another symbol to indicate what you want to do with it, as below:",0},
            {'t',"`2-`` makes the line/button appear if they do `1not`` have the named item.",482},
            {'t',"`2+`` makes the line/button appear if they `1do`` have the named item.",482},
            {'t',"`2#`` is the same as `2+``, but if they tap the button, the item is taken away from them.",482},
            {'t',"`2&`` can be used at the start of a line to mean that all the symbols shown must be true for the line to appear. Without it, the line will appear if any of them are true.",482},
        }},
        {"Gateway To Adventure Examples",1682,{
            {'t',"Here are some examples to help you with Item Codes:",0},
            {'t',"`3[&+T+TYou have 2 torches.]`` - Like it says, this one shows up if you have 2 torches.",1702},
            {'t',"`3[&#T+TYou have 2 torches, gimme one.]`` - This one shows up if you have 2 torches, and it will take one of them if you tap the button!",1702},
            {'t',"`3[+T+TYou have 1 torch.]`` - Because there is no &, this one is silly - it shows up if you have a torch, or you have a torch. So it\'s the same as `3[+TYou have 1 torch.]``.",1702},
            {'t',"`3[&#B#K#G-IYou have no idol, gimme stuff.]`` - This one only shows up if you have a banana, key, and goblet, and you don\'t have an idol. It will take your banana, key, and goblet away from you when tapped.",1700},
            {'t',"Hopefully those examples have set you down the path of understanding Item Codes! If not, ask the Growtopia Forums for help!",0},
            {'s',"",0},
            {'t',"Here\'s a final practical example. If you set the lines of text on the `2Gateway To Adventure`` as follows:",0},
            {'t',"1. `3[&-R-TYou\'ll need some rope to climb this, and a torch to see.]``",0},
            {'t',"2. `3[&+R-TYou have a rope, but you need a torch!]``",0},
            {'t',"3. `3[&+T-RYou have a torch, but you need a rope!]``",0},
            {'t',"4. `3[&+R+TYou\'ve got just what you need!]``",0},
            {'t',"And then set up the buttons like this:",0},
            {'t',"1. `3[&+T#RTie the rope and light the way]`` with a destination of `3[:TOP]``",0},
            {'t',"2. `3[-T-RFall to your death]`` with a destination of `3[:BOTTOM]``",0},
            {'t',"That setup will provide text explaining what you need (you\'ll only see the text that applies to your situation), and then buttons you can use. If they tap the \'Tie the rope\' button (which only appears if they have both items), they\'ll lose their `2Rope``, but keep their `2Torch``, and travel to :TOP, wherever that is. Tapping the \'Fall\' button (which only appears if they are missing one or both items) will send them to :BOTTOM, which is probably not a good place.",0},
        }},
        {"Adventure Items In General",4740,{
            {'t',"The `2Adventure Items`` are a set of special items that all function in the same way: once placed, they float in the world, waiting to be punched.",0},
            {'t',"When a player punches an `2Adventure Item``, the item is collected into their `3Adventure Inventory``. This is not the same as your normal inventory. Your `3Adventure Inventory`` is a set of icons above your nametag.  You can only carry up to 5 `2Adventure Items`` in it. If you leave the world, they will all disappear. They can\'t be traded or used directly.",0},
            {'t',"Everything involving `2Adventure Items`` is personal to each player. When you punch an `2Adventure Item``, only you see it change. To everyone else, it is still there, and they can collect it too. Keep this concept in mind for all the Adventure features. If you see somebody floating in the air above an `2Adventure Barrier`` that\'s not solid, don\'t be confused - it\'s solid for them!",0},
            {'s',"",0},
            {'t',"Once you have collected an `2Adventure Item``, there are a few places it can be useful. Check out the other sections in this documentation to see what can be done with these items.",0},
            {'t',"Use `2Adventure Items`` and the associated other Adventure features to build a unique, personalized adventure for players who visit your world! You can make puzzles, not just parkour!",0},
            {'s',"",0},
        }},
    };
    return table;
}
} // namespace adventure_docs
