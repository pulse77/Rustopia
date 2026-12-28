//! Numeric account telemetry is informational. It cannot admit or reject a session.
#[derive(Default)]
pub struct PlayerStats {
    pub level: Option<u32>,
    pub awesomeness: Option<u32>,
    pub global_playtime: Option<u32>,
}

impl PlayerStats {
    /// Return true only for an explicit authentication error event.
    pub fn update(&mut self, text: &[u8]) -> bool {
        if text.len() > 64 * 1024 {
            return false;
        }
        let mut event = None;
        let mut level = None;
        let mut progression = None;
        let mut score = None;
        let mut playtime = None;
        let mut error = None;
        for line in text.split(|&byte| byte == b'\n') {
            let Some(i) = line.iter().position(|&byte| byte == b'|') else {
                continue;
            };
            let value = line[i + 1..].trim_ascii();
            let target = match line[..i].trim_ascii() {
                b"eventName" => {
                    event = Some(value);
                    continue;
                }
                b"level" => &mut progression,
                b"Level" => &mut level,
                b"Global_Playtime" => &mut playtime,
                b"Awesomeness" => &mut score,
                b"Authentication_error" => &mut error,
                _ => continue,
            };
            if let Ok(number) = std::str::from_utf8(value).unwrap_or("").parse::<u32>() {
                *target = Some(number);
            }
        }
        match event {
            Some(b"102_PLAYER.AUTHENTICATION") => return error.is_some_and(|n| n != 0),
            Some(b"player_progression_level") => self.level = progression.or(self.level),
            Some(b"100_MOBILE.START") | None => {
                self.level = level.or(self.level);
                self.awesomeness = score.or(self.awesomeness);
                self.global_playtime = playtime.or(self.global_playtime);
            }
            _ => {}
        }
        false
    }
}
