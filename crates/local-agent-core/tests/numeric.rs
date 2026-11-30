//! Decimal input must retain its binary64 value through strict parsing and
//! serialization, including when stored JSON is decoded more than once.
#[test]
fn json_numbers_preserve_reference_bits_across_repeated_roundtrips() {
    let reference = include_str!("fixtures/numbers.tsv");
    let mut cases = 0;
    for line in reference.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        let bits = u64::from_str_radix(columns[2], 16).unwrap();
        let mut value = local_agent_core::strict_json::parse(columns[0].as_bytes()).unwrap();
        assert_eq!(value.as_f64().unwrap().to_bits(), bits, "{}", columns[0]);
        for _ in 0..3 {
            let encoded = serde_json::to_vec(&value).unwrap();
            value = serde_json::from_slice(&encoded).unwrap();
            assert_eq!(value.as_f64().unwrap().to_bits(), bits, "{}", columns[0]);
        }
        cases += 1;
    }
    assert_eq!(cases, 1035);
}
