//! Explicit protocol selection. Modern evidence: docs/5.59-packets/20261014T225447848Z-pid24316.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProtocolVersion {
    #[default]
    Legacy2994,
    Modern559,
}
impl std::str::FromStr for ProtocolVersion {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "2.994" => Ok(Self::Legacy2994),
            "5.59" => Ok(Self::Modern559),
            _ => Err("--protocol must be 2.994 or 5.59".into()),
        }
    }
}
impl ProtocolVersion {
    pub fn modern(self) -> bool {
        self == Self::Modern559
    }
    pub fn version(self) -> &'static str {
        if self.modern() { "5.59" } else { "2.994" }
    }
    pub fn number(self) -> u32 {
        if self.modern() { 227 } else { 63 }
    }
}
