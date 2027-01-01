// Built-in model profiles ported from ModelCapabilityDatabase.ExactModels.
use super::{DeviceFamily, Profile};

pub(super) const EXACT_MODELS: &[(&str, Profile)] = &[
    ("84DA", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("84DB", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("84DC", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("8607", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("8574", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: true,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("8600", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("8603", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("8572", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8573", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8575", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8601", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8602", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8604", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8605", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8606", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("860A", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8A14", Profile {
        max_fan_level: 100,
        has_ec_thermal_offset: true,
        use_simplified_performance_mode: false,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8A15", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: true,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("8787", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("878A", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("878B", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("878C", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("87B5", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("886B", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("886C", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88C8", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88CB", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88D1", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88D2", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("88F4", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88F5", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88F6", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88F7", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88FD", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88FE", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("88FF", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8900", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8901", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8912", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8917", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8918", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8949", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("894A", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("89EB", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8A42", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8BAD", Profile {
        max_fan_level: 55,
        has_ec_thermal_offset: true,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenLegacy)
    }),
    ("8786", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8788", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV1)
    }),
    ("8BAF", Profile {
        max_fan_level: 100,
        has_ec_thermal_offset: true,
        use_simplified_performance_mode: false,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8BB0", Profile {
        max_fan_level: 100,
        has_ec_thermal_offset: true,
        use_simplified_performance_mode: false,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8CD0", Profile {
        max_fan_level: 100,
        has_ec_thermal_offset: true,
        use_simplified_performance_mode: false,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8CD1", Profile {
        max_fan_level: 100,
        has_ec_thermal_offset: true,
        use_simplified_performance_mode: false,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8A18", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8A43", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8A44", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8BCA", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8BA9", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8B9D", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8B9E", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8BAB", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8C76", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8C77", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8BB1", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8B2J", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Unknown)
    }),
    ("8BCD", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8D41", Profile {
        max_fan_level: 100,
        use_simplified_performance_mode: false,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8D24", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8E35", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8D26", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8D2F", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8D40", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8E10", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8D87", Profile {
        max_fan_level: 100,
        use_simplified_performance_mode: false,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8C3A", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: true,
        fan_count: 1,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8C3B", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: true,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8C58", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8E41", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("88F8", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("88D9", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("88DA", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("88DB", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("88EC", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("88EE", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8A25", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8A26", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8A3D", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8A3E", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8BD4", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8C2F", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8C3F", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8DCD", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("8E5E", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 1,
        ..Profile::new(DeviceFamily::Victus)
    }),
    ("88C5", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8902", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8A4D", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8BAA", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8BBE", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8BC2", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8BCA-AMD", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: false,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("8BD5", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8C78", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8C99", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8C9C", Profile {
        max_fan_level: 55,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("8E9A", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        ..Profile::new(DeviceFamily::VictusS)
    }),
    ("17CK2", Profile {
        max_fan_level: 55,
        supports_fan_curves: true,
        supports_fan_control_ec: true,
        fan_count: 2,
        ..Profile::new(DeviceFamily::OmenV2)
    }),
    ("DESKTOP-25L", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        is_desktop: true,
        ..Profile::new(DeviceFamily::Unknown)
    }),
    ("DESKTOP-30L", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        is_desktop: true,
        ..Profile::new(DeviceFamily::Unknown)
    }),
    ("DESKTOP-35L", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        is_desktop: true,
        ..Profile::new(DeviceFamily::Unknown)
    }),
    ("DESKTOP-40L", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        is_desktop: true,
        ..Profile::new(DeviceFamily::Unknown)
    }),
    ("DESKTOP-45L", Profile {
        max_fan_level: 55,
        supports_fan_curves: false,
        supports_fan_control_ec: false,
        fan_count: 2,
        is_desktop: true,
        ..Profile::new(DeviceFamily::Unknown)
    }),
];
