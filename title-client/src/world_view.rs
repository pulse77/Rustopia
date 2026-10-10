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
    fn original_crack_atlas_changes_partial_damage_and_restores_clean_pixels() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut world, _, _) = crate::avatar::tests::scene();
        for tile in &mut world.tiles {
            tile.foreground = 0;
        }
        world.tiles[26].foreground = 2;
        let mut renderer = WorldRenderer::default();
        renderer
            .load(
                &world,
                &db,
                &root,
                Path::new("target/missing-crack-test-cache"),
            )
            .unwrap();
        let players = crate::avatar::Players::default();
        let inventory = crate::inventory::Inventory::default();
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_open = false;
        hud.console_open = false;
        let draw = |world: &World| {
            let mut canvas = Canvas::new(1024, 768);
            renderer.draw_with_hud(
                &mut canvas,
                &res,
                world,
                &db,
                &players,
                &inventory,
                &hud,
                &[],
            );
            canvas
        };
        let clean = draw(&world);
        world.tiles[26].damage.amount = 6;
        let first = draw(&world);
        world.tiles[26].damage.amount = 12;
        let second = draw(&world);
        assert_ne!(clean.pixels, first.pixels);
        assert_ne!(first.pixels, second.pixels);
        world.tiles[26]
            .damage
            .expire(std::time::Duration::from_millis(1));
        assert_eq!(clean.pixels, draw(&world).pixels);
        first
            .write_png(Path::new("target/dirt-crack-first.png"))
            .unwrap();
        second
            .write_png(Path::new("target/dirt-crack-second.png"))
            .unwrap();
    }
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
    #[test]
    fn mouse_target_uses_draw_camera_and_excludes_inventory_and_header() {
        let world = World {
            version: 1,
            flags: 0,
            name: b"TEST".to_vec(),
            width: 100,
            height: 60,
            tiles: vec![],
            objects: vec![],
            last_object_uid: 0,
            environment: None,
        };
        let db = ItemDatabase {
            version: 1,
            records: vec![],
        };
        let mut players = crate::avatar::Players::default();
        for zoom in [1., 2., 3.] {
            players.zoom = zoom;
            let viewport = [1024., 768.];
            let point =
                camera(&world, &db, &players, viewport).project([50. * 32. + 16., 30. * 32. + 16.]);
            assert_eq!(
                target(&world, &db, &players, viewport, point),
                Some([50, 30])
            );
            for excluded in [
                [512., 55.],
                [512., 626.],
                [-1., 300.],
                [1024., 300.],
                [f32::NAN, 300.],
            ] {
                assert_eq!(target(&world, &db, &players, viewport, excluded), None);
            }
        }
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

// Inventory panel placement is an explicit approximation: native slot geometry is unrecovered.
fn hud_scale(viewport: [f32; 2]) -> f32 {
    (viewport[1] / 768.).clamp(0.5, 1.5)
}
fn hud_edges(viewport: [f32; 2]) -> [f32; 2] {
    let scale = hud_scale(viewport);
    [viewport[1] - 142. * scale, 56. * scale]
}
pub fn camera(
    world: &World,
    db: &ItemDatabase,
    players: &crate::avatar::Players,
    viewport: [f32; 2],
) -> crate::avatar::Camera {
    let door = world.tiles.iter().position(|t| {
        db.records
            .get(t.foreground as usize)
            .is_some_and(|i| i.action == 2)
    });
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
    crate::avatar::Camera::follow(world, center, viewport, players.zoom, hud_edges(viewport))
}
pub fn target(
    world: &World,
    db: &ItemDatabase,
    players: &crate::avatar::Players,
    viewport: [f32; 2],
    screen: [f32; 2],
) -> Option<[i32; 2]> {
    let edges = hud_edges(viewport);
    if !screen.iter().all(|v| v.is_finite())
        || screen[0] < 0.
        || screen[0] >= viewport[0]
        || screen[1] < edges[1]
        || screen[1] >= edges[0]
    {
        return None;
    }
    let cam = camera(world, db, players, viewport);
    let tile = [
        ((screen[0] / cam.zoom + cam.origin[0]) / 32.).floor() as i32,
        ((screen[1] / cam.zoom + cam.origin[1]) / 32.).floor() as i32,
    ];
    (tile[0] >= 0 && tile[1] >= 0 && tile[0] < world.width as i32 && tile[1] < world.height as i32)
        .then_some(tile)
}

fn inventory_geometry(viewport: [f32; 2]) -> (usize, f32, f32) {
    let scale = hud_scale(viewport);
    let cell = 48. * scale;
    let columns = ((viewport[0] - 32. * scale) / cell).floor().max(1.) as usize;
    (columns, cell, scale)
}
impl WorldRenderer {
    pub fn camera(
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        viewport: [f32; 2],
    ) -> crate::avatar::Camera {
        camera(world, db, players, viewport)
    }
    pub fn target(
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        viewport: [f32; 2],
        screen: [f32; 2],
    ) -> Option<[i32; 2]> {
        target(world, db, players, viewport, screen)
    }
    fn load_item(
        &mut self,
        id: u16,
        db: &ItemDatabase,
        root: &Path,
        cache: &Path,
    ) -> Result<(), String> {
        let item = db
            .records
            .get(id as usize)
            .ok_or_else(|| format!("invalid rendered item {id}"))?;
        if item.texture.is_empty() {
            return Ok(());
        }
        let name =
            std::str::from_utf8(&item.texture).map_err(|_| "item texture path is not UTF-8")?;
        let path = format!("game/{name}");
        crate::media::validate_relative(&path)?;
        if self.textures.contains_key(&path) {
            return Ok(());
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
            assets::load_texture(&file).map_err(|e| format!("item texture {name}: {e}"))?,
        );
        Ok(())
    }
    pub fn load_inventory(
        &mut self,
        inventory: &crate::inventory::Inventory,
        db: &ItemDatabase,
        root: &Path,
        cache: &Path,
    ) -> Result<(), String> {
        if !inventory.ready {
            return Ok(());
        }
        for id in inventory.stacks.keys().copied() {
            self.load_item(id, db, root, cache)?;
        }
        Ok(())
    }
    pub fn load(
        &mut self,
        world: &World,
        db: &ItemDatabase,
        root: &Path,
        cache: &Path,
    ) -> Result<(), String> {
        // Original base character layers. Exact native atlas/limb choreography is still partial.
        for (name, minimum) in crate::avatar_render::BASE_ASSETS {
            if self.textures.contains_key(name) {
                continue;
            }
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
            if texture.width < minimum[0] || texture.height < minimum[1] {
                return Err(format!("unsupported base avatar atlas dimensions: {name}"));
            }
            self.textures.insert(name.into(), texture);
        }
        if db.records.get(250).is_some_and(|i| !i.texture.is_empty()) {
            self.load_item(250, db, root, cache)?;
        }
        for tile in &world.tiles {
            for id in [tile.background, tile.foreground] {
                if id != 0 {
                    self.load_item(id, db, root, cache)?;
                }
            }
        }
        for object in &world.objects {
            self.load_item(object.item, db, root, cache)?;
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
        inventory: &crate::inventory::Inventory,
        inventory_page: usize,
    ) {
        c.fill([96, 215, 242, 255]);
        let w = c.width as f32;
        let h = c.height as f32;
        let scale = players.zoom;
        let size = 32. * scale;
        let camera = Self::camera(world, db, players, [w, h]);
        for background in [true, false] {
            if !background {
                // Native world pass1402a8484 draws manager shadow slot+8 before foreground tiles.
                for player in players.actors.values().filter(|p| !p.invisible || p.local) {
                    crate::avatar_render::draw_pass(c, &self.textures, &camera, player, db, true);
                }
            }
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
        // Object positions and item IDs come from the map; native bobbing/order remain unrecovered.
        for object in &world.objects {
            let [x, y] = camera.project([object.x, object.y]);
            self.draw_item(
                c,
                db,
                object.item,
                Rect {
                    x,
                    y,
                    w: size * 0.5,
                    h: size * 0.5,
                },
            );
            if object.amount > 1 {
                c.label(
                    res,
                    &object.amount.to_string(),
                    x,
                    y,
                    10. * scale,
                    WHITE,
                    true,
                );
            }
        }
        for player in players.actors.values() {
            if player.invisible && !player.local {
                continue;
            }
            crate::avatar_render::draw_pass(c, &self.textures, &camera, player, db, false);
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
        self.draw_inventory(c, res, db, inventory, inventory_page);
        c.label(
            res,
            "A/D: move  W/Up/Space: jump  Hold left mouse: punch/place  Click inventory: select",
            12.,
            h - 14.,
            12.,
            WHITE,
            true,
        );
    }

    fn draw_item(&self, c: &mut Canvas, db: &ItemDatabase, id: u16, rect: Rect) {
        let Some(item) = db.records.get(id as usize) else {
            return;
        };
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
                rect,
                WHITE,
                false,
            );
        }
    }

    fn draw_inventory(
        &self,
        c: &mut Canvas,
        res: &Resources,
        db: &ItemDatabase,
        inventory: &crate::inventory::Inventory,
        page: usize,
    ) {
        let viewport = [c.width as f32, c.height as f32];
        let (columns, cell, scale) = inventory_geometry(viewport);
        let top = hud_edges(viewport)[0];
        c.rect(
            Rect {
                x: 0.,
                y: top,
                w: viewport[0],
                h: viewport[1] - top,
            },
            [20, 65, 82, 240],
        );
        let ids: Vec<u16> = [18, 32]
            .into_iter()
            .filter(|id| inventory.ready && inventory.quantity(*id) > 0)
            .chain(
                inventory
                    .stacks
                    .iter()
                    .filter(|(id, stack)| {
                        inventory.ready && **id != 18 && **id != 32 && stack.amount > 0
                    })
                    .map(|(id, _)| *id),
            )
            .collect();
        let per_page = columns * 2;
        let pages = ids.len().div_ceil(per_page).max(1);
        let page = page.min(pages - 1);
        let item_name = |id: u16| {
            db.records
                .get(id as usize)
                .filter(|i| !i.name.is_empty())
                .map(|i| String::from_utf8_lossy(&i.name).into_owned())
                .unwrap_or_else(|| match id {
                    18 => "Fist".into(),
                    32 => "Wrench".into(),
                    _ => "Unknown item".into(),
                })
        };
        let selected_name = item_name(inventory.selected);
        let status = if inventory.ready {
            format!(
                "{}  x{}   Slots {}/{}   Page {}/{}",
                selected_name,
                inventory.quantity(inventory.selected),
                inventory.stacks.len(),
                inventory.capacity,
                page + 1,
                pages
            )
        } else {
            "Waiting for inventory...".into()
        };
        c.clip = Some(Rect {
            x: 12. * scale,
            y: top,
            w: (viewport[0] - 210. * scale).max(0.),
            h: 30. * scale,
        });
        c.label(
            res,
            &status,
            12. * scale,
            top + 6. * scale,
            16. * scale,
            WHITE,
            true,
        );
        c.clip = None;
        for (index, id) in ids.iter().skip(page * per_page).take(per_page).enumerate() {
            let rect = Rect {
                x: 12. * scale + (index % columns) as f32 * cell,
                y: top + 32. * scale + (index / columns) as f32 * cell,
                w: cell - 4. * scale,
                h: cell - 4. * scale,
            };
            c.nine_slice(
                res.tex("game/gui_box_upwhite.rttex"),
                rect,
                if *id == inventory.selected {
                    [230, 205, 90, 255]
                } else {
                    [100, 150, 170, 255]
                },
                4. * scale,
            );
            self.draw_item(
                c,
                db,
                *id,
                Rect {
                    x: rect.x + 6. * scale,
                    y: rect.y + 4. * scale,
                    w: 28. * scale,
                    h: 28. * scale,
                },
            );
            let label = match *id {
                18 | 32 => item_name(*id),
                _ => inventory.quantity(*id).to_string(),
            };
            c.label(
                res,
                &label,
                rect.x + 3. * scale,
                rect.y + 29. * scale,
                11. * scale,
                WHITE,
                true,
            );
            c.hits.push(Hit {
                rect,
                action: Action::SelectItem(*id),
            });
        }
        if page > 0 {
            c.button(
                res,
                "Prev",
                viewport[0] - 184. * scale,
                top + 2. * scale,
                16. * scale,
                4. * scale,
                false,
                [100, 150, 170, 255],
                Action::InventoryPage(-1),
            );
        }
        if page + 1 < pages {
            c.button(
                res,
                "Next",
                viewport[0] - 92. * scale,
                top + 2. * scale,
                16. * scale,
                4. * scale,
                false,
                [100, 150, 170, 255],
                Action::InventoryPage(1),
            );
        }
    }
}
