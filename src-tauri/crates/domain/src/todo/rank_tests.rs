use std::iter;

use super::TodoRank;
use super::TodoRankError;

#[test]
fn repeated_prepends_cross_integer_boundaries_without_growing_a_fraction() {
    let first = TodoRank::between(None, None).expect("empty board");
    let keys: Vec<_> = iter::successors(Some(first), |right| {
        Some(TodoRank::between(None, Some(right)).expect("prepend"))
    })
    .take(64)
    .collect();
    assert_eq!(keys[0].as_ref(), "a0");
    assert_eq!(keys[1].as_ref(), "Zz");
    assert_eq!(keys[2].as_ref(), "Zy");
    assert_eq!(keys[62].as_ref(), "Z0");
    assert_eq!(keys[63].as_ref(), "Yzz");
    assert!(keys.windows(2).all(|pair| pair[1] < pair[0]));
    assert!(
        keys.iter()
            .all(|key| key.as_ref().parse().as_ref() == Ok(key))
    );
}

#[test]
fn inserting_in_the_same_gap_remains_strictly_between_both_bounds() {
    let left: TodoRank = "a1".parse().expect("lower bound");
    let right: TodoRank = "a2".parse().expect("upper bound");
    let middle = TodoRank::between(Some(&left), Some(&right)).expect("insert");
    assert_eq!(middle.as_ref(), "a1V");
    let last = (0..12).fold(middle, |right, _| {
        let next = TodoRank::between(Some(&left), Some(&right)).expect("insert again");
        assert!(left < next && next < right);
        assert_eq!(next.as_ref().parse().as_ref(), Ok(&next));
        next
    });
    assert!(last.as_ref().len() > "a1V".len());
    assert_eq!(
        TodoRank::between(Some(&right), Some(&left)),
        Err(TodoRankError::InvalidBounds)
    );
    assert_eq!(
        TodoRank::between(Some(&left), Some(&left)),
        Err(TodoRankError::InvalidBounds)
    );
}

#[test]
fn malformed_stored_keys_are_rejected() {
    ["", "0a", "b0", "a!", "aé", "a010", super::MIN_INTEGER]
        .iter()
        .for_each(|raw| {
            assert_eq!(
                raw.parse::<TodoRank>(),
                Err(TodoRankError::InvalidKey),
                "{raw}"
            );
        });
}
