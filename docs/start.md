# Start here

An independent companion to Vladimir N. Vapnik’s *Statistical Learning Theory* (Wiley, 1998). This is the 1998 volume, not *The Nature of Statistical Learning Theory*. The guide follows the [detailed contents listing for this ISBN](https://campusstore.miamioh.edu/statistical-learning-theory-1st-vapnik/bk/9780471030034); see [source notes](references.md) for its limitations.

## Why a good fit can mislead

When a procedure searches over many possible decision boundaries, the winner may fit sample quirks. The key question is how many distinct ways the family can label the same points. Compare a one-sided threshold with arbitrary binary labels to make that distinction visible.

![Threshold positions induce nested labelings of ordered points](../assets/thresholds.svg)

## Shattering lab

Run a **threshold trace enumerator** against a monotonicity oracle. Four distinct ordered points admit five traces, not all sixteen labelings. With duplicates, two positions of equal value must receive the same label. This small exhaustive check illustrates a capacity concept, not an empirical estimate of a generalization bound.

- [Python implementation](../labs/shattering.py)
- [Rust implementation](../labs/shattering.rs)
- [Lab instructions](../labs/README.md)
