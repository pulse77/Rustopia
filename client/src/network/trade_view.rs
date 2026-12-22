// SPDX-License-Identifier: MIT
//! Logical coordinates from the two supplied 1024 by 768 trade views.
use super::Session;
use crate::render::{Action, Canvas, Hit, Rect, Resources, WHITE, wrapped};
use crate::{
    world_hud::{Hud, frame},
    trade_motion::faded,
    world_view::WorldRenderer,
};

fn panel_top(inventory_top: f32) -> f32 {
    (inventory_top * 2. / 3. - 220.).clamp(80., 416.)
}

/// The `gui_itembox` cell of 5.63 GetItemBoxColorFromItemInfo (140438180), by item type:
/// frame n is column n % 3, row n / 3. No item gives the grey frame.
fn box_frame(action: Option<u8>) -> [f32; 2] {
    let frame = match action {
        None | Some(37 | 64 | 129) => 7,
        Some(3) => 6,
        Some(8) => 5,
        Some(18 | 22 | 23 | 28) => 1,
        Some(19) => 3,
        Some(20 | 107) => 8,
        _ => 0,
    };
    [(frame % 3) as f32 * 40., (frame / 3) as f32 * 40.]
}

impl Session {
    pub fn partner_items(&self) -> impl Iterator<Item = u16> + '_ {
        self.trade
            .iter()
            .flat_map(|t| t.theirs.slots.iter().map(|&(id, _)| id).take(4))
    }

    pub fn draw_trade(&self, c: &mut Canvas, res: &Resources, hud: &Hud, renderer: &WorldRenderer) {
        if let Some((old, at)) = &self.closing_trade
            && let Some(alpha) = crate::trade_motion::closing_alpha(*at, self.clock)
        {
            let first = c.hits.len();
            self.draw_trade_window(old, Some(alpha), c, res, hud, renderer);
            c.hits.truncate(first);
        }
        if let Some(t) = &self.trade {
            self.draw_trade_window(t, None, c, res, hud, renderer);
        }
    }

    /// `fading` is the opacity of a window that closes; its boxes are gone at once.
    fn draw_trade_window(
        &self,
        t: &super::Trade,
        fading: Option<f32>,
        c: &mut Canvas,
        res: &Resources,
        hud: &Hud,
        renderer: &WorldRenderer,
    ) {
        let tint = |colour| faded(colour, fading.unwrap_or(1.));
        let s = (c.width as f32 / 1024.).min(c.height as f32 / 768.);
        let top = panel_top(hud.inventory_top());
        let y0 = c.height as f32 / 768. * (top + 220.) - 220. * s;
        let blue = [133, 184, 204, 255];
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
            // 1407c404f: 0x9f7d27a0.
            c.rect(panel, tint([39, 125, 159, 160]));
            frame(
                c,
                res.tex("game/gui_box_white.rttex"),
                panel,
                tint(blue),
                s * 2. / 3.,
            );
            c.hits.push(Hit {
                rect: panel,
                action: Action::TradePanel,
            });
            let mut slots = offer.slots.iter();
            for i in 0..if fading.is_some() { 0 } else { 4 } {
                let bob = self.trade_bobs.offset(mine, i, self.clock);
                let dx = 10. + 80. * i as f32;
                let slot = slots.next().copied();
                let item = slot.and_then(|(id, _)| self.items.as_ref()?.records.get(id as usize));
                let [frame_x, frame_y] = box_frame(item.map(|item| item.action));
                c.blit(
                    res.tex("game/gui_itembox.rttex"),
                    Rect {
                        x: frame_x,
                        y: frame_y,
                        w: 40.,
                        h: 40.,
                    },
                    r(dx, 17. + bob, 78., 78.),
                    WHITE,
                    false,
                );
                let id = slot.map_or(0, |(id, _)| id);
                c.hits.push(Hit {
                    rect: r(dx, 17. + bob, 78., 78.),
                    // An empty own box (0) offers the selected item.
                    action: if mine { Action::RemoveOffer(id) } else { Action::TradePartnerBox(id) },
                });
                if let Some((id, qty)) = slot {
                    if let Some(db) = &self.items {
                        renderer.draw_item(c, db, id, r(dx + 8., 25. + bob, 62., 62.));
                    }
                    if qty > 1 {
                        let text = qty.to_string();
                        let (font, scale) = res.font(24. * s);
                        c.label(
                            res,
                            &text,
                            x + (dx + 70.) * s - font.text_width(&text, scale),
                            y0 + (62. + bob) * s,
                            24. * s,
                            WHITE,
                            true,
                        );
                    }
                }
                // 1405a43b7: every box of an accepting side, filled or not, gets cell (20, 1)
                // of item 18's sheet, 20 px times the scale of 2 above the box.
                if offer.accepted {
                    c.blit(
                        res.tex("game/tiles_page1.rttex"),
                        Rect { x: 640., y: 32., w: 32., h: 32. },
                        r(dx + 8., -15. + bob, 64., 64.),
                        WHITE,
                        false,
                    );
                }
            }
            c.clip = Some(panel);
            wrapped(
                c,
                res,
                if mine { &t.my_caption } else { &t.their_caption },
                x + 18. * s,
                y0 + 98. * s,
                340. * s,
                22. * s,
                tint(WHITE),
            );
            c.clip = None;
            let center = x + 184. * s;
            if !mine && crate::trade_motion::prices_shown(self.options.server_proto) {
                // 5.63 1407c29be: the `CheckPrice` button sends trade_check_price. The own side
                // has no button there; no 5.63 code creates `LockTrade`.
                c.button(
                    res, "Check Prices", center, y0 - 70. * s, 32. * s, 11. * s, true,
                    tint([80, 113, 127, 255]),
                    Action::TradeCheckPrice,
                );
            }
            let label = if mine { "Cancel" } else { "Accept" };
            let rect = r(114., 178., 140., 55.);
            c.nine_slice(
                res.tex("game/gui_box_upwhite.rttex"),
                rect,
                tint(if mine { [200, 0, 0, 255] } else { blue }),
                6. * s,
            );
            let (font, scale) = res.font(34. * s);
            let colour = tint(if mine { WHITE } else { t.accept_colour(self.clock) });
            c.text_with_shadow(
                font,
                label,
                center - font.text_width(label, scale) / 2.,
                y0 + 186. * s,
                scale,
                colour,
                Some(([0, 0, 0, (150 * u16::from(colour[3]) / 255) as u8], [scale, scale])),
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
        if fading.is_none() && let Some(text) = self.trade_banner() {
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
fn trade_boxes_take_the_item_type_frame() {
    assert_eq!(box_frame(None), [40., 80.]);
    assert_eq!(box_frame(Some(17)), [0., 0.]);
    assert_eq!(box_frame(Some(19)), [0., 40.]);
    assert_eq!(box_frame(Some(3)), [0., 80.]);
    assert_eq!(box_frame(Some(20)), [80., 80.]);
}

#[test]
fn trade_controls_follow_both_inventory_positions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.join("items.dat").is_file() {
        return;
    }
    let res = Resources::load(&root).unwrap();
    let mut session = Session::new("Test").unwrap();
    session.options.server_proto = 228;
    session.trade = Some(super::Trade {
        their_caption: "Waiting for Partner".into(),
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
        assert_eq!(actions, [370, 2, 0, 0]);
        assert_eq!(c.hits.iter().filter(|h| h.action == Action::TradePartnerBox(0)).count(), 4);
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
