//! Neutral dependency contracts: original failed cases plus stronger word boundaries.
//! Original pinned dependency counterexamples and oracle sources are retained in the
//! generating project's Bit-vec source/prototype reports; no collection/model fixture.

mod contracts {
    use bit_vec::{BitBlock, BitVec};
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn vector<B: BitBlock>(bits: &[bool]) -> BitVec<B> {
        bits.iter().copied().collect()
    }

    fn hash<B: BitBlock>(bits: &BitVec<B>) -> u64 {
        let mut h = DefaultHasher::new();
        bits.hash(&mut h);
        h.finish()
    }

    fn check<B: BitBlock>(actual: &BitVec<B>, expected: &[bool]) {
        assert_eq!(actual.len(), expected.len());
        assert!(actual.eq_vec(expected));
        assert_eq!(actual.iter().collect::<Vec<_>>(), expected);
        assert_eq!(
            actual.count_ones() as usize,
            expected.iter().filter(|&&b| b).count()
        );
        assert_eq!(
            actual.count_zeros() as usize,
            expected.iter().filter(|&&b| !b).count()
        );
        assert_eq!(actual.all(), expected.iter().all(|&b| b));
        assert_eq!(actual.any(), expected.iter().any(|&b| b));
        assert_eq!(actual.none(), !expected.iter().any(|&b| b));
        assert_eq!(actual.storage().len(), expected.len().div_ceil(B::bits()));
        if let Some(last) = actual.storage().last() {
            let used = expected.len() % B::bits();
            if used != 0 {
                assert!((*last >> used) == B::zero());
            }
        }
        assert_eq!(actual.get(expected.len()), None);
        assert_eq!(actual.get(usize::MAX), None);
        let canonical = vector::<B>(expected);
        assert!(actual == &canonical);
        assert_eq!(hash(actual), hash(&canonical));
    }

    fn algebra<B: BitBlock>() {
        for length in 0..=8 {
            for x in 0..(1 << length) {
                let a: Vec<_> = (0..length).map(|i| x & (1 << i) != 0).collect();
                for y in 0..(1 << length) {
                    let b: Vec<_> = (0..length).map(|i| y & (1 << i) != 0).collect();
                    let right = vector::<B>(&b);
                    for op in 0..7 {
                        let expected: Vec<_> = a
                            .iter()
                            .zip(&b)
                            .map(|(&x, &y)| match op {
                                0 => x | y,
                                1 => x & y,
                                2 => x & !y,
                                3 => x ^ y,
                                4 => !(x & y),
                                5 => !(x | y),
                                _ => !(x ^ y),
                            })
                            .collect();
                        let mut actual = vector::<B>(&a);
                        let changed = match op {
                            0 => actual.or(&right),
                            1 => actual.and(&right),
                            2 => actual.difference(&right),
                            3 => actual.xor(&right),
                            4 => actual.nand(&right),
                            5 => actual.nor(&right),
                            _ => actual.xnor(&right),
                        };
                        assert_eq!(changed, a != expected);
                        check(&actual, &expected);
                    }
                }
            }
        }
    }

    #[test]
    fn u8_small_vector_truth_tables_and_change_flags() {
        algebra::<u8>();
    }
    #[test]
    fn u16_small_vector_truth_tables_and_change_flags() {
        algebra::<u16>();
    }
    #[test]
    fn u32_small_vector_truth_tables_and_change_flags() {
        algebra::<u32>();
    }
    #[test]
    fn u64_small_vector_truth_tables_and_change_flags() {
        algebra::<u64>();
    }
    #[test]
    fn usize_small_vector_truth_tables_and_change_flags() {
        algebra::<usize>();
    }

    fn mutations<B: BitBlock>() {
        let mut actual = BitVec::<B>::default();
        let mut expected = Vec::new();
        let mut state = 0x01af_e597_bd02_1753_u64;
        for step in 0..5000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let index = (state as usize) % (expected.len() + 1);
            let bit = state & 128 != 0;
            match state % 12 {
                0 => {
                    actual.push(bit);
                    expected.push(bit);
                }
                1 => assert_eq!(actual.pop(), expected.pop()),
                2 => {
                    actual.insert(index, bit);
                    expected.insert(index, bit);
                }
                3 => {
                    actual.truncate(index);
                    expected.truncate(index);
                }
                4 => {
                    let count = state as usize % 67;
                    actual.grow(count, bit);
                    expected.resize(expected.len() + count, bit);
                }
                5 => {
                    actual.clear();
                    expected.fill(false);
                }
                6 => {
                    actual.set_all();
                    expected.fill(true);
                }
                7 => {
                    actual.negate();
                    expected.iter_mut().for_each(|b| *b = !*b);
                }
                8 if index < expected.len() => {
                    *actual.get_mut(index).unwrap() = bit;
                    expected[index] = bit;
                }
                9 => {
                    for (i, mut b) in actual.iter_mut().enumerate() {
                        *b = i % 3 == 0;
                    }
                    for (i, b) in expected.iter_mut().enumerate() {
                        *b = i % 3 == 0;
                    }
                }
                10 => {
                    actual.reserve(83);
                    assert!(actual.capacity() >= actual.len() + 83);
                    actual.reserve_exact(97);
                    assert!(actual.capacity() >= actual.len() + 97);
                }
                _ => actual.shrink_to_fit(),
            }
            check(&actual, &expected);
            if step % 127 == 0 {
                let mut copy = BitVec::<B>::default();
                copy.clone_from(&actual);
                check(&copy, &expected);
            }
        }
    }

    #[test]
    fn five_primitive_mutation_sequences_preserve_bool_vector_and_storage() {
        mutations::<u8>();
        mutations::<u16>();
        mutations::<u32>();
        mutations::<u64>();
        mutations::<usize>();
    }

    fn appends<B: BitBlock>() {
        for left in 0..=129 {
            for right in 0..=129 {
                let mut expected: Vec<_> = (0..left).map(|i| i % 3 == 0).collect();
                let suffix: Vec<_> = (0..right).map(|i| i % 5 == 1).collect();
                let mut a = vector::<B>(&expected);
                let mut b = vector::<B>(&suffix);
                a.append(&mut b);
                expected.extend(&suffix);
                check(&a, &expected);
                check(&b, &[]);
                b.push(true);
                check(&b, &[true]);
            }
        }
    }

    #[test]
    fn five_primitive_append_length_pairs_preserve_storage_and_reusable_source() {
        appends::<u8>();
        appends::<u16>();
        appends::<u32>();
        appends::<u64>();
        appends::<usize>();
    }

    #[test]
    fn two_byte_patterns_and_short_bit_lengths_keep_msb_first_roundtrips() {
        for word in 0..=65535_u16 {
            let bytes = word.to_be_bytes();
            let actual = BitVec::from_bytes(&bytes);
            let expected: Vec<_> = (0..16).map(|i| word & (1 << (15 - i)) != 0).collect();
            check(&actual, &expected);
            assert_eq!(actual.to_bytes(), bytes);
        }
        for length in 0_usize..=259 {
            let expected: Vec<_> = (0..length).map(|i| i % 7 == 0).collect();
            let actual: BitVec = vector(&expected);
            let mut bytes = vec![0_u8; length.div_ceil(8)];
            for (i, &bit) in expected.iter().enumerate() {
                if bit {
                    bytes[i / 8] |= 1 << (7 - i % 8);
                }
            }
            assert_eq!(actual.to_bytes(), bytes);
        }
    }

    #[test]
    fn borrowed_iterators_report_remaining_length_and_support_both_ends() {
        for length in 0..=259 {
            let expected: Vec<_> = (0..length).map(|i| i % 7 == 0).collect();
            let actual: BitVec = vector(&expected);
            let mut a = actual.iter();
            let mut b = expected.iter().copied();
            for step in 0..length {
                assert_eq!(a.len(), b.len());
                assert_eq!(a.size_hint(), b.size_hint());
                assert_eq!(a.clone().collect::<Vec<_>>(), b.clone().collect::<Vec<_>>());
                if step % 2 == 0 {
                    assert_eq!(a.next(), b.next());
                } else {
                    assert_eq!(a.next_back(), b.next_back());
                }
            }
            assert_eq!(a.len(), 0);
            assert_eq!(a.next(), None);
        }
    }

    #[test]
    fn owned_iterator_exact_size_contract_matches_remaining_values() {
        for length in [1, 31, 32, 33, 64, 65] {
            let actual = BitVec::from_elem(length, true);
            let iter = actual.into_iter();
            assert_eq!(iter.len(), length, "owned ExactSizeIterator length");
            assert_eq!(iter.size_hint(), (length, Some(length)));
        }
    }

    #[test]
    fn split_tail_preserves_required_block_count_and_all_true_members() {
        let mut actual = BitVec::from_elem(33, true);
        let suffix = actual.split_off(1);
        check(&actual, &[true]);
        check(&suffix, &[true; 32]);
    }
}

mod boundaries {
    use bit_vec::{BitBlock, BitVec};
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn vector<B: BitBlock>(bits: &[bool]) -> BitVec<B> {
        bits.iter().copied().collect()
    }
    fn hash<B: BitBlock>(bits: &BitVec<B>) -> u64 {
        let mut h = DefaultHasher::new();
        bits.hash(&mut h);
        h.finish()
    }
    fn check<B: BitBlock>(actual: &BitVec<B>, expected: &[bool]) {
        let canonical = vector::<B>(expected);
        assert_eq!(actual.len(), expected.len());
        assert!(actual.eq_vec(expected));
        assert_eq!(actual.storage().len(), expected.len().div_ceil(B::bits()));
        assert_eq!(
            actual.count_ones() as usize,
            expected.iter().filter(|&&b| b).count()
        );
        assert_eq!(
            actual.count_zeros() as usize,
            expected.iter().filter(|&&b| !b).count()
        );
        assert_eq!(actual.all(), expected.iter().all(|&b| b));
        assert!(actual == &canonical);
        assert_eq!(hash(actual), hash(&canonical));
    }

    fn splits<B: BitBlock>() {
        for length in 0..=129 {
            for pattern in 0..3 {
                let expected: Vec<_> = (0..length)
                    .map(|i| match pattern {
                        0 => false,
                        1 => true,
                        _ => i % 3 == 0,
                    })
                    .collect();
                for at in 0..=length {
                    let mut left = vector::<B>(&expected);
                    let mut right = left.split_off(at);
                    check(&left, &expected[..at]);
                    check(&right, &expected[at..]);
                    left.append(&mut right);
                    check(&left, &expected);
                    check(&right, &[]);
                    right.push(true);
                    check(&right, &[true]);
                    let mut owned = left.into_iter();
                    let mut reference = expected.iter().copied();
                    for step in 0..length {
                        assert_eq!(owned.len(), reference.len());
                        assert_eq!(owned.size_hint(), reference.size_hint());
                        if step % 2 == 0 {
                            assert_eq!(owned.next(), reference.next());
                        } else {
                            assert_eq!(owned.next_back(), reference.next_back());
                        }
                    }
                    assert_eq!(owned.len(), 0);
                    assert_eq!(owned.next(), None);
                }
            }
        }
    }

    #[test]
    fn split_append_hash_and_owned_iterator_boundaries_for_five_primitives() {
        splits::<u8>();
        splits::<u16>();
        splits::<u32>();
        splits::<u64>();
        splits::<usize>();
    }

    fn operations<B: BitBlock>() {
        let width = B::bits();
        for length in [
            width - 1,
            width,
            width + 1,
            2 * width - 1,
            2 * width,
            2 * width + 1,
        ] {
            for a in 0..8 {
                let before: Vec<_> = (0..length)
                    .map(|i| match a {
                        0 => false,
                        1 => true,
                        2 => i == width - 1,
                        _ => (i + a) % 3 == 0,
                    })
                    .collect();
                for b in 0..8 {
                    let other: Vec<_> = (0..length)
                        .map(|i| match b {
                            0 => false,
                            1 => true,
                            2 => i == width - 1,
                            _ => (i + b) % 5 == 0,
                        })
                        .collect();
                    let right = vector::<B>(&other);
                    for op in 0..7 {
                        let expected: Vec<_> = before
                            .iter()
                            .zip(&other)
                            .map(|(&a, &b)| match op {
                                0 => a | b,
                                1 => a & b,
                                2 => a & !b,
                                3 => a ^ b,
                                4 => !(a & b),
                                5 => !(a | b),
                                _ => !(a ^ b),
                            })
                            .collect();
                        let mut actual = vector::<B>(&before);
                        let changed = match op {
                            0 => actual.or(&right),
                            1 => actual.and(&right),
                            2 => actual.difference(&right),
                            3 => actual.xor(&right),
                            4 => actual.nand(&right),
                            5 => actual.nor(&right),
                            _ => actual.xnor(&right),
                        };
                        assert_eq!(changed, before != expected);
                        check(&actual, &expected);
                    }
                }
            }
        }
    }

    #[test]
    fn logical_change_flags_include_full_blocks_before_partial_tail() {
        operations::<u8>();
        operations::<u16>();
        operations::<u32>();
        operations::<u64>();
        operations::<usize>();
    }
}
