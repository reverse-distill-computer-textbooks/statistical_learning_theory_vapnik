use std::collections::BTreeSet;

// A trace is a bit mask of the labels on the chosen sample.
fn traces(points: &[usize]) -> BTreeSet<usize> {
    let mut masks = BTreeSet::from([0]);
    for threshold in points {
        let mut mask = 0;
        for (i, x) in points.iter().enumerate() {
            if x >= threshold {
                mask |= 1 << i;
            }
        }
        masks.insert(mask);
    }
    masks
}

fn verify() {
    let mut checked = 0;
    for sample in 0..256 {
        let points: Vec<_> = (0..8).filter(|i| sample >> i & 1 == 1).collect();
        let expected: BTreeSet<_> = (0..1 << points.len())
            .filter(|mask| {
                (1..points.len()).all(|i| mask >> (i - 1) & 1 <= mask >> i & 1)
            })
            .collect();
        assert_eq!(traces(&points), expected);
        checked += 1 << points.len();
    }
    println!("passed {checked} labelings");
}

fn main() {
    if std::env::args().any(|arg| arg == "--test") {
        verify();
    } else {
        println!("n=4 traces={} possible=16", traces(&[0, 3, 4, 9]).len());
    }
}
