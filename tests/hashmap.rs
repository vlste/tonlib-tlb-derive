use std::{collections::HashMap, hash::Hash};

use num_bigint::BigUint;
use tl_core::{
    cell::{dict::predefined_readers::key_reader_uint, CellBuilder, CellParser, TonCellError},
    tlb_types::tlb::TLB as TLBTrait,
};

#[derive(Debug, Clone, PartialEq)]
struct TLBHashmap<const KEY_SIZE: usize, Key: TLBTrait + Eq + Hash, Value: TLBTrait> {
    inner: HashMap<Key, Value>,
}

impl<const KEY_SIZE: usize, Key: TLBTrait + Eq + Hash, Value: TLBTrait> From<HashMap<Key, Value>>
    for TLBHashmap<KEY_SIZE, Key, Value>
{
    fn from(inner: HashMap<Key, Value>) -> Self {
        Self { inner }
    }
}

impl<const KEY_SIZE: usize, Key: TLBTrait + Eq + Hash, Value: TLBTrait> TLBTrait
    for TLBHashmap<KEY_SIZE, Key, Value>
{
    fn read_definition(parser: &mut CellParser) -> Result<Self, TonCellError> {
        let inner = parser.load_dict_data(KEY_SIZE, key_reader_uint, Value::read)?;
        let mut decoded = HashMap::with_capacity(inner.len());
        for (raw_key, value) in inner {
            let cell = CellBuilder::new().store_uint(KEY_SIZE, &raw_key)?.build()?;
            let mut parser = cell.parser();
            let key = Key::read(&mut parser)?;

            if parser.remaining_bits() != 0 || parser.remaining_refs() != 0 {
                return Err(TonCellError::InvalidCellData(format!(
                    "dictionary key must consume exactly {KEY_SIZE} bits"
                )));
            }
            if decoded.insert(key, value).is_some() {
                return Err(TonCellError::InvalidCellData(
                    "dictionary keys must decode uniquely".to_string(),
                ));
            }
        }

        Ok(Self { inner: decoded })
    }

    fn write_definition(&self, builder: &mut CellBuilder) -> Result<(), TonCellError> {
        let mut encoded = HashMap::with_capacity(self.inner.len());
        for (key, value) in &self.inner {
            let cell = key.to_cell()?;
            let mut parser = cell.parser();
            let key_bits = parser.remaining_bits();
            let key_refs = parser.remaining_refs();

            if key_refs != 0 {
                return Err(TonCellError::InvalidCellData(
                    "dictionary keys cannot contain references".to_string(),
                ));
            }
            if key_bits != KEY_SIZE {
                return Err(TonCellError::InvalidCellData(format!(
                    "dictionary key must occupy exactly {KEY_SIZE} bits, got {key_bits}"
                )));
            }

            let raw_key = if KEY_SIZE == 0 {
                BigUint::default()
            } else {
                parser.load_uint(KEY_SIZE)?
            };

            if encoded.insert(raw_key, value.clone()).is_some() {
                return Err(TonCellError::InvalidCellData(
                    "dictionary keys must have unique TLB encodings".to_string(),
                ));
            }
        }

        builder.store_dict_data(KEY_SIZE, |builder, value| value.write(builder), encoded)?;
        Ok(())
    }
}

mod address_key_hashmap {
    use std::str::FromStr;

    use tl_core::{
        cell::{CellBuilder, CellParser, TonCellError},
        tlb_types::tlb::TLB,
        TonAddress,
    };
    use tonlib_tlb_derive::TLB;

    use super::{HashMap, TLBHashmap};

    #[derive(Debug, Clone, PartialEq, Eq, Hash, TLB)]
    struct Address(#[tlb(read_with = "read_address", write_with = "write_address")] TonAddress);

    fn read_address(parser: &mut CellParser) -> Result<TonAddress, TonCellError> {
        parser.load_address()
    }

    fn write_address(value: &TonAddress, builder: &mut CellBuilder) -> Result<(), TonCellError> {
        builder.store_address(value)?;
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, TLB)]
    struct DictValue {
        #[tlb(bit_len = 5)]
        kind: u8,
        amount: u64,
    }

    fn address(value: &str) -> Address {
        Address(TonAddress::from_str(value).unwrap())
    }

    fn assert_round_trip<const KEY_SIZE: usize, Key, Value>(value: TLBHashmap<KEY_SIZE, Key, Value>)
    where
        Key: TLB + Eq + std::hash::Hash,
        Value: TLB + PartialEq,
    {
        let cell = value.to_cell().unwrap();
        let decoded = TLBHashmap::<KEY_SIZE, Key, Value>::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded.inner, value.inner);
    }

    #[test]
    fn should_round_trip_dictionary_with_address_keys() {
        let value = TLBHashmap::<267, Address, DictValue> {
            inner: HashMap::from([
                (
                    address("EQCS4UEa5UaJLzOyyKieqQOQ2P9M-7kXpkO5HnP3Bv250cN3"),
                    DictValue { kind: 0, amount: 0 },
                ),
                (
                    address("UQDm89iCT0ax77q5r8aEeTQoxV_tabRqFaSb5popvEnlMO6e"),
                    DictValue { kind: 1, amount: 1 },
                ),
            ]),
        };

        assert_round_trip(value);
    }
}
