// SPDX-License-Identifier: MIT
// GrowID creation (dialogs.md section 3). Accounts stay in the process-local
// grow_accounts table from session.hpp; nothing is written to disk.
#pragma once
namespace dialogs {
struct GrowForm { std::string name, password, verify, email; };
inline std::map<uint32_t,GrowForm> grow_forms; // typed values kept per connection id
// IsNameAllowed: the historical reserved list was not recovered; these are private policy.
inline bool reserved_name(const std::string& lower) {
    for(const char* name:{"admin","mod","moderator","system","server","growtopia","guest"}) if(lower==name) return true;
    return false;
}
// IsBadPassword: the historical list was not recovered; private minimum policy.
inline bool bad_password(const std::string& password,const std::string& name) {
    if(password==name) return true;
    for(const char* weak:{"password","123","1234","12345","123456","qwerty","abc123","111111"}) if(password==weak) return true;
    return false;
}
// OnRequestGrowIDDialog @006135d0.
inline std::string grow_id_script(const GrowForm& form,const std::string& error) {
    return "set_default_color|`o\nadd_label_with_icon|big|`wGet a GrowID``|left|206|\nadd_spacer|small|\nadd_textbox|"
        +(error.empty()?std::string("A `wGrowID`` means you can use a name and password to logon from any device."):error)
        +"|left|\nadd_spacer|small|\nadd_textbox|This `wname`` will be reserved for you and `wshown to other players``, so choose carefully!|left|\n"
        "add_text_input|logon|Name|"+form.name+"|12|\nadd_text_input|password|Password|"+form.password+"|12|\n"
        "add_text_input|password_verify|Password Verify|"+form.verify+"|12|\n"
        "add_textbox|Your `wemail address`` will only be used for account verification purposes and won't be spammed or shared. If you use a fake email, you'll never be able to recover or change your password.|left|\n"
        "add_text_input|email|Email|"+form.email+"|64|\nend_dialog|growid_apply|Cancel|Get My GrowID!|\n";
}
// ShowGetGrowIDNag @00613100.
inline std::string grow_id_nag_script() {
    return "set_default_color|`o\nadd_label_with_icon|big|`w`4Warning!``|left|18|\nadd_textbox|`oYou are currently using a `4temporary account``.|left|\n"
        "add_button|growid|`w`2Get a GrowID``|noflags|0|0|\nadd_button||`wNo thanks, I'll live dangerously``|noflags|0|0|\nend_dialog|growid_nag|||\n";
}
// HandleGrowIDApply @00613b40: the first failing rule re-opens the form with its message.
inline std::string grow_id_error(const GrowForm& form) {
    const auto& name=form.name;
    if(name.find(' ')!=std::string::npos) return "`4Oops!``  Your `$GrowID`` name can't have spaces in it.";
    if(name.find('`')!=std::string::npos) return "`4Oops!`` You can't use color codes in your `$GrowID``.";
    if(!std::all_of(name.begin(),name.end(),[](unsigned char c){return std::isalnum(c);}))
        return "`4Oops!`` You can only use letters and numbers in your GrowID.";
    if(form.password!=form.verify) return "`4Oops!``  Passwords don't match.  Try again.";
    if(form.email.size()<6 || form.email.find('@')==std::string::npos)
        return "`4Oops!``  Look, if you'd like to be able try retrieve your password if you lose it, you'd better enter a real email.  We promise to keep your data 100% private and never spam you.";
    if(form.password.size()<3 || form.password.size()>12) return "`4Oops!``  Your password must be between `$3`` and `$12`` characters long.";
    if(name.size()<3 || name.size()>12) return "`4Oops!``  Your `wGrowID`` must be between `$3`` and `$12`` characters long.";
    const auto lower=grow_key(name);
    if(reserved_name(lower)) return "`4Oops!``  To reduce confusion, that `wname`` has been `$reserved``.  Please choose a different `wGrowID`` name.";
    // The tail of the historical "name taken" sentence was not recovered.
    if(grow_accounts.count(lower)) return "`4Oops!`` The name `w"+name+"`` is already taken.";
    if(bad_password(grow_key(form.password),lower)) return "`4Oops!`` That is not a safe password.  You tryin' to get hacked?! Enter a better one.";
    if(!valid_grow_password(form.password)) return "`4Oops!`` That is not a safe password.  You tryin' to get hacked?! Enter a better one.";
    return "";
}
inline bool handle_grow_id(ENetPeer* peer,Session& s,const Fields& f) {
    const auto action=value(f,"action");
    const auto dialog=action=="dialog_return"?value(f,"dialog_name"):"";
    const bool open=action=="growid" || ((dialog=="growid_nag") && value(f,"buttonClicked")=="growid");
    if(!open && dialog!="growid_apply") return false;
    if(!s.grow_id.empty() || s.account_id) { log("GROWID ignored: already has a tankID"); return true; }
    if(s.phase!=Phase::world) { say(peer,"Enter a world before creating a GrowID."); return true; }
    if(open) { show(peer,grow_id_script(grow_forms[s.id],"")); return true; }
    GrowForm form{field(f,"logon"),field(f,"password"),field(f,"password_verify"),field(f,"email")};
    for(auto* text:{&form.name,&form.password,&form.verify,&form.email}) if(text->size()>64) text->resize(64);
    grow_forms[s.id]=form;
    if(auto error=grow_id_error(form); !error.empty()) { show(peer,grow_id_script(form,error)); return true; }
    uint32_t user_id=0;
    if(!register_grow_account(form.name,form.password,user_id)) {
        show(peer,grow_id_script(form,"`4Oops!`` The name `w"+form.name+"`` is already taken.")); return true;
    }
    grow_forms.erase(s.id);
    set_grow_id(peer,s,grow_accounts.at(grow_key(form.name)));
    sfx(peer,"audio/piano_nice.wav");
    show(peer,"set_default_color|`o\nadd_label_with_icon|big|`wGrowID GET!``|left|206|\nadd_textbox|A `wGrowID`` with the log on of `w"+form.name
        +"`` and the password of `w"+form.password+"`` created.  Write them down, they will be required to log on from now on!|left|\nend_dialog|growid_apply|Continue||\n");
    log("GROWID_CREATE name="+printable(form.name)+" user_id="+std::to_string(user_id)+" storage=in-memory");
    return true;
}
}
