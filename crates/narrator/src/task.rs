#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Script,
    Headlines,
}

impl Task {
    pub const ALL: [Self; 2] = [Self::Script, Self::Headlines];

    pub fn name(self) -> &'static str {
        match self {
            Self::Script => "script",
            Self::Headlines => "headlines",
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            Self::Script => include_str!("prompt.txt"),
            Self::Headlines => include_str!("translation.txt"),
        }
    }
}
