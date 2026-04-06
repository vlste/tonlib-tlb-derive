use num_bigint::BigUint;
use tl_core::{
    cell::{CellBuilder, CellParser, TonCellError},
    TonAddress, TonHash,
};
use tonlib_tlb_derive::TLB;

fn read_address(parser: &mut CellParser) -> Result<TonAddress, TonCellError> {
    parser.load_address()
}

fn write_address(value: &TonAddress, builder: &mut CellBuilder) -> Result<(), TonCellError> {
    builder.store_address(value)?;
    Ok(())
}

fn read_cell_hash(parser: &mut CellParser) -> Result<TonHash, TonCellError> {
    Ok(parser.cell.cell_hash())
}

fn default_cache_marker() -> u8 {
    31
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct CustomHooks {
    #[tlb(read_with = "read_address", write_with = "write_address")]
    address: TonAddress,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct DerivedHashCarrier {
    #[tlb(bit_len = 5)]
    value: u8,
    #[tlb(read_with = "read_cell_hash", skip_write)]
    hash: TonHash,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct NarrowSigned {
    #[tlb(bit_len = 5)]
    value: i8,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct WideSigned {
    #[tlb(bit_len = 16)]
    value: i8,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct BigUintNumber {
    #[tlb(bit_len = 256)]
    value: BigUint,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct SkippedField {
    #[tlb(bit_len = 5)]
    value: u8,
    #[tlb(skip, default)]
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct SkipReadField {
    #[tlb(bit_len = 5)]
    value: u8,
    #[tlb(skip_read, default_with = "default_cache_marker")]
    cached: u8,
}

mod custom_hooks {
    use super::{CustomHooks, TonAddress};
    use std::str::FromStr;
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_round_trip() {
        let value = CustomHooks {
            address: TonAddress::from_str("EQCS4UEa5UaJLzOyyKieqQOQ2P9M-7kXpkO5HnP3Bv250cN3")
                .unwrap(),
        };

        let cell = value.to_cell().unwrap();
        let decoded = CustomHooks::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded, value);
    }
}

mod derived_hash_field {
    use super::{DerivedHashCarrier, TonHash};
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_read_the_cell_hash() {
        let value = DerivedHashCarrier {
            value: 17,
            hash: TonHash::from([0xAA; 32]),
        };

        let cell = value.to_cell().unwrap();
        let decoded = DerivedHashCarrier::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded.hash, cell.cell_hash());
    }

    #[test]
    fn should_skip_writing_the_hash_field() {
        let left = DerivedHashCarrier {
            value: 17,
            hash: TonHash::from([0xAA; 32]),
        };
        let right = DerivedHashCarrier {
            value: 17,
            hash: TonHash::from([0xBB; 32]),
        };

        assert_eq!(left.to_cell().unwrap(), right.to_cell().unwrap());
    }
}

mod narrow_signed {
    use super::NarrowSigned;
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_round_trip_negative_values_with_non_byte_aligned_widths() {
        let value = NarrowSigned { value: -5 };

        let cell = value.to_cell().unwrap();
        let decoded = NarrowSigned::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded, value);
    }
}

mod wide_signed {
    use super::WideSigned;
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_round_trip_negative_values_with_sign_extension() {
        let value = WideSigned { value: -5 };

        let cell = value.to_cell().unwrap();
        let decoded = WideSigned::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded, value);
    }
}

mod big_uint_number {
    use super::{BigUint, BigUintNumber};
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_round_trip() {
        let value = BigUintNumber {
            value: BigUint::from(123_456_789u64),
        };

        let cell = value.to_cell().unwrap();
        let decoded = BigUintNumber::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded, value);
    }
}

mod skipped_field {
    use super::SkippedField;
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_default_skipped_fields_on_read() {
        let value = SkippedField {
            value: 17,
            label: "ignored".to_string(),
        };

        let cell = value.to_cell().unwrap();
        let decoded = SkippedField::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded.value, value.value);
        assert_eq!(decoded.label, String::default());
    }

    #[test]
    fn should_skip_writing_skipped_fields() {
        let left = SkippedField {
            value: 17,
            label: "left".to_string(),
        };
        let right = SkippedField {
            value: 17,
            label: "right".to_string(),
        };

        assert_eq!(left.to_cell().unwrap(), right.to_cell().unwrap());
    }
}

mod skip_read_field {
    use super::SkipReadField;
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_use_custom_default_when_read_is_skipped() {
        let value = SkipReadField {
            value: 9,
            cached: 3,
        };

        let cell = value.to_cell().unwrap();
        let decoded = SkipReadField::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded.value, value.value);
        assert_eq!(decoded.cached, 31);
    }
}
