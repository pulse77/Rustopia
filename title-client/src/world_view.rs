//! World selector and initial map presentation. Protocol provenance is recorded in docs.
use crate::{
    assets::{self, TextureData},
    items::ItemDatabase,
    render::{Action, Canvas, Hit, Rect, Resources, View, WHITE},
    world::World,
};
use std::{collections::HashMap, path::Path};

#[derive(Default)]
pub struct Selector {
    pub name: String,
    pub buttons: Vec<MenuButton>,
    pub hint: String,
    pub log: Vec<String>,
    pub waiting: bool,
    pub create: bool,
}
pub struct MenuButton {
    pub label: String,
    pub target: String,
    pub color: [u8; 4],
}
impl Selector {
    pub fn apply(&mut self, payload: &[u8]) {
        self.buttons.clear();
        for line in String::from_utf8_lossy(payload).lines().take(256) {
            let f = line.split('|').collect::<Vec<_>>();
            match f.as_slice() {
                ["default", name, ..] if crate::network::session_world_name(name).is_ok() => {
                    self.name = (*name).into()
                }
                ["add_floater", name, _, _, color, ..] => self.buttons.push(MenuButton {
                    label: (*name).into(),
                    target: (*name).into(),
                    color: menu_color(color),
                }),
                ["add_button", label, target, _, color, ..] => self.buttons.push(MenuButton {
                    label: label.replace("<CR>", " "),
                    target: (*target).into(),
                    color: menu_color(color),
                }),
                _ => {}
            }
        }
        if self.name.is_empty() {
            self.name = "START".into();
        }
        self.waiting = false;
        self.create = false;
        self.hint = if self.name.eq_ignore_ascii_case("START") {
            "Enter a world name to join friends or create your own!".into()
        } else {
            "Checking.....".into()
        };
    }
}
fn menu_color(s: &str) -> [u8; 4] {
    let color = if let Some(hex) = s.strip_prefix("0x") {
        u32::from_str_radix(hex, 16)
    } else {
        s.parse::<u32>()
    };
    color.unwrap_or(0xb24dc5ff).to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_records_preserve_case_label_target_and_replace_previous_buttons() {
        let mut menu = Selector::default();
        menu.apply(b"default|TESTs\nadd_floater|TESTs|0|0.5|3529161471\nadd_button|Top Worlds|MENU_TOP|0.5|0xff00ffff\n");
        assert_eq!(menu.name, "TESTs");
        assert_eq!(menu.buttons.len(), 2);
        assert_eq!(menu.buttons[1].label, "Top Worlds");
        assert_eq!(menu.buttons[1].target, "MENU_TOP");
        assert_eq!(menu.buttons[0].color, [210, 90, 186, 255]);
        menu.apply(b"default|OTHER\n");
        assert!(menu.buttons.is_empty());
        assert_eq!(menu.name, "OTHER");
    }
}

pub fn selector(c: &mut Canvas, res: &Resources, v: &View) {
    let w = c.width as f32;
    let h = c.height as f32;
    let sx = w / 1024.;
    let sy = h / 768.;
    // The original generic menu artwork is also the world selector background.
    c.rect(Rect { x: 0., y: 0., w, h }, [0, 35, 48, 150]);
    let panel = Rect {
        x: 4. * sx,
        y: 4. * sy,
        w: w * 0.90,
        h: 112. * sy,
    };
    c.nine_slice(
        res.tex("game/gui_box_upwhite.rttex"),
        panel,
        [126, 175, 191, 255],
        6. * sx,
    );
    c.rect(
        Rect {
            x: panel.x + 4. * sx,
            y: panel.y + 4. * sy,
            w: panel.w - 8. * sx,
            h: panel.h - 8. * sy,
        },
        [30, 98, 124, 255],
    );
    let lines = v.selector.log.iter().rev().take(4).collect::<Vec<_>>();
    c.clip = Some(panel);
    for (i, line) in lines.iter().rev().enumerate() {
        c.label(
            res,
            line,
            10. * sx,
            (9. + 25. * i as f32) * sy,
            22. * sy,
            WHITE,
            false,
        );
    }
    c.clip = None;
    let hint = if v.selector.hint.is_empty() {
        "Enter a world name to check it."
    } else {
        &v.selector.hint
    };
    c.label(res, hint, 264. * sx, 153. * sy, 25. * sy, WHITE, false);
    c.label(
        res,
        "World Name:",
        45. * sx,
        195. * sy,
        38. * sy,
        WHITE,
        false,
    );
    let field = Rect {
        x: 254. * sx,
        y: 181. * sy,
        w: 630. * sx,
        h: 60. * sy,
    };
    c.nine_slice(
        res.tex("game/gui_box_upwhite.rttex"),
        field,
        [88, 118, 132, 255],
        6. * sx,
    );
    c.clip = Some(Rect {
        x: field.x + 10. * sx,
        y: field.y + 4. * sy,
        w: field.w - 20. * sx,
        h: field.h - 8. * sy,
    });
    if v.focused == Some(5) && v.selected {
        c.rect(
            Rect {
                x: field.x + 10. * sx,
                y: field.y + 10. * sy,
                w: field.w - 20. * sx,
                h: 36. * sy,
            },
            [45, 123, 175, 200],
        );
    }
    c.label(
        res,
        &v.selector.name,
        field.x + 10. * sx,
        field.y + 10. * sy,
        38. * sy,
        WHITE,
        false,
    );
    c.clip = None;
    if !v.selector.waiting {
        c.hits.push(Hit {
            rect: field,
            action: Action::Field(5),
        });
    }
    for (i, button) in v.selector.buttons.iter().take(8).enumerate() {
        c.button(
            res,
            &button.label,
            (26. + i as f32 * 116.) * sx,
            274. * sy,
            25. * sy,
            10. * sx,
            false,
            button.color,
            Action::RecentWorld(i),
        );
    }
    c.button(
        res,
        "Back",
        100. * sx,
        630. * sy,
        h / 9.,
        22. * sx,
        false,
        [88, 118, 132, 255],
        Action::Page(crate::render::Page::Online),
    );
    if !v.selector.waiting {
        c.button(
            res,
            if v.selector.create {
                "Create World"
            } else {
                "Enter World"
            },
            (if v.selector.create { 531. } else { 600. }) * sx,
            630. * sy,
            h / 9.,
            22. * sx,
            false,
            [88, 118, 132, 255],
            Action::EnterWorld,
        );
    } else {
        c.label(
            res,
            "Entering world...",
            580. * sx,
            660. * sy,
            40. * sy,
            WHITE,
            true,
        );
    }
}

#[derive(Default)]
pub struct WorldRenderer {
    textures: HashMap<String, TextureData>,
}
impl WorldRenderer {
    pub fn load(
        &mut self,
        world: &World,
        db: &ItemDatabase,
        root: &Path,
        cache: &Path,
    ) -> Result<(), String> {
        // Original base character layers. Exact native atlas/limb choreography is still partial.
        for name in ["game/player_head.rttex", "game/player_face.rttex"] {
            let overlay = if cache.exists() {
                Some(crate::media::safe_cache_path(cache, name)?)
            } else {
                None
            };
            let file = match overlay.filter(|p| p.is_file()) {
                Some(p) => p,
                None => crate::media::safe_cache_path(root, name)?,
            };
            let texture = assets::load_texture(file)?;
            let minimum = if name.ends_with("player_head.rttex") {
                [128, 64]
            } else {
                [32, 32]
            };
            if texture.width < minimum[0] || texture.height < minimum[1] {
                return Err(format!("unsupported base avatar atlas dimensions: {name}"));
            }
            self.textures.insert(name.into(), texture);
        }
        for tile in &world.tiles {
            for id in [tile.background, tile.foreground] {
                if id == 0 {
                    continue;
                }
                let item = &db.records[id as usize];
                if item.texture.is_empty() {
                    continue;
                }
                let name = std::str::from_utf8(&item.texture)
                    .map_err(|_| "tile texture path is not UTF-8")?;
                let path = format!("game/{name}");
                crate::media::validate_relative(&path)?;
                if self.textures.contains_key(&path) {
                    continue;
                }
                let overlay = if cache.exists() {
                    Some(crate::media::safe_cache_path(cache, &path)?)
                } else {
                    None
                };
                let file = match overlay.filter(|p| p.is_file()) {
                    Some(p) => p,
                    None => crate::media::safe_cache_path(root, &path)?,
                };
                self.textures.insert(
                    path,
                    assets::load_texture(&file)
                        .map_err(|e| format!("world texture {name}: {e}"))?,
                );
            }
        }
        Ok(())
    }
    pub fn draw(
        &self,
        c: &mut Canvas,
        res: &Resources,
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
    ) {
        c.fill([96, 215, 242, 255]);
        let w = c.width as f32;
        let h = c.height as f32;
        let scale = players.zoom;
        let size = 32. * scale;
        let door = world
            .tiles
            .iter()
            .position(|t| db.records[t.foreground as usize].action == 2);
        let center = players
            .local()
            .map(|p| {
                [
                    p.position[0] + p.size[0] * 0.5,
                    p.position[1] + p.size[1] * 0.5,
                ]
            })
            .unwrap_or_else(|| {
                door.map(|i| {
                    [
                        (i as u32 % world.width) as f32 * 32.,
                        (i as u32 / world.width) as f32 * 32.,
                    ]
                })
                .unwrap_or([world.width as f32 * 16., world.height as f32 * 16.])
            });
        // Current HUD has no console/inventory panels; its boundaries are bottom and zero.
        let camera = crate::avatar::Camera::follow(world, center, [w, h], scale, [h, 0.]);
        for background in [true, false] {
            for (i, tile) in world.tiles.iter().enumerate() {
                let id = if background {
                    tile.background
                } else {
                    tile.foreground
                };
                if id == 0 {
                    continue;
                }
                let [x, y] = camera.project([
                    (i as u32 % world.width) as f32 * 32.,
                    (i as u32 / world.width) as f32 * 32.,
                ]);
                if x + size < 0. || y + size < 0. || x > w || y > h {
                    continue;
                }
                let item = &db.records[id as usize];
                let path = format!("game/{}", String::from_utf8_lossy(&item.texture));
                if let Some(texture) = self.textures.get(&path) {
                    c.blit(
                        texture,
                        Rect {
                            x: item.texture_x as f32 * 32.,
                            y: item.texture_y as f32 * 32.,
                            w: 32.,
                            h: 32.,
                        },
                        Rect {
                            x,
                            y,
                            w: size,
                            h: size,
                        },
                        if background {
                            [180, 180, 180, 255]
                        } else {
                            WHITE
                        },
                        false,
                    );
                }
            }
        }
        for player in players.actors.values() {
            if player.invisible && !player.local {
                continue;
            }
            let frame = if player.animation == 1 {
                (player.walk_phase * 2.) as u32 % 4
            } else if player.animation == 2 {
                1
            } else {
                0
            };
            let row = if player.animation == 1 { 1. } else { 0. };
            // Anchor the inspected artwork's opaque feet, not the transparent cell padding.
            // Native limb/atlas anchors remain a separately documented rendering gap.
            let bottom = self
                .textures
                .get("game/player_head.rttex")
                .map(|t| {
                    (0..32u32)
                        .rev()
                        .find(|y| {
                            (0..32u32).any(|x| {
                                let i = ((t.height - 1 - (row as u32 * 32 + *y)) * t.width
                                    + frame * 32
                                    + x) as usize
                                    * 4
                                    + 3;
                                t.rgba[i] != 0
                            })
                        })
                        .map_or(32., |y| y as f32 + 1.)
                })
                .unwrap_or(32.);
            let [x, y] = camera.project([
                player.position[0] + player.size[0] * 0.5 - 16.,
                player.position[1] + player.size[1] - bottom,
            ]);
            let dst = Rect {
                x,
                y,
                w: 32. * scale,
                h: 32. * scale,
            };
            if let Some(t) = self.textures.get("game/player_head.rttex") {
                c.blit_oriented(
                    t,
                    Rect {
                        x: frame as f32 * 32.,
                        y: row * 32.,
                        w: 32.,
                        h: 32.,
                    },
                    dst,
                    WHITE,
                    false,
                    player.facing_left,
                );
            }
            if let Some(t) = self.textures.get("game/player_face.rttex") {
                c.blit_oriented(
                    t,
                    Rect {
                        x: 0.,
                        y: 0.,
                        w: 32.,
                        h: 32.,
                    },
                    dst,
                    WHITE,
                    false,
                    player.facing_left,
                );
            }
            let label = camera.project([
                player.position[0] + player.size[0] * 0.5,
                player.position[1] - 12.,
            ]);
            let label_width = res
                .normal
                .text_width(&player.name, 12. * scale / res.normal.line_height as f32);
            c.label(
                res,
                &player.name,
                label[0] - label_width * 0.5,
                label[1],
                12. * scale,
                WHITE,
                true,
            );
        }
        c.label(
            res,
            &String::from_utf8_lossy(&world.name),
            16.,
            16.,
            24. * scale,
            WHITE,
            true,
        );
        c.button(
            res,
            "Back",
            w - 100. * scale,
            20. * scale,
            24. * scale,
            8. * scale,
            false,
            [145, 185, 200, 255],
            Action::LeaveWorld,
        );
        c.label(
            res,
            "A/D or arrows: move   W/Up/Space: jump   Wheel: zoom",
            16.,
            h - 24.,
            16.,
            WHITE,
            true,
        );
    }
}
