# Threshold trace lab

Label a scalar positive if it meets or exceeds a threshold. On four distinct readings there are five traces, not sixteen: the cut moves through five positions. A single point can get either label, but two sorted points cannot get labels (1,0). This proves VC dimension one for the real-line hypothesis class; the finite tests illustrate the proof, not a proof of a generalization bound.

```sh
python3 labs/shattering.py
python3 labs/shattering.py --test
rustc --edition=2021 -D warnings labs/shattering.rs -o /tmp/shattering
/tmp/shattering
/tmp/shattering --test
```

The oracle accepts a labeling only if each adjacent pair of sorted coordinates has nondescending bits. It enumerates every possible binary labeling of each subset of eight distinct positions (6,561 sample-labeling pairs). It does not inspect or generate thresholds.
