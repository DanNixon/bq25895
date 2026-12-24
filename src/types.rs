use defmt::Format;
use nutype::nutype;

macro_rules! integer_type {
    ($name:ident, $min:expr, $max:expr, $step:expr) => {
        #[nutype(
            derive(Debug, Copy, Clone, PartialEq, Eq),
            derive_unchecked(Format),
            validate(
                greater_or_equal = $min,
                less_or_equal = $max,
                predicate = |n| n.checked_sub($min).is_some_and(|n| n.is_multiple_of($step)),
            ),
        )]
        pub struct $name(u32);

        impl TryFrom<u8> for $name {
            type Error = paste::paste! { [<$name Error>] };

            fn try_from(value: u8) -> Result<Self, Self::Error> {
                Self::try_new($min + ((value as u32) * $step))
            }
        }

        impl From<$name> for u8 {
            fn from(value: $name) -> Self {
                ((value.into_inner() - $min) / $step).try_into().unwrap()
            }
        }
    };
}

integer_type!(InputCurrentLimit, 100, 3250, 50);

integer_type!(InputVoltageLimitOffset, 0, 3100, 100);

integer_type!(MinimumSystemVoltageLimit, 3000, 3700, 100);

integer_type!(FastChargeCurrentLimit, 0, 5056, 64);

integer_type!(PrechargeCurrentLimit, 64, 1024, 64);

integer_type!(TerminationCurrentLimit, 64, 1024, 64);

integer_type!(ChargeVoltageLimit, 3840, 4608, 16);

integer_type!(IrCompensationVoltageClamp, 0, 224, 32);

integer_type!(BoostModeVoltage, 4550, 5510, 64);

#[nutype(
    derive(Debug, Copy, Clone, PartialEq, Eq),
    derive_unchecked(Format),
    validate(
        greater_or_equal = 3900,
        less_or_equal = 15300,
        predicate = |n| n.checked_sub(3900).is_some_and(|n| n.is_multiple_of(100)),
    ),
)]
pub struct VinDpmAbsoluteThreshold(u32);

impl TryFrom<u8> for VinDpmAbsoluteThreshold {
    type Error = VinDpmAbsoluteThresholdError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let value = (value as u32)
            .checked_sub(0b0001101)
            .ok_or(VinDpmAbsoluteThresholdError::PredicateViolated)?;
        Self::try_new(3900 + (value * 100))
    }
}

impl From<VinDpmAbsoluteThreshold> for u8 {
    fn from(value: VinDpmAbsoluteThreshold) -> Self {
        let value: u8 = ((value.into_inner() - 3900) / 100).try_into().unwrap();
        value + 0b0001101
    }
}

#[cfg(test)]
mod vin_dpm_absolute_threshold_tests {
    use super::VinDpmAbsoluteThreshold;

    // Raw register offset for the minimum voltage (3900 mV).
    const RAW_MIN: u8 = 0b0001101;

    #[test]
    fn try_new_minimum() {
        assert!(VinDpmAbsoluteThreshold::try_new(3900).is_ok());
    }

    #[test]
    fn try_new_maximum() {
        assert!(VinDpmAbsoluteThreshold::try_new(15300).is_ok());
    }

    #[test]
    fn try_new_mid_range() {
        assert!(VinDpmAbsoluteThreshold::try_new(4800).is_ok());
    }

    #[test]
    fn try_new_below_minimum_rejected() {
        assert!(VinDpmAbsoluteThreshold::try_new(3899).is_err());
    }

    #[test]
    fn try_new_above_maximum_rejected() {
        assert!(VinDpmAbsoluteThreshold::try_new(15301).is_err());
    }

    #[test]
    fn try_new_non_multiple_of_100_rejected() {
        // 3950 is in range but not a 100 mV step above 3900.
        assert!(VinDpmAbsoluteThreshold::try_new(3950).is_err());
    }

    #[test]
    fn try_from_u8_minimum_raw() {
        let threshold = VinDpmAbsoluteThreshold::try_from(RAW_MIN).unwrap();
        assert_eq!(threshold.into_inner(), 3900);
    }

    #[test]
    fn try_from_u8_one_step_above_minimum() {
        let threshold = VinDpmAbsoluteThreshold::try_from(RAW_MIN + 1).unwrap();
        assert_eq!(threshold.into_inner(), 4000);
    }

    #[test]
    fn try_from_u8_maximum_raw() {
        // (15300 - 3900) / 100 + 13 = 127
        let threshold = VinDpmAbsoluteThreshold::try_from(127).unwrap();
        assert_eq!(threshold.into_inner(), 15300);
    }

    #[test]
    fn try_from_u8_below_offset_rejected() {
        // Any raw value below 13 underflows the offset subtraction.
        assert!(VinDpmAbsoluteThreshold::try_from(RAW_MIN - 1).is_err());
        assert!(VinDpmAbsoluteThreshold::try_from(0).is_err());
    }

    #[test]
    fn try_from_u8_above_maximum_raw_rejected() {
        // Raw 128 would decode to 15400 mV, which exceeds 15300 mV.
        assert!(VinDpmAbsoluteThreshold::try_from(128).is_err());
    }

    #[test]
    fn into_u8_minimum() {
        let threshold = VinDpmAbsoluteThreshold::try_new(3900).unwrap();
        assert_eq!(u8::from(threshold), RAW_MIN);
    }

    #[test]
    fn into_u8_maximum() {
        let threshold = VinDpmAbsoluteThreshold::try_new(15300).unwrap();
        assert_eq!(u8::from(threshold), 127);
    }

    #[test]
    fn into_u8_mid_range() {
        let threshold = VinDpmAbsoluteThreshold::try_new(4800).unwrap();
        // (4800 - 3900) / 100 + 13 = 9 + 13 = 22
        assert_eq!(u8::from(threshold), 22);
    }

    #[test]
    fn roundtrip_raw_to_threshold_to_raw() {
        for raw in RAW_MIN..=127 {
            let threshold = VinDpmAbsoluteThreshold::try_from(raw).unwrap();
            assert_eq!(u8::from(threshold), raw);
        }
    }

    #[test]
    fn roundtrip_threshold_to_raw_to_threshold() {
        for mv in (3900u32..=15300).step_by(100) {
            let threshold = VinDpmAbsoluteThreshold::try_new(mv).unwrap();
            let raw = u8::from(threshold);
            let recovered = VinDpmAbsoluteThreshold::try_from(raw).unwrap();
            assert_eq!(threshold, recovered);
        }
    }
}

integer_type!(BatteryVoltage, 2304, 4844, 20);

#[cfg(test)]
mod battery_voltage_tests {
    use super::BatteryVoltage;

    #[test]
    fn try_new_minimum() {
        assert!(BatteryVoltage::try_new(2304).is_ok());
    }

    #[test]
    fn try_new_one_step_above_minimum() {
        assert!(BatteryVoltage::try_new(2324).is_ok());
    }

    #[test]
    fn try_new_practical_maximum() {
        // Highest value reachable in 20 mV steps from 2304.
        assert!(BatteryVoltage::try_new(4844).is_ok());
    }

    #[test]
    fn try_new_below_minimum_rejected() {
        assert!(BatteryVoltage::try_new(2303).is_err());
    }

    #[test]
    fn try_new_above_nutype_bound_rejected() {
        assert!(BatteryVoltage::try_new(4849).is_err());
    }

    #[test]
    fn try_new_non_multiple_of_step_rejected() {
        // 2310 is in range but (2310-2304)=6 is not a multiple of 20.
        assert!(BatteryVoltage::try_new(2310).is_err());
    }

    #[test]
    fn try_from_u8_zero_raw() {
        let v = BatteryVoltage::try_from(0u8).unwrap();
        assert_eq!(v.into_inner(), 2304);
    }

    #[test]
    fn try_from_u8_one_raw() {
        let v = BatteryVoltage::try_from(1u8).unwrap();
        assert_eq!(v.into_inner(), 2324);
    }

    #[test]
    fn try_from_u8_maximum_raw() {
        // 2304 + 127*20 = 4844
        let v = BatteryVoltage::try_from(127u8).unwrap();
        assert_eq!(v.into_inner(), 4844);
    }

    #[test]
    fn try_from_u8_above_maximum_raw_rejected() {
        // 2304 + 128*20 = 4864 > 4848
        assert!(BatteryVoltage::try_from(128u8).is_err());
    }

    #[test]
    fn into_u8_minimum() {
        let v = BatteryVoltage::try_new(2304).unwrap();
        assert_eq!(u8::from(v), 0);
    }

    #[test]
    fn into_u8_one_step() {
        let v = BatteryVoltage::try_new(2324).unwrap();
        assert_eq!(u8::from(v), 1);
    }

    #[test]
    fn into_u8_practical_maximum() {
        let v = BatteryVoltage::try_new(4844).unwrap();
        assert_eq!(u8::from(v), 127);
    }

    #[test]
    fn roundtrip_raw_to_voltage_to_raw() {
        for raw in 0u8..=127 {
            let v = BatteryVoltage::try_from(raw).unwrap();
            assert_eq!(u8::from(v), raw);
        }
    }

    #[test]
    fn roundtrip_voltage_to_raw_to_voltage() {
        for mv in (2304u32..=4844).step_by(20) {
            let v = BatteryVoltage::try_new(mv).unwrap();
            let raw = u8::from(v);
            let recovered = BatteryVoltage::try_from(raw).unwrap();
            assert_eq!(v, recovered);
        }
    }
}

integer_type!(SystemVoltage, 2304, 4848, 20);

/// TS voltage as a percentage of REGN
#[nutype(
    derive(Debug, Copy, Clone, PartialEq),
    derive_unchecked(Format),
    validate(greater_or_equal = 21, less_or_equal = 81)
)]
pub struct TsVoltagePct(f32);

impl TryFrom<u8> for TsVoltagePct {
    type Error = TsVoltagePctError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::try_new(21.0 + ((value as f32) * 0.465))
    }
}

integer_type!(VbusVoltage, 2600, 15300, 100);

integer_type!(ChargeCurrent, 0, 6350, 50);

integer_type!(IcoInputCurrentLimit, 100, 3250, 50);
