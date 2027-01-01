pub mod fan_curve;
pub mod lighting;
pub mod system;
mod models;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceFamily {
    Unknown,
    OmenLegacy,
    OmenV1,
    OmenV2,
    Victus,
    VictusS,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub family: DeviceFamily,
    pub has_ec_thermal_offset: bool,
    pub max_fan_level: u8,
    pub supports_detailed_power_limits: bool,
    pub use_simplified_performance_mode: bool,
    pub supports_fan_curves: bool,
    pub supports_fan_control_ec: bool,
    pub fan_count: u8,
    pub is_desktop: bool,
}

impl Profile {
    const fn new(family: DeviceFamily) -> Self {
        Self {
            family,
            has_ec_thermal_offset: false,
            max_fan_level: 55,
            supports_detailed_power_limits: false,
            use_simplified_performance_mode: true,
            supports_fan_curves: true,
            supports_fan_control_ec: true,
            fan_count: 2,
            is_desktop: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct BoardConfiguration {
    pub board_id: String,
    pub exact_match: bool,
    pub profile: Profile,
}

pub fn get_capabilities(board_id: &str) -> BoardConfiguration {
    if let Some((canonical_id, profile)) = models::EXACT_MODELS
        .iter()
        .find(|(id, _)| id.eq_ignore_ascii_case(board_id))
    {
        return BoardConfiguration {
            board_id: (*canonical_id).to_owned(),
            exact_match: true,
            profile: *profile,
        };
    }

    use DeviceFamily::*;
    let family = classify_by_product_id(board_id);
    let mut profile = Profile::new(family);
    match family {
        Unknown | Victus => {
            profile.supports_fan_curves = false;
            profile.supports_fan_control_ec = false;
        }
        OmenLegacy => profile.supports_fan_curves = false,
        OmenV2 => profile.use_simplified_performance_mode = false,
        OmenV1 | VictusS => {}
    }

    BoardConfiguration {
        board_id: board_id.to_owned(),
        exact_match: false,
        profile,
    }
}

fn classify_by_product_id(board_id: &str) -> DeviceFamily {
    use DeviceFamily::*;

    match board_id {
        "8A14" | "8BAF" | "8BB0" | "8CD0" | "8CD1" | "8A18" | "8C77" | "8D40" | "8D41" => {
            return OmenV2;
        }
        _ => {}
    }

    if board_id.encode_utf16().count() != 4 {
        return Unknown;
    }

    match board_id.as_bytes().get(..2) {
        Some(b"8B" | b"8C" | b"8D" | b"8E") => VictusS,
        Some(b"87" | b"88" | b"89" | b"8A") => OmenV1,
        Some(b"84" | b"86") => OmenLegacy,
        _ => Unknown,
    }
}

pub fn is_unsafe_ec_board(board_id: &str, product_name: Option<&str>) -> bool {
    const BOARD_IDS: &[&str] = &["8C58", "8D24", "8D26", "8E35", "8E41"];
    const PRODUCT_PATTERNS: &[&str] = &[
        "16t-ah0",
        "16-ah0",
        "16-ap0",
        "17t-ah0",
        "17-ah0",
        "transcend 14",
    ];

    BOARD_IDS
        .iter()
        .any(|known| known.eq_ignore_ascii_case(board_id.trim()))
        || product_name.is_some_and(|name| {
            let name = name.to_lowercase();
            PRODUCT_PATTERNS.iter().any(|pattern| name.contains(pattern))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_builtin_model_has_a_unique_case_insensitive_id() {
        let mut ids = HashSet::new();
        for (id, profile) in models::EXACT_MODELS {
            assert!(ids.insert(id.to_ascii_lowercase()), "duplicate ID {id}");
            let board = get_capabilities(&id.to_ascii_lowercase());
            assert!(board.exact_match);
            assert_eq!(board.board_id, *id);
            assert_eq!(board.profile, *profile);
        }
    }

    #[test]
    fn distinguishes_victus_fan_counts_and_desktops() {
        assert_eq!(get_capabilities("8A3D").profile.fan_count, 2);
        assert_eq!(get_capabilities("8A3E").profile.fan_count, 1);
        let desktop = get_capabilities("DESKTOP-45L").profile;
        assert!(desktop.is_desktop);
        assert!(!desktop.supports_fan_control_ec);
    }

    #[test]
    fn matches_the_builtin_fallback_rules() {
        let unknown = get_capabilities("ZZ99");
        assert!(!unknown.exact_match);
        assert_eq!(unknown.profile.family, DeviceFamily::Unknown);
        assert!(!unknown.profile.supports_fan_curves);
        assert!(!unknown.profile.supports_fan_control_ec);
        assert_eq!(get_capabilities("8E00").profile.family, DeviceFamily::VictusS);
        assert_eq!(get_capabilities("860F").profile.family, DeviceFamily::OmenLegacy);
    }

    #[test]
    fn detects_unsafe_ec_from_board_id_or_model_name() {
        assert!(is_unsafe_ec_board(" 8d24 ", None));
        assert!(is_unsafe_ec_board("", Some("OMEN MAX 16T-AH000")));
        assert!(!is_unsafe_ec_board("ZZ99", None));
    }
}
