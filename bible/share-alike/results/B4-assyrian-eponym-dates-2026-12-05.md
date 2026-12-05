# Results: track B4, the years the Assyrian sources give for Israel's and Judah's contacts with Assyria: no-answer, the answer was not computed (V2 manuscript agreement under its bar) (2026-12-05)

The run validates first. Its second validity gate, V2, failed: the eponym
manuscripts agree with Millard's composite on 94.4% of adjacent name pairs,
against a bar of 95%. Under the registration, **no claim (C1-C6) is read**,
and no year below may be cited as this track's finding.

Registration: [`../registrations/B4-assyrian-eponym-dates.md`](../registrations/B4-assyrian-eponym-dates.md)
(merged as 5a2a0ec, with pre-run amendment 1). Run: `b4 ~/research-assets-tier-b/oracc/2026-12-05`
at 05f4db1. The run verified all five bundles and 802 files against their pins;
770 royal inscriptions were read and 3 were empty. Its output is saved outside
the repository, with sha256 `9aad26e133c96e1ca399725da64d43d0832f36e0129bf23a36268604e87aecaf`.

## The gates

| Gate | Bar | Measured | Result |
|---|---|---|---|
| V1, continuity and anchor | 100% | the eclipse eponym is Bur-Sagale; the count from it equals the label on 262 of 262 List year lines | pass |
| V2, manuscripts against the composite | 95% of found pairs | 1,007 of 1,067 found pairs adjacent in order (94.4%) | **fail** |
| V3, palû calibration | per king | only Tiglath-pileser III calibrates (3 pairs, one offset). Shalmaneser III's 24 pairs disagree, and Sargon II's 7 disagree | descriptive |

## A discrepancy between the registered count and the run, disclosed

* **The registration counted 746 candidate pairs for V2.** The counting
  script matched a name's first letter against `[A-Z]`, so it left out names
  beginning with a non-ASCII capital (Š, Ṣ, Ṭ).
* **The run code tests any capital,** so it found 1,094 candidates.
* **Measured after the run, on the registered 746-pair population:** 693 of
  730 found pairs are adjacent, 94.9%.

V2 fails under both readings, so the discrepancy does not change the
outcome. It is reported so that the next track counts with the same rule it
runs.

## What this does and does not show

* **The validity gate was not met, so nothing is claimed.** Under the
  registration, the years in the run report do not stand as findings. They
  are not given here.
* **V1 passed.** The edition's year count is continuous and agrees with a
  count made without reading its labels.
* **V2's shortfall is about 60 adjacent pairs.** In those pairs, a
  manuscript's neighbouring names are not neighbours in the composite. That
  is either real disagreement among the manuscripts or a limit of the
  first-word name rule. This track cannot tell which.
* **The Jonah background answer that prompted B4 is unchanged.** Its
  Assyrian-period BC years stay at the unverified tier.

## What a follow-up would change

A follow-up would be a new track with its own registration, and that is the
owner's call. Three changes would address what this run showed:

* **Count units with the same rule the code runs.**
* **Separate the eponym-list manuscripts (A) from the chronicle manuscripts
  (B) in V2.** The chronicle's line-initial words are not always names.
* **Tighten R3's place match.** Repeated campaigns to the same place (Que,
  Namri) are why Shalmaneser III fails V3.
