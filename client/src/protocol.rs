//! Explicit protocol selection. Modern evidence: docs/archive/5.59/5.59-packets/20261213T050929569Z-pid1240.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProtocolVersion {
    #[default]
    Legacy2994,
    Modern562,
}
impl std::str::FromStr for ProtocolVersion {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "2.994" => Ok(Self::Legacy2994),
            "5.62" => Ok(Self::Modern562),
            _ => Err("--protocol must be 2.994 or 5.62".into()),
        }
    }
}
impl ProtocolVersion {
    pub fn modern(self) -> bool {
        self == Self::Modern562
    }
    pub fn version(self) -> &'static str {
        if self.modern() { "5.62" } else { "2.994" }
    }
    pub fn number(self) -> u32 {
        if self.modern() { 228 } else { 63 }
    }
}
