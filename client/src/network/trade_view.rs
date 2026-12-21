// SPDX-License-Identifier: MIT
//! Logical coordinates from the two supplied 1024 by 768 trade views.
use super::Session;
use crate::render::{Action, Canvas, Hit, Rect, Resources, WHITE};
use crate::{
    world_hud::{Hud, frame},
    world_view::WorldRenderer,
};

fn panel_top(inventory_top: f32) -> f32 {
    (inventory_top * 2. / 3. - 220.).clamp(80., 416.)
}

impl Session {
    pub fn partner_items(&self) -> impl Iterator<Item = u16> + '_ {
        self.trade
            .iter()
            .flat_map(|t| t.theirs.slots.iter().map(|&(id, _)| id).take(4))
    }

    pub fn draw_trade(&self, c: &mut Canvas, res: &Resources, hud: &Hud, renderer: &WorldRenderer) {
        let Some(t) = self.trade.as_ref() else { return };
        let s = (c.width as f32 / 1024.).min(c.height as f32 / 768.);
        let top = panel_top(hud.inventory_top());
        let y0 = c.height as f32 / 768. * (top + 220.) - 220. * s;
        let blue = [133, 184, 204, 255];
        let gold = [255, 227, 177, 255];
        for (mine, offer, x) in [
            (true, &t.mine, 10. * s),
            (false, &t.theirs, c.width as f32 - 378. * s),
        ] {
            let r = |dx: f32, dy: f32, w: f32, h: f32| Rect {
                x: x + dx * s,
                y: y0 + dy * s,
                w: w * s,
                h: h * s,
            };
            let panel = r(0., 0., 368., 152.);
            c.rect(panel, [20, 86, 111, 205]);
            frame(
                c,
                res.tex("game/gui_box_white.rttex"),
                panel,
                blue,
                s * 2. / 3.,
            );
            c.hits.push(Hit {
                rect: panel,
                action: Action::TradePanel,
            });
            let mut slots = offer.slots.iter();
            for i in 0..4 {
                let dx = 10. + 80. * i as f32;
                c.blit(
                    res.tex("game/gui_itembox.rttex"),
                    Rect {
                        x: 0.,
                        y: 0.,
                        w: 40.,
                        h: 40.,
                    },
                    r(dx, 17., 78., 78.),
                    WHITE,
                    false,
                );
                if let Some(&(id, qty)) = slots.next() {
                    if mine {
                        c.hits.push(Hit {
                            rect: r(dx, 17., 78., 78.),
                            action: Action::RemoveOffer(id),
                        });
                    }
                    if let Some(db) = &self.items {
                        renderer.draw_item(c, db, id, r(dx + 8., 25., 62., 62.));
                    }
                    let text = qty.to_string();
                    let (font, scale) = res.font(24. * s);
                    c.label(
                        res,
                        &text,
                        x + (dx + 70.) * s - font.text_width(&text, scale),
                        y0 + 62. * s,
                        24. * s,
                        WHITE,
                        true,
                    );
                }
                if offer.accepted || offer.locked {
                    for (width, color) in [(9., [255, 120, 25, 255]), (5., WHITE)] {
                        for j in -9..=19 {
                            let a = j as f32;
                            c.rect(
                                r(
                                    dx + 48. + a - width / 2.,
                                    34. - a.abs() * 1.35 - width / 2.,
                                    width,
                                    width,
                                ),
                                color,
                            );
                        }
                    }
                }
            }
            let label = if offer.slots.len() > 4 {
                format!("{} items - see console", offer.slots.len())
            } else if mine {
                "Select an item from the".into()
            } else if offer.slots.is_empty() {
                format!("Waiting for {}", t.name)
            } else {
                format!("{}'s offer.", t.name)
            };
            c.clip = Some(panel);
            c.label(
                res,
                &label,
                x + 18. * s,
                y0 + 98. * s,
                22. * s,
                if mine { gold } else { WHITE },
                false,
            );
            if mine && offer.slots.len() <= 4 {
                c.label(
                    res,
                    "inventory.",
                    x + 18. * s,
                    y0 + 123. * s,
                    22. * s,
                    gold,
                    false,
                );
            }
            c.clip = None;
            let center = x + 184. * s;
            let label = match (mine, offer.locked) {
                (true, true) => "Unlock",
                (true, false) => "Lock",
                _ => "Check Prices",
            };
            c.button(
                res, label, center, y0 - 70. * s, 32. * s, 11. * s, true,
                [80, 113, 127, 255],
                // 5.63 1407c29be: the `CheckPrice` button sends trade_check_price.
                if mine { Action::TradeLock } else { Action::TradeCheckPrice },
            );
            if !mine && !self.trade_prices {
                c.label(
                    res,
                    "Unavailable",
                    center - 52. * s,
                    y0 - 33. * s,
                    15. * s,
                    gold,
                    true,
                );
            }
            let label = if mine { "Cancel" } else if t.mine.accepted { "Undo" } else { "Accept" };
            let rect = r(114., 178., 140., 55.);
            c.nine_slice(
                res.tex("game/gui_box_upwhite.rttex"),
                rect,
                if mine { [198, 0, 0, 255] } else { blue },
                6. * s,
            );
            let (font, scale) = res.font(34. * s);
            c.label(
                res,
                label,
                center - font.text_width(label, scale) / 2.,
                y0 + 186. * s,
                34. * s,
                if !mine && t.mine.accepted {
                    [144, 234, 148, 255]
                } else {
                    WHITE
                },
                true,
            );
            c.hits.push(Hit {
                rect,
                action: if mine {
                    Action::TradeCancel
                } else {
                    Action::TradeAccept
                },
            });
        }
        if let Some(text) = self.trade_banner() {
            let (font, scale) = res.font(25. * s);
            let size =
                25. * s * (c.width as f32 * 0.9 / font.text_width(text, scale).max(1.)).min(1.);
            let (font, scale) = res.font(size);
            let w = font.text_width(text, scale);
            let x = (c.width as f32 - w) / 2.;
            let y = y0 + 110. * s;
            c.rect(
                Rect {
                    x: x - 9. * s,
                    y: y - 5. * s,
                    w: w + 18. * s,
                    h: size + 14. * s,
                },
                [0, 0, 0, 205],
            );
            c.label(res, text, x, y, size, WHITE, true);
        }
    }
}

#[test]
fn trade_panels_follow_inventory_and_stop_above_quickbar() {
    assert_eq!(panel_top(1120.), 416.);
    assert_eq!(panel_top(649.5), 213.);
    assert_eq!(panel_top(0.), 80.);
}

#[test]
fn trade_controls_follow_both_inventory_positions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.join("items.dat").is_file() {
        return;
    }
    let res = Resources::load(&root).unwrap();
    let mut session = Session::new("Test").unwrap();
    session.trade = Some(super::Trade {
        name: "Partner".into(),
        mine: super::Offer {
            slots: vec![(370,1), (2,3)],
            ..Default::default()
        },
        ..Default::default()
    });
    let renderer = WorldRenderer::default();
    let mut hud = Hud::default();
    hud.inventory_open = true;
    for (y, expected) in [(956., 594.), (649.5, 391.)] {
        hud.inventory_y = y;
        let mut c = Canvas::new(1024, 768);
        session.draw_trade(&mut c, &res, &hud, &renderer);
        let actions: Vec<_> = c.hits.iter().filter_map(|hit| match hit.action {
            Action::RemoveOffer(id) => Some(id),
            _ => None,
        }).collect();
        assert_eq!(actions, [370,2]);
        assert!(c.hits.iter().any(|h| h.action == Action::TradeCheckPrice));
        for (action, x) in [(Action::TradeAccept, 830.), (Action::TradeCancel, 194.)] {
            let rect = c.hits.iter().find(|h| h.action == action).unwrap().rect;
            assert_eq!((rect.x + rect.w / 2., rect.y), (x, expected));
        }
        if y < 700. {
            c.write_png(std::path::Path::new("target/trade-panels.png"))
                .unwrap();
        }
    }
}
