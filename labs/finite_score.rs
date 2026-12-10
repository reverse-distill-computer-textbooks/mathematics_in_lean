use std::collections::BTreeSet;

fn total(active: &[u32], score: impl Fn(u32) -> u64) -> u64 {
    // The demonstration inputs are bounded so each sum fits u64.
    active.iter().copied().collect::<BTreeSet<_>>().into_iter().map(score).sum()
}

fn before(id: u32) -> u64 { 2 * u64::from(id) + 1 }
fn delta(id: u32) -> u64 { u64::from(id) + 2 }

fn scores(active: &[u32]) -> (u64, u64, u64) {
    (total(active, before), total(active, delta),
     total(active, |id| before(id) + delta(id)))
}

fn main() {
    println!("{:?}", scores(&[0, 2, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worked_example() { assert_eq!(scores(&[0, 2, 4]), (15, 12, 27)); }

    #[test]
    fn empty_and_duplicates() {
        assert_eq!(scores(&[]), (0, 0, 0));
        assert_eq!(scores(&[4, 2, 2, 0, 4]), scores(&[0, 2, 4]));
    }

    #[test]
    fn all_subsets_and_binary_tables() {
        for mask in 0..16_u32 {
            let active: Vec<u32> = (0..4).filter(|i| mask >> i & 1 != 0).collect();
            for old in 0..16_u64 {
                for new in 0..16_u64 {
                    let a = |i| old >> i & 1_u64;
                    let b = |i| new >> i & 1_u64;
                    assert_eq!(total(&active, |i| a(i) + b(i)),
                               total(&active, a) + total(&active, b));
                }
            }
        }
    }
}
