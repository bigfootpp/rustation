#[derive(Clone, Debug)]
pub enum Platform {
    PSAPP,
    PS4,
    PS5,
    Unknown,
}

impl Platform {
    pub fn get_id(&self) -> i64 {
        match self {
            Self::PSAPP => 100001,
            Self::PS4 => 3,
            Self::PS5 => 5,
            Self::Unknown => 0,
        }
    }
    pub fn get_name(&self) -> &'static str {
        match self {
            Self::PSAPP => "MOBILE_APP",
            Self::PS4 => "PS4",
            Self::PS5 => "PS5",
            Self::Unknown => "Unknown",
        }
    }
    pub fn get_alternative_name(&self) -> &'static str {
        let mut base_name = self.get_name();
        match self {
            Self::PSAPP => base_name = "MOBILE_APP.PSAPP",
            Self::PS5 => base_name = "PROSPERO",
            _ => {}
        }
        base_name
    }
    pub fn from_name(name: &str) -> Self {
        match name {
            "MOBILE_APP" | "MOBILE_APP.PSAPP" => Self::PSAPP,
            "PS4" => Self::PS4,
            "PS5" => Self::PS5,
            _ => Self::Unknown,
        }
    }
}
