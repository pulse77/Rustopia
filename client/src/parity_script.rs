//! Frame-exact input scripts that also record the local avatar after every update, so a run
//! can be compared with the same run on the original client. The formats are described in
//! `tools/parity-563/FORMAT.md`; `runtime/movement.rs` plays the script.
use crate::avatar::{Input, Player};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const MAX_UPDATES: u64 = 20_000;
const COLUMNS: [&str; 13] =
    ["dt", "left", "right", "jump", "pressed", "x", "y", "vx", "vy", "rx", "ry", "ground", "facing_left"];

/// Where a script runs: the world's name and the local avatar's net ID.
pub type Scene = (Vec<u8>, i32);

/// An input that acts through the inventory or a click on the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Select(u16),
    Punch([i32; 2]),
    Place(u16, [i32; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Key {
    Left(bool),
    Right(bool),
    Jump(bool),
    Touch(Touch),
}

/// The running script and what the last one recorded.
#[derive(Default)]
pub struct ParityScript {
    run: Option<Run>,
    ended: Option<Value>,
}

struct Run {
    scene: Scene,
    inputs: Vec<(usize, Key)>,
    /// The first input that was not applied yet.
    next: usize,
    updates: usize,
    input: Input,
    start: Option<Vec<Value>>,
    /// One per update, so its length is also the number of the next update.
    rows: Vec<Value>,
    /// Touches that did nothing: the update and why.
    refused: Vec<Value>,
    /// Per kind of particle, `v2 103` or `old 12`: how many were alive, summed over the updates, and
    /// the sum of their places beside the avatar.
    particles: BTreeMap<String, [f64; 3]>,
    /// The same for every sixth update by itself: its number, and per kind how many and their mean
    /// place.
    moments: Vec<(usize, BTreeMap<String, [f64; 3]>)>,
}

impl ParityScript {
    /// Starts the script of a `script` request. Returns its number of updates.
    pub fn start(&mut self, request: &Value, scene: Scene) -> Result<usize, String> {
        if self.running() {
            return Err("a script is already running".into());
        }
        let (inputs, updates) = parse(request)?;
        self.ended = None;
        self.run = Some(Run {
            scene,
            inputs,
            next: 0,
            updates,
            input: Input::default(),
            start: None,
            rows: Vec::with_capacity(updates),
            refused: Vec::new(),
            particles: BTreeMap::new(),
            moments: Vec::new(),
        });
        Ok(updates)
    }

    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    /// The answer to `script_result`.
    pub fn result(&self) -> Value {
        if self.running() {
            return json!({ "ok": true, "done": false });
        }
        self.ended.clone().unwrap_or_else(|| json!({ "ok": false, "error": "no script was started" }))
    }

    /// Ends the script if it is no longer where it started.
    pub fn check_scene(&mut self, scene: Option<Scene>) {
        let Some(run) = &self.run else { return };
        match scene {
            None => self.fail("the world was left or the connection ended"),
            Some(scene) if scene != run.scene => self.fail("the world or the local avatar changed"),
            Some(_) => {}
        }
    }

    /// Ends the script without a trace.
    pub fn fail(&mut self, reason: &str) {
        if let Some(run) = self.run.take() {
            let error = format!("script stopped after {} of {} updates: {reason}", run.rows.len(), run.updates);
            self.ended = Some(json!({ "ok": false, "done": true, "error": error }));
        }
    }

    /// Applies the inputs of the next update. Returns the keys it uses and the touches to do
    /// before it, or None if no script runs.
    pub fn begin_update(&mut self) -> Option<(Input, Vec<Touch>)> {
        let run = self.run.as_mut()?;
        let update = run.rows.len();
        let mut touches = Vec::new();
        run.input.jump_pressed = false;
        while let Some(&(at, key)) = run.inputs.get(run.next)
            && at == update
        {
            run.next += 1;
            match key {
                Key::Left(down) => run.input.left = down,
                Key::Right(down) => run.input.right = down,
                Key::Jump(down) => {
                    run.input.jump_pressed |= down && !run.input.jump;
                    run.input.jump = down;
                }
                Key::Touch(touch) => touches.push(touch),
            }
        }
        run.input.jump_pressed &= run.input.jump;
        Some((run.input, touches))
    }

    /// Notes a touch that did nothing. The script goes on.
    pub fn refuse(&mut self, reason: &str) {
        if let Some(run) = &mut self.run {
            run.refused.push(json!([run.rows.len(), reason]));
        }
    }

    /// The avatar just before an update. Only the one before the first counts.
    pub fn before_update(&mut self, state: Vec<Value>) {
        if let Some(run) = &mut self.run {
            run.start.get_or_insert(state);
        }
    }

    /// Counts the particles alive in this update. The same can be sampled in the original's two pools.
    pub fn count_particles(&mut self, feet: [f32; 2], alive: impl Iterator<Item = (String, [f32; 2])>) {
        let Some(run) = &mut self.run else { return };
        let mut now = BTreeMap::<String, [f64; 3]>::new();
        for (kind, at) in alive {
            let one = [1., f64::from(at[0] - feet[0]), f64::from(at[1] - feet[1])];
            let sums = [run.particles.entry(kind.clone()).or_default(), now.entry(kind).or_default()];
            sums.into_iter().for_each(|sum| (0..3).for_each(|i| sum[i] += one[i]));
        }
        let update = run.rows.len();
        if update % 6 == 0 {
            now.values_mut().for_each(|v| (v[1], v[2]) = ((v[1] / v[0]).round(), (v[2] / v[0]).round()));
            run.moments.push((update, now));
        }
    }

    /// Records the update that `begin_update` prepared: its length in seconds and the avatar
    /// after it.
    pub fn end_update(&mut self, dt: f32, state: Vec<Value>) {
        let Some(run) = &mut self.run else { return };
        let input = run.input;
        let mut row = vec![json!((dt * 1000.).round() as i64)];
        row.extend([input.left, input.right, input.jump, input.jump_pressed].map(|key| json!(u8::from(key))));
        row.extend(state);
        run.rows.push(Value::Array(row));
        if run.rows.len() < run.updates {
            return;
        }
        if let Some(run) = self.run.take() {
            let meta = if run.refused.is_empty() { json!({}) } else { json!({ "refused": run.refused }) };
            self.ended = Some(json!({
                "ok": true,
                "done": true,
                "trace": {
                    "format": 1,
                    "client": "rust-5.63",
                    "columns": COLUMNS,
                    "start": run.start,
                    "rows": run.rows,
                    "meta": meta,
                },
                "particles": run.particles,
                "moments": run.moments,
            }));
        }
    }
}

/// The columns after the input ones.
pub fn state(player: &Player) -> Vec<Value> {
    let numbers = [player.position, player.velocity, player.remainder];
    let flags = [player.grounded, player.facing_left];
    let numbers = numbers.into_iter().flatten().map(|v| json!(v));
    numbers.chain(flags.into_iter().map(|v| json!(u8::from(v)))).collect()
}

/// Reads `inputs` and `updates`.
fn parse(request: &Value) -> Result<(Vec<(usize, Key)>, usize), String> {
    let updates = request["updates"].as_u64().filter(|n| (1..=MAX_UPDATES).contains(n));
    let updates = updates.ok_or(format!("updates must be 1 to {MAX_UPDATES}"))? as usize;
    let list = request["inputs"].as_array().ok_or("inputs must be a list of [update, key, value]")?;
    let mut inputs = Vec::with_capacity(list.len());
    let mut last = 0;
    for (i, entry) in list.iter().enumerate() {
        let (at, key) = parse_input(entry).map_err(|error| format!("input {i}: {error}"))?;
        if at >= updates {
            return Err(format!("input {i}: update {at} is not below {updates}"));
        }
        if at < last {
            return Err(format!("input {i}: update {at} comes after update {last}; sort the inputs"));
        }
        last = at;
        inputs.push((at, key));
    }
    Ok((inputs, updates))
}

fn parse_input(entry: &Value) -> Result<(usize, Key), String> {
    let Some([at, key, value]) = entry.as_array().map(Vec::as_slice) else {
        return Err("expected [update, key, value]".into());
    };
    let at = at.as_u64().and_then(|n| usize::try_from(n).ok()).ok_or("the update must be a whole number from 0")?;
    let key = key.as_str().ok_or("the key must be text")?;
    let down = || match value.as_u64() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(format!("{key} needs 1 (down) or 0 (up)")),
    };
    let key = match key {
        "left" => Key::Left(down()?),
        "right" => Key::Right(down()?),
        "jump" => Key::Jump(down()?),
        "select" => Key::Touch(Touch::Select(item(value).ok_or("select needs an item ID")?)),
        "punch" => {
            let tile = value.as_array().and_then(|v| tile(v));
            Key::Touch(Touch::Punch(tile.ok_or("punch needs a tile [x, y]")?))
        }
        "place" => {
            let place = value.as_array().and_then(|v| {
                let (id, at) = v.split_first()?;
                Some(Touch::Place(item(id)?, tile(at)?))
            });
            Key::Touch(place.ok_or("place needs [item, x, y]")?)
        }
        _ => return Err(format!("unknown key {key}")),
    };
    Ok((at, key))
}

fn item(value: &Value) -> Option<u16> {
    value.as_u64().and_then(|id| u16::try_from(id).ok()).filter(|id| *id != 0)
}

fn tile(values: &[Value]) -> Option<[i32; 2]> {
    let [x, y] = values else { return None };
    let part = |v: &Value| v.as_u64().and_then(|v| i32::try_from(v).ok());
    Some([part(x)?, part(y)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> Scene {
        (b"PARITY".to_vec(), 1)
    }

    fn started(inputs: Value, updates: u64) -> ParityScript {
        let mut script = ParityScript::default();
        script.start(&json!({ "inputs": inputs, "updates": updates }), scene()).unwrap();
        script
    }

    /// Plays every update and returns the keys and touches of each.
    fn play(script: &mut ParityScript) -> Vec<(Input, Vec<Touch>)> {
        let mut played = Vec::new();
        while let Some(update) = script.begin_update() {
            script.before_update(vec![json!(played.len())]);
            script.end_update(0.016, vec![json!(played.len() + 1)]);
            played.push(update);
        }
        played
    }

    #[test]
    fn bad_scripts_are_refused() {
        let error = |inputs: Value, updates: Value| {
            let request = json!({ "inputs": inputs, "updates": updates });
            ParityScript::default().start(&request, scene()).unwrap_err()
        };
        for updates in [json!(0), json!(20_001), json!(-1), json!(1.5), Value::Null] {
            assert_eq!(error(json!([]), updates), "updates must be 1 to 20000");
        }
        assert!(error(Value::Null, json!(5)).starts_with("inputs must be a list"));
        assert_eq!(error(json!([[0, "down", 1]]), json!(5)), "input 0: unknown key down");
        assert_eq!(error(json!([[0, "left", 1], [5, "left", 0]]), json!(5)), "input 1: update 5 is not below 5");
        assert!(error(json!([[3, "left", 1], [2, "left", 0]]), json!(5)).ends_with("sort the inputs"));
        for input in [
            json!([0, "left"]),
            json!([-1, "left", 1]),
            json!([0, "left", 2]),
            json!([0, "left", true]),
            json!([0, "select", 70000]),
            json!([0, "select", 0]),
            json!([0, "punch", [1]]),
            json!([0, "punch", [1, -2]]),
            json!([0, "place", [2, 1]]),
            json!([0, "place", 2]),
        ] {
            assert!(error(json!([input]), json!(5)).starts_with("input 0: "), "{input}");
        }
    }

    #[test]
    fn inputs_act_on_their_own_update_and_stay_held() {
        let inputs =
            json!([[0, "right", 1], [1, "jump", 1], [3, "jump", 0], [3, "left", 1], [4, "right", 0], [4, "jump", 1]]);
        let mut script = started(inputs, 6);
        let keys: Vec<_> = play(&mut script)
            .into_iter()
            .map(|(i, _)| [i.left, i.right, i.jump, i.jump_pressed].map(u8::from))
            .collect();
        let expected = [[0, 1, 0, 0], [0, 1, 1, 1], [0, 1, 1, 0], [1, 1, 0, 0], [1, 0, 1, 1], [1, 0, 1, 0]];
        assert_eq!(keys, expected);
        let result = script.result();
        assert_eq!(result["done"], true);
        let trace = &result["trace"];
        assert_eq!(trace["start"], json!([0]));
        let rows: Vec<_> =
            expected.iter().enumerate().map(|(i, k)| json!([16, k[0], k[1], k[2], k[3], i + 1])).collect();
        assert_eq!(trace["rows"], Value::Array(rows));
        assert_eq!(trace["meta"], json!({}));
    }

    #[test]
    fn a_jump_let_go_and_pressed_in_one_update_is_a_new_press() {
        let mut script = started(json!([[0, "jump", 1], [1, "jump", 0], [1, "jump", 1]]), 2);
        assert!(play(&mut script).iter().all(|(input, _)| input.jump && input.jump_pressed));
        // Down and up again before the update runs never reaches it.
        let mut script = started(json!([[0, "jump", 1], [0, "jump", 0]]), 1);
        assert_eq!(play(&mut script)[0].0, Input::default());
    }

    #[test]
    fn touches_keep_their_order_and_refusals_are_noted() {
        let mut script = started(json!([[1, "select", 2], [1, "punch", [3, 4]], [1, "place", [2, 5, 6]]]), 2);
        assert!(script.begin_update().unwrap().1.is_empty());
        script.end_update(0.017, vec![]);
        let touches = script.begin_update().unwrap().1;
        assert_eq!(touches, [Touch::Select(2), Touch::Punch([3, 4]), Touch::Place(2, [5, 6])]);
        script.refuse("too far");
        script.end_update(0.017, vec![]);
        assert_eq!(script.result()["trace"]["meta"], json!({ "refused": [[1, "too far"]] }));
    }

    #[test]
    fn only_one_script_runs_and_leaving_the_world_ends_it() {
        let mut script = started(json!([]), 3);
        assert_eq!(script.result(), json!({ "ok": true, "done": false }));
        let request = json!({ "inputs": [], "updates": 1 });
        assert_eq!(script.start(&request, scene()).unwrap_err(), "a script is already running");
        script.begin_update();
        script.end_update(0.016, vec![]);
        script.check_scene(Some(scene()));
        assert!(script.running());
        script.check_scene(None);
        let result = script.result();
        assert_eq!((&result["ok"], &result["done"]), (&json!(false), &json!(true)));
        assert!(result["error"].as_str().unwrap().starts_with("script stopped after 1 of 3 updates"));
        assert!(script.begin_update().is_none());
        script.start(&request, scene()).unwrap();
        script.check_scene(Some((b"OTHER".to_vec(), 1)));
        assert!(!script.running());
    }
}
