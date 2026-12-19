//! Offline title submenus recovered from Windows 2.994; docs/research/title-secondary-menus.md.
use crate::{
    render::{
        Action, BLUE, Canvas, Hit, MUTED_BLUE, Page, Rect, Resources, View, WHITE, checkbox,
        draw_field, wrapped,
    },
    save::Save,
};

pub const PERSONAL_MASKS: [u32; 9] = [0, 0x20, 1, 2, 0x40, 0x80, 4, 0x100, 8];
pub struct SecondaryState {
    pub personal_password: String,
    pub confirmation: String,
    pub parental_flags: [bool; 9],
    pub privacy: bool,
    pub unlocked: bool,
    pub saved_password: String,
}
impl SecondaryState {
    pub fn new(save: &Save) -> Self {
        let saved_password = save.text("parentalpass");
        let flags = save.integer("Client", 0);
        let mut parental_flags = PERSONAL_MASKS.map(|mask| flags & mask != 0);
        parental_flags[0] = save.integer("swearFilter", 1) != 0;
        Self {
            personal_password: String::new(),
            confirmation: saved_password.clone(),
            parental_flags,
            privacy: true,
            unlocked: saved_password.is_empty(),
            saved_password,
        }
    }
}

// Match the renderer's word wrapping to stack recovered content by measured height.
fn paragraph(
    c: &mut Canvas,
    res: &Resources,
    text: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> f32 {
    let font = if height > res.normal.line_height as f32 {
        &res.big
    } else {
        &res.normal
    };
    let scale = height / font.line_height as f32;
    let measure = |s: &str| {
        let mut plain = String::new();
        let mut it = s.chars();
        while let Some(ch) = it.next() {
            if ch == '`' {
                it.next();
            } else {
                plain.push(ch);
            }
        }
        font.text_width(&plain, scale)
    };
    let mut count = 0;
    for p in text.split('\n') {
        let mut line = String::new();
        for word in p.split(' ') {
            let test = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && measure(&test) > width {
                count += 1;
                line = word.to_string();
            } else {
                line = test;
            }
        }
        count += 1;
    }
    wrapped(c, res, text, x, y, width, height, WHITE);
    y + count as f32 * height
}

pub fn compose(c: &mut Canvas, res: &Resources, v: &View, state: &SecondaryState) {
    let w = c.width as f32;
    let h = c.height as f32;
    let sx = w / 1024.;
    let sy = h / 768.;
    let x = |n: f32| n * sx;
    let y = |n: f32| n * sy;
    let bottom = h - y(108.);
    let scroll = v.scroll * sy;
    c.clip = Some(Rect {
        x: 0.,
        y: 0.,
        w,
        h: bottom,
    });
    let hit_start = c.hits.len();
    match v.page {
        Page::About => {
            c.label(res, "About", x(5.), -scroll, h / 9., WHITE, false);
            let size = h / 26.;
            let width = x(950.);
            let left = x(5.);
            let mut top = y(95.) - scroll;
            // 5.63 GetVersionString (140396ba0): "V" + the game version.
            let heading = format!(
                "Growtopia V{} ``\n`6(c) 2013 Ubisoft Entertainment. All Rights Reserved. Growtopia logo, Ubisoft and the Ubisoft logo are trademarks of Ubisoft Entertainment in the U.S. and/or other countries``\n\n`6Growtopia created by:\n",
                crate::protocol::modern_version()
            );
            top = paragraph(
                c,
                res,
                &heading,
                left,
                top,
                width,
                size,
            );
            top = paragraph(
                c,
                res,
                "`wSeth A. Robinson```6 - Has been designing and programming games for like, forever, man.``",
                left,
                top + y(20.),
                width,
                size,
            );
            c.hits.push(Hit {
                rect: Rect {
                    x: left,
                    y: top - size * 2.,
                    w: width,
                    h: size * 2.,
                },
                action: Action::Link("https://www.rtsoft.com"),
            });
            top = paragraph(
                c,
                res,
                "`wMike Hommel```6 - Another indie who's made like a million things.``",
                left,
                top + y(20.),
                width,
                size,
            );
            c.hits.push(Hit {
                rect: Rect {
                    x: left,
                    y: top - size * 2.,
                    w: width,
                    h: size * 2.,
                },
                action: Action::Link("https://www.hamumu.com"),
            });
            for (label, url) in [
                ("Privacy Policy", "https://legal.ubi.com/privacypolicy"),
                ("Terms of Use", "https://legal.ubi.com/termsofuse"),
                ("EULA", "https://legal.ubi.com/eula"),
                ("Growtopia Forums", "https://growtopiagame.com/forums/"),
                ("Growtopia On Twitter", "https://twitter.com/growtopiagame"),
                (
                    "Growtopia On Facebook",
                    "https://www.facebook.com/growtopia",
                ),
            ] {
                top += y(20.);
                c.button(
                    res,
                    label,
                    left,
                    top,
                    h / 18.,
                    x(5.),
                    false,
                    BLUE,
                    Action::Link(url),
                );
                top += h / 18. + y(20.);
            }
            top += y(20.);
            c.label(res, "Credits", left, top, h / 9., WHITE, false);
            top += h / 9. + y(20.);
            let credits = "`6Original soundtrack by Cory Mollenhour (`wcory.mollenhour.com``)\nAdditional music by Firebrand Boy (Philip Cunningham, `wfirebrandboy.org``)\nNo Frills Cumbia by Kevin MacLeod (`wincompetech.com``)\nAdditional Music by DST (`wnosoapradio.us``)\nAudio engine: Audiere: A High-Level Sound Playback System Audiere (C) Chad Austin 2001-2003\nAssorted icons by Lorc (`wgame-icons.net``)\n\n\nSpecial thanks to:\nSolange Hommel\nAkiko Robinson\nPhil Hassey (`wwww.philhassey.com``)\nMike Kasprzak (`wwww.toonormal.com``)\nMark Fassett (`wwww.markfassett.com``)\nCosmo Robinson and Shunta Ando\n\nThis product includes software from the `wProton SDK`` developed by `wSeth A. Robinson`` ( `wwww.rtsoft.com`` )\n\n";
            top = paragraph(c, res, credits, left, top, width, size);
            paragraph(
                c,
                res,
                &format!("Screen resolution: `w{} ``by `w{}", c.width, c.height),
                left,
                top,
                width,
                size,
            );
        }
        Page::Personal if !state.unlocked && !state.saved_password.is_empty() => {
            c.label(
                res,
                "Personal Settings Verify",
                x(5.),
                -scroll,
                h / 9.,
                WHITE,
                false,
            );
            let top = paragraph(
                c,
                res,
                "`6A `5Personal Settings`` password has been set. I hope you know it!",
                x(5.),
                y(110.) - scroll,
                x(950.),
                h / 26.,
            );
            c.label(
                res,
                "`5Personal Settings`` Password: ",
                x(5.),
                top + y(30.),
                h / 26.,
                WHITE,
                false,
            );
            draw_field(
                c,
                res,
                v,
                3,
                Rect {
                    x: x(430.),
                    y: top + y(28.),
                    w: x(280.),
                    h: h / 26. + y(8.),
                },
                &"*".repeat(state.personal_password.chars().count()),
                h / 26.,
                true,
            );
        }
        Page::Personal => {
            c.label(
                res,
                "Personal Settings",
                x(5.),
                -scroll,
                h / 9.,
                WHITE,
                false,
            );
            let size = h / 26.;
            let mut top = paragraph(
                c,
                res,
                "`6Set a password below and it will be required to access this menu. Leave blank for no password.\n",
                x(5.),
                y(110.) - scroll,
                x(950.),
                size,
            );
            for (index, label, value) in [
                (
                    3,
                    "`5Personal Settings`` Password: ",
                    &state.personal_password,
                ),
                (4, "Password confirmation: ", &state.confirmation),
            ] {
                c.label(res, label, x(5.), top, size, WHITE, false);
                draw_field(
                    c,
                    res,
                    v,
                    index,
                    Rect {
                        x: x(430.),
                        y: top,
                        w: x(280.),
                        h: size + y(8.),
                    },
                    &"*".repeat(value.chars().count()),
                    size,
                    true,
                );
                top += size + y(28.);
            }
            for (i, label) in [
                "Filter inappropriate language",
                "Disable public broadcast messages",
                "Show chat only from friends",
                "Disable adding friends",
                "Disable guild invites",
                "Disable guild flag",
                "Disable player text on signs and bulletin boards",
                "Disable Billboard",
                "Disable In App Purchase options",
            ]
            .iter()
            .enumerate()
            {
                let r = Rect {
                    x: x(5.),
                    y: top,
                    w: x(46.),
                    h: x(46.),
                };
                checkbox(c, res, r, state.parental_flags[i], true);
                paragraph(c, res, label, x(66.), top, x(900.), size);
                c.hits.push(Hit {
                    rect: Rect { w: x(965.), ..r },
                    action: Action::PersonalToggle(i),
                });
                top += y(70.);
            }
        }
        Page::Privacy => {
            c.label(
                res,
                "Privacy Settings",
                x(5.),
                -scroll,
                h / 9.,
                WHITE,
                false,
            );
            let size = h / 26.;
            let top = paragraph(
                c,
                res,
                "We use different technologies to allow us and our partners to recognize your device and store some information about your preferences or past actions.\nWe can collect, process and share information to offer you the best possible experience, for example:\n\n- To measure player behaviour and improve our apps\n- To process online payment\n- To debug our games\n- To fight against fraud\n- To provide you with supplementary services\n\nTo manage your preferences in more detail, please review the options below:\n",
                x(5.),
                y(110.) - scroll,
                x(950.),
                size,
            );
            let r = Rect {
                x: x(5.),
                y: top,
                w: x(46.),
                h: x(46.),
            };
            checkbox(c, res, r, state.privacy, true);
            let end = paragraph(
                c,
                res,
                "I accept that Ubisoft processes my data for its own use\nor shares it with trusted partners for marketing purposes.",
                x(66.),
                top,
                x(900.),
                size,
            );
            c.hits.push(Hit {
                rect: Rect {
                    w: x(965.),
                    h: (end - top).max(r.h),
                    ..r
                },
                action: Action::PrivacyToggle,
            });
            paragraph(
                c,
                res,
                "If this setting is on, you will receive more relevant information about games and see ads based on your activity and preferences.",
                x(5.),
                end + y(20.),
                x(950.),
                size,
            );
        }
        _ => {}
    }
    // Clip hit rectangles as well as pixels, so scrolled controls cannot intercept the footer.
    for hit in &mut c.hits[hit_start..] {
        let top = hit.rect.y.max(0.);
        let end = (hit.rect.y + hit.rect.h).min(bottom);
        hit.rect.y = top;
        hit.rect.h = (end - top).max(0.);
    }
    c.clip = None;
    let back = if v.page == Page::About {
        Page::Title
    } else {
        Page::Options
    };
    c.button(
        res,
        "Back",
        x(16.),
        bottom,
        h / 11.,
        y(20.),
        false,
        MUTED_BLUE,
        Action::Page(back),
    );
    if v.page == Page::Personal {
        let action = if state.unlocked {
            Action::PersonalApply
        } else {
            Action::UnlockPersonal
        };
        c.button(
            res,
            "OK",
            w - x(120.),
            bottom,
            h / 11.,
            y(20.),
            false,
            MUTED_BLUE,
            action,
        );
    }
}
