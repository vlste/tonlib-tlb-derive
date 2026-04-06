use tonlib_tlb_derive::TLB;

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
#[tlb(tag = "#0f")]
struct Leaf {
    value: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct Wrapper<T> {
    inner: T,
}

#[derive(Debug, Clone, PartialEq, Eq, TLB)]
struct SkipWrapper<T> {
    value: u32,
    #[tlb(skip)]
    cached: T,
}

mod wrapper {
    use super::{Leaf, Wrapper};
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_round_trip_generic_payloads() {
        let value = Wrapper {
            inner: Leaf { value: 77 },
        };

        let cell = value.to_cell().unwrap();
        let decoded = Wrapper::<Leaf>::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded, value);
    }
}

mod skip_wrapper {
    use super::SkipWrapper;
    use tl_core::tlb_types::tlb::TLB;

    #[test]
    fn should_allow_non_tlb_generic_fields_when_skipped() {
        let value = SkipWrapper {
            value: 91,
            cached: String::from("not serialized"),
        };

        let cell = value.to_cell().unwrap();
        let decoded = SkipWrapper::<String>::read(&mut cell.parser()).unwrap();

        assert_eq!(decoded.value, value.value);
        assert_eq!(decoded.cached, String::default());
    }
}
