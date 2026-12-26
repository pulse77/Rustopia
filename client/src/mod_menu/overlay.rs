//! Drawing over the world: inspector, collision, hazards, players, items, permissions,
//! grid, routes, corrections, search results and the minimap.
use super::settings::{Flag, ModSettings};
use super::ui::{ACCENT, BAD, DIM, ON, TEXT, WARN};
use crate::avatar::{Camera, Danger, Players};
use crate::items::ItemDatabase;
use crate::render::{Canvas, Rect, Resources};
use crate::world::{TileExtra, World};
use std::time::Duration;

const SMALL: f32 = 13.;

/// Everything the overlays may draw besides the world itself.
pub struct Marks<'a> {
    pub route: &'a [[f32; 2]],
    /// Where the avatar will be after each update of its walk.
    pub walk: &'a [[f32; 2]],
    pub target: Option<[i32; 2]>,
    pub corrections: &'a [crate::network::diagnostics::Correction],
    pub found: &'a [[i32; 2]],
    pub area: Option<[i32; 4]>,
    pub ghost: Option<([f32; 2], f32)>,
    pub waypoints: &'a [super::settings::Waypoint],
    /// The drops a click would grab.
    pub grab: Option<super::grab::Hover>,
    /// The door a click would hop to, or the place for a new one.
    pub hop: Option<super::hop::Hover>,
}

pub fn line(c: &mut Canvas, a: [f32; 2], b: [f32; 2], color: [u8; 4], width: f32) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let steps = d[0].abs().max(d[1].abs()).ceil().clamp(1., 4096.) as usize;
    for i in 0..=steps {
        let f = i as f32 / steps as f32;
        c.rect(
            Rect { x: a[0] + d[0] * f - width * 0.5, y: a[1] + d[1] * f - width * 0.5, w: width, h: width },
            color,
        );
    }
}

fn label(c: &mut Canvas, res: &Resources, text: &str, at: [f32; 2], color: [u8; 4]) {
    c.label(res, text, at[0], at[1], SMALL, color, true);
}

pub(super) fn tile_rect(camera: &Camera, x: i32, y: i32) -> Rect {
    let a = camera.project([x as f32 * 32., y as f32 * 32.]);
    let b = camera.project([x as f32 * 32. + 32., y as f32 * 32. + 32.]);
    Rect { x: a[0], y: a[1], w: b[0] - a[0], h: b[1] - a[1] }
}

fn visible_tiles(world: &World, camera: &Camera, size: [f32; 2]) -> (i32, i32, i32, i32) {
    let x0 = ((camera.origin[0] / 32.).floor() as i32).max(0);
    let y0 = ((camera.origin[1] / 32.).floor() as i32).max(0);
    let x1 = (((camera.origin[0] + size[0] / camera.zoom) / 32.).ceil() as i32).min(world.width as i32);
    let y1 = (((camera.origin[1] + size[1] / camera.zoom) / 32.).ceil() as i32).min(world.height as i32);
    (x0, y0, x1, y1)
}

/// A pulsing border around the drops a click would grab, in the colour of what would happen.
fn grab(
    c: &mut Canvas,
    res: &Resources,
    world: &World,
    items: &ItemDatabase,
    camera: &Camera,
    now: Duration,
    hover: super::grab::Hover,
) {
    use super::grab::Outlook;
    let (color, note) = match hover.outlook {
        Outlook::Planning => (TEXT, "planning..."),
        Outlook::Returns => (ON, "click to grab"),
        Outlook::Stays => (WARN, "click to grab, no way back"),
        Outlook::NoRoute => (BAD, "no route"),
        Outlook::Refused => (BAD, "cannot pick up"),
    };
    let pulse = (now.as_secs_f32() * 6.).sin() * 0.5 + 0.5;
    let mut below: Option<[f32; 2]> = None;
    let mut names = Vec::new();
    for object in world.objects.iter().filter(|o| o.picked_at.is_none() && o.tile() == hover.tile) {
        let a = camera.project([object.x, object.y]);
        let b = camera.project([object.x + 16., object.y + 16.]);
        for (gap, alpha) in [(2., 255.), (4. + pulse * 2., 150.), (6. + pulse * 4., 70.)] {
            let r = Rect { x: a[0] - gap, y: a[1] - gap, w: b[0] - a[0] + gap * 2., h: b[1] - a[1] + gap * 2. };
            c.outline(r, [color[0], color[1], color[2], alpha as u8], 2.);
        }
        names.push(format!("{} x{}", item_name(items, object.item), object.amount));
        let at = below.get_or_insert([a[0], b[1]]);
        *at = [at[0].min(a[0]), at[1].max(b[1])];
    }
    if let Some([x, y]) = below {
        names.push(note.into());
        for (i, text) in names.iter().enumerate() {
            label(c, res, text, [x, y + 12. + i as f32 * 14.], color);
        }
    }
}

/// A pulsing border around the door a click would hop to, or the tile it would place one in.
fn hop(c: &mut Canvas, res: &Resources, items: &ItemDatabase, camera: &Camera, now: Duration, hover: super::hop::Hover) {
    use super::hop::Outlook;
    let (color, note) = match hover.outlook {
        Outlook::Hop => (ON, "click to hop".into()),
        Outlook::Place(door) => (ACCENT, format!("click to place {} and hop", item_name(items, door))),
        Outlook::Refused(reason) => (BAD, reason.into()),
    };
    let r = tile_rect(camera, hover.tile[0], hover.tile[1]);
    let pulse = (now.as_secs_f32() * 6.).sin() * 0.5 + 0.5;
    for (gap, alpha) in [(0., 255.), (2. + pulse * 2., 150.), (4. + pulse * 4., 70.)] {
        let r = Rect { x: r.x - gap, y: r.y - gap, w: r.w + gap * 2., h: r.h + gap * 2. };
        c.outline(r, [color[0], color[1], color[2], alpha as u8], 2.);
    }
    label(c, res, &note, [r.x, r.y + r.h + 12.], color);
}

pub fn item_name(items: &ItemDatabase, id: u16) -> String {
    items.records.get(id as usize).map_or_else(|| format!("#{id}"), |i| String::from_utf8_lossy(&i.name).into_owned())
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    c: &mut Canvas,
    res: &Resources,
    settings: &ModSettings,
    world: &World,
    items: &ItemDatabase,
    players: &Players,
    camera: Camera,
    now: Duration,
    cursor: Option<[f32; 2]>,
    marks: &Marks,
) {
    let size = [c.width as f32, c.height as f32];
    let (x0, y0, x1, y1) = visible_tiles(world, &camera, size);
    let w = world.width as i32;
    let user = players.local().and_then(|p| p.user_id);
    let tiles_big = camera.zoom * 32. >= 24.;
    if settings.on(Flag::Grid) {
        for x in x0..=x1 {
            let a = camera.project([x as f32 * 32., y0 as f32 * 32.]);
            c.rect(Rect { x: a[0], y: 0., w: 1., h: size[1] }, [255, 255, 255, if x % 10 == 0 { 70 } else { 25 }]);
        }
        for y in y0..=y1 {
            let a = camera.project([x0 as f32 * 32., y as f32 * 32.]);
            c.rect(Rect { x: 0., y: a[1], w: size[0], h: 1. }, [255, 255, 255, if y % 10 == 0 { 70 } else { 25 }]);
        }
        for y in (y0..y1).filter(|y| y % 10 == 0) {
            for x in (x0..x1).filter(|x| x % 10 == 0) {
                let r = tile_rect(&camera, x, y);
                label(c, res, &format!("{x},{y}"), [r.x + 2., r.y + 2.], DIM);
            }
        }
    }
    for y in y0..y1 {
        for x in x0..x1 {
            let index = (y * w + x) as usize;
            let tile = &world.tiles[index];
            let r = tile_rect(&camera, x, y);
            if settings.on(Flag::CollisionView) && tile.foreground != 0 {
                let kind = items.records.get(tile.foreground as usize).map_or(0, |i| i.collision_type);
                let color = match kind {
                    0 => None,
                    1 => Some([220, 220, 220, 160]),
                    2 => Some([80, 220, 255, 200]),
                    5 => Some([255, 120, 255, 200]),
                    7 => Some([120, 255, 160, 200]),
                    _ => Some([255, 220, 80, 200]),
                };
                if let Some(color) = color {
                    if kind == 2 {
                        c.rect(Rect { h: 2., ..r }, color);
                    } else {
                        c.outline(r, color, 1.);
                    }
                    if tiles_big && kind != 1 {
                        label(c, res, &kind.to_string(), [r.x + 2., r.y + r.h - 15.], color);
                    }
                }
            }
            if settings.on(Flag::HazardView) {
                match crate::avatar::tile_danger(world, items, index) {
                    Danger::Lethal => c.rect(r, [255, 30, 30, 90]),
                    Danger::Hurt => c.rect(r, [255, 140, 0, 80]),
                    Danger::Bounce => c.rect(r, [60, 140, 255, 70]),
                    Danger::None => {}
                }
                let remaining = crate::hazards::remaining_ms(tile, now);
                if remaining > 0 && tiles_big {
                    label(c, res, &format!("{remaining}"), [r.x + 2., r.y + 2.], WARN);
                }
            }
            if settings.on(Flag::EditRights)
                && (tile.foreground != 0 || tile.background != 0)
                && !world.can_edit(index, user).unwrap_or(true)
            {
                c.rect(r, [200, 0, 60, 45]);
            }
        }
    }
    if settings.on(Flag::CollisionView) {
        for p in players.actors.values() {
            let a = camera.project(p.position);
            let b = camera.project([p.position[0] + p.size[0], p.position[1] + p.size[1]]);
            c.outline(Rect { x: a[0], y: a[1], w: b[0] - a[0], h: b[1] - a[1] }, if p.local { ON } else { WARN }, 1.);
        }
    }
    for t in marks.found {
        c.outline(tile_rect(&camera, t[0], t[1]), [255, 235, 60, 255], 2.);
    }
    if let Some([ax, ay, bx, by]) = marks.area {
        let a = tile_rect(&camera, ax.min(bx), ay.min(by));
        let b = tile_rect(&camera, ax.max(bx), ay.max(by));
        c.outline(Rect { x: a.x, y: a.y, w: b.x + b.w - a.x, h: b.y + b.h - a.y }, [90, 255, 140, 230], 2.);
    }
    if settings.on(Flag::PathView) {
        let mut previous = players.local().map(|p| [p.position[0] + p.size[0] * 0.5, p.position[1] + p.size[1] * 0.5]);
        let half = players.local().map_or([10., 15.], |p| [p.size[0] * 0.5, p.size[1] * 0.5]);
        for point in marks.route {
            let centre = [point[0] + half[0], point[1] + half[1]];
            if let Some(prev) = previous {
                line(c, camera.project(prev), camera.project(centre), [90, 200, 255, 220], 2.);
            }
            let s = camera.project(centre);
            c.rect(Rect { x: s[0] - 3., y: s[1] - 3., w: 6., h: 6. }, ACCENT);
            previous = Some(centre);
        }
        let [width, height] = [c.width as f32, c.height as f32];
        let mut last: Option<[f32; 2]> = None;
        for at in marks.walk.iter().step_by(4).chain(marks.walk.last()) {
            let s = camera.project([at[0] + half[0], at[1] + half[1]]);
            if let Some(from) = last {
                let seen = |i: usize, end: f32| from[i].max(s[i]) >= 0. && from[i].min(s[i]) <= end;
                if seen(0, width) && seen(1, height) {
                    line(c, from, s, ON, 2.);
                }
            }
            last = Some(s);
        }
        if let Some(t) = marks.target {
            c.outline(tile_rect(&camera, t[0], t[1]), [90, 200, 255, 255], 2.);
        }
    }
    for wp in marks.waypoints {
        let s = camera.project(wp.position);
        c.rect(Rect { x: s[0] - 4., y: s[1] - 4., w: 8., h: 8. }, [255, 220, 60, 230]);
        label(c, res, &wp.name, [s[0] + 6., s[1] - 8.], [255, 220, 60, 255]);
    }
    if settings.on(Flag::DesyncView) {
        for correction in marks.corrections.iter().filter(|k| now.saturating_sub(k.at) < Duration::from_secs(15)) {
            let a = camera.project(correction.from);
            let b = camera.project(correction.to);
            line(c, a, b, [255, 70, 70, 230], 2.);
            c.outline(Rect { x: b[0] - 5., y: b[1] - 5., w: 10., h: 10. }, BAD, 2.);
            label(c, res, &format!("{:.0}px", correction.distance()), [b[0] + 7., b[1] - 7.], BAD);
        }
    }
    if let Some((ghost, diff)) = marks.ghost {
        let size = players.local().map_or([20., 30.], |p| p.size);
        let a = camera.project(ghost);
        let b = camera.project([ghost[0] + size[0], ghost[1] + size[1]]);
        c.outline(Rect { x: a[0], y: a[1], w: b[0] - a[0], h: b[1] - a[1] }, [0, 255, 255, 255], 2.);
        label(c, res, &format!("native  d={diff:.2}px"), [a[0], a[1] - 16.], [0, 255, 255, 255]);
    }
    if settings.on(Flag::ItemInfo) {
        for object in &world.objects {
            let a = camera.project([object.x, object.y]);
            let b = camera.project([object.x + 16., object.y + 16.]);
            c.outline(Rect { x: a[0], y: a[1], w: b[0] - a[0], h: b[1] - a[1] }, [255, 200, 90, 220], 1.);
            label(
                c,
                res,
                &format!("{} x{} #{}", item_name(items, object.item), object.amount, object.uid),
                [a[0], b[1] + 1.],
                [255, 210, 120, 255],
            );
        }
    }
    if let Some(hover) = marks.grab {
        grab(c, res, world, items, &camera, now, hover);
    }
    if let Some(hover) = marks.hop {
        hop(c, res, items, &camera, now, hover);
    }
    if settings.on(Flag::PlayerInfo) {
        for p in players.actors.values() {
            let top = camera.project([p.position[0], p.position[1] + p.size[1]]);
            let color = if p.local { ON } else if p.invisible { [255, 90, 255, 255] } else { TEXT };
            if p.invisible {
                let a = camera.project(p.position);
                let b = camera.project([p.position[0] + p.size[0], p.position[1] + p.size[1]]);
                c.outline(Rect { x: a[0], y: a[1], w: b[0] - a[0], h: b[1] - a[1] }, color, 2.);
            }
            let lines = [
                format!("{} net {} user {}", p.name, p.net_id, p.user_id.map_or("-".into(), |u| u.to_string())),
                format!(
                    "tile {},{}  pos {:.0},{:.0}  v {:.0},{:.0}{}",
                    ((p.position[0] + p.size[0] * 0.5) / 32.).floor(),
                    ((p.position[1] + p.size[1] * 0.5) / 32.).floor(),
                    p.position[0],
                    p.position[1],
                    p.velocity[0],
                    p.velocity[1],
                    if p.invisible { "  invisible" } else { "" }
                ),
            ];
            for (i, text) in lines.iter().enumerate() {
                label(c, res, text, [top[0], top[1] + 2. + i as f32 * 14.], color);
            }
        }
    }
    if settings.on(Flag::Inspector)
        && let Some(cursor) = cursor
    {
        let point = [cursor[0] / camera.zoom + camera.origin[0], cursor[1] / camera.zoom + camera.origin[1]];
        let t = [(point[0] / 32.).floor() as i32, (point[1] / 32.).floor() as i32];
        if t[0] >= 0 && t[1] >= 0 && t[0] < w && t[1] < world.height as i32 {
            c.outline(tile_rect(&camera, t[0], t[1]), [255, 255, 255, 230], 2.);
            let lines = inspect(world, items, t, now, user);
            tooltip(c, res, &lines, [cursor[0] + 18., cursor[1] + 12.]);
        }
    }
    if settings.on(Flag::Minimap) {
        minimap(c, res, world, items, players, &camera, marks);
    }
}

/// Text describing one tile for the inspector.
pub fn inspect(world: &World, items: &ItemDatabase, t: [i32; 2], now: Duration, user: Option<i32>) -> Vec<String> {
    let index = (t[1] * world.width as i32 + t[0]) as usize;
    let tile = &world.tiles[index];
    let mut lines = vec![format!("Tile {},{}   index {}", t[0], t[1], index)];
    for (layer, id) in [("FG", tile.foreground), ("BG", tile.background)] {
        if let Some(item) = items.records.get(id as usize).filter(|_| id != 0) {
            lines.push(format!(
                "{layer} {id} {}  action {}  collision {}  rarity {}",
                item_name(items, id),
                item.action,
                item.collision_type,
                item.rarity
            ));
        } else {
            lines.push(format!("{layer} empty"));
        }
    }
    lines.push(format!(
        "Flags 0x{:04x}  parent {}  editable {}  danger {:?}",
        tile.flags,
        tile.parent,
        world.can_edit(index, user).map_or("?".into(), |v| v.to_string()),
        crate::avatar::tile_danger(world, items, index)
    ));
    match &tile.extra {
        Some(TileExtra::Tree(tree) | TileExtra::Provider(tree)) => {
            let mut tree = tree.clone();
            tree.advance(now);
            let grow = items.records.get(tile.foreground as usize).map_or(0, |i| i.grow_time);
            let fraction = tree.fraction(grow);
            let left = grow.saturating_sub(tree.elapsed);
            lines.push(format!(
                "Growth {:.0}%  fruit {}  ready in {}:{:02}",
                fraction * 100.,
                tree.fruit_count,
                left / 60,
                left % 60
            ));
        }
        Some(extra) => {
            let text = format!("{extra:?}");
            lines.push(format!("Extra {}", text.chars().take(90).collect::<String>()));
        }
        None => {}
    }
    let remaining = crate::hazards::remaining_ms(tile, now);
    if remaining > 0 {
        lines.push(format!("Effect timer {remaining} ms"));
    }
    if tile.damage.amount > 0 {
        lines.push(format!("Damage {}", tile.damage.amount));
    }
    lines
}

pub fn tooltip(c: &mut Canvas, res: &Resources, lines: &[String], at: [f32; 2]) {
    let (f, s) = res.font(SMALL);
    let w = lines.iter().map(|l| f.text_width(l, s)).fold(0., f32::max) + 12.;
    let h = lines.len() as f32 * 16. + 8.;
    let x = at[0].min(c.width as f32 - w - 4.).max(0.);
    let y = at[1].min(c.height as f32 - h - 4.).max(0.);
    c.rect(Rect { x, y, w, h }, [10, 12, 18, 225]);
    c.outline(Rect { x, y, w, h }, [90, 140, 220, 255], 1.);
    for (i, text) in lines.iter().enumerate() {
        c.label(res, text, x + 6., y + 4. + i as f32 * 16., SMALL, TEXT, true);
    }
}

fn minimap(c: &mut Canvas, res: &Resources, world: &World, items: &ItemDatabase, players: &Players, camera: &Camera, marks: &Marks) {
    let max = [260., 170.];
    let cell = (max[0] / world.width as f32).min(max[1] / world.height as f32).max(0.5);
    let size = [world.width as f32 * cell, world.height as f32 * cell];
    let origin = [c.width as f32 - size[0] - 16., 110.];
    c.rect(Rect { x: origin[0] - 3., y: origin[1] - 3., w: size[0] + 6., h: size[1] + 6. }, [0, 0, 0, 200]);
    let w = world.width as usize;
    for (i, tile) in world.tiles.iter().enumerate() {
        let color = if tile.foreground != 0 {
            match items.records.get(tile.foreground as usize).map_or(1, |i| i.collision_type) {
                0 => [120, 160, 120, 255],
                1 => [170, 150, 120, 255],
                _ => [130, 130, 170, 255],
            }
        } else if tile.background != 0 {
            [60, 60, 70, 255]
        } else {
            continue;
        };
        c.rect(
            Rect { x: origin[0] + (i % w) as f32 * cell, y: origin[1] + (i / w) as f32 * cell, w: cell.max(1.), h: cell.max(1.) },
            color,
        );
    }
    let to_map = |p: [f32; 2]| [origin[0] + p[0] / 32. * cell, origin[1] + p[1] / 32. * cell];
    let view = to_map(camera.origin);
    let span = [c.width as f32 / camera.zoom / 32. * cell, c.height as f32 / camera.zoom / 32. * cell];
    c.outline(Rect { x: view[0], y: view[1], w: span[0].min(size[0]), h: span[1].min(size[1]) }, [255, 255, 255, 160], 1.);
    for point in marks.route {
        let m = to_map(*point);
        c.rect(Rect { x: m[0] - 1., y: m[1] - 1., w: 3., h: 3. }, ACCENT);
    }
    for wp in marks.waypoints {
        let m = to_map(wp.position);
        c.rect(Rect { x: m[0] - 2., y: m[1] - 2., w: 4., h: 4. }, [255, 220, 60, 255]);
    }
    for t in marks.found {
        let m = to_map([t[0] as f32 * 32., t[1] as f32 * 32.]);
        c.rect(Rect { x: m[0] - 1., y: m[1] - 1., w: 3., h: 3. }, [255, 235, 60, 255]);
    }
    for p in players.actors.values() {
        let m = to_map(p.position);
        c.rect(Rect { x: m[0] - 2., y: m[1] - 2., w: 5., h: 5. }, if p.local { ON } else { BAD });
    }
    c.label(res, &String::from_utf8_lossy(&world.name), origin[0], origin[1] + size[1] + 6., SMALL, TEXT, true);
}
