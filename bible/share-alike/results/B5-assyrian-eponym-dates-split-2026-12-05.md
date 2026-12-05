# Results: track B5, the years the Assyrian sources give for Israel's and Judah's contacts with Assyria, each manuscript family against its own composite: no-answer, the answer was not computed (V2a List-manuscript agreement 93.8%, V2b Chronicle-manuscript agreement 94.7%, bar 95% each) (2026-12-05)

The run validates first. Both halves of its manuscript gate failed:

* the Eponym List manuscripts agree with the composite List on 93.8% of
  adjacent name pairs (766 of 817);
* the Eponym Chronicle manuscripts agree with the composite Chronicle on
  94.7% (234 of 247).

The bar is 95% for each. **No claim (C1-C6) is read, and no year below may
be cited as this track's finding.**

Registration: [`../registrations/B5-assyrian-eponym-dates-split.md`](../registrations/B5-assyrian-eponym-dates-split.md)
(merged as dd8a324). Run: `b5 ~/research-assets-tier-b/oracc/2026-12-05`
at dd8a324. The run verified all five bundles and 802 files against their pins;
770 royal inscriptions were read and 3 were empty. Its output is saved
outside the repository, with sha256 `cca01a7982030e3ec88e952e2850a00a15658fa1492566f753af6cc91a52e8c1`. The run code is the code
registered with B5, unchanged.

## The gates

| Gate | Bar | Measured | Result |
|---|---|---|---|
| V1, continuity and anchor | 100% | the eclipse eponym is Bur-Sagale; the count from it equals the label on 262 of 262 List year lines | pass |
| V2a, List manuscripts against the List | 95% of found pairs | 766 of 817 adjacent in order (93.8%) | **fail** |
| V2b, Chronicle manuscripts against the Chronicle | 95% of found pairs | 234 of 247 adjacent in order (94.7%) | **fail** |
| V3, palû calibration | per king | Tiglath-pileser III calibrates (3 pairs). Shalmaneser III's 11 pairs and Sargon II's 7 still disagree under the unique-place rule | descriptive |

The counted units match the registration's unit count exactly (830 and 817;
252 and 247).

## What this does and does not show

* **Neither manuscript family meets the 95% bar against its own composite.**
  Splitting by family, the design fix B5 was registered to make, did not
  lift either above it. Both rates (93.8% and 94.7%) are also below B4's
  pooled 94.9%. B4 counted its pairs by a different name rule (746 ASCII
  candidates against the List only), so the rates are not directly
  comparable.
* **About one adjacent pair in 16 in the List manuscripts, and one in 19 in
  the Chronicle manuscripts, is not adjacent in Millard's composite.** That
  is either real variation between the copies, or the limit of reading a
  line's first word as its eponym. It is still not known which. This track
  cannot tell them apart. A follow-up would need to read the non-adjacent
  pairs themselves.
* **V1 passed again.** The composite's year count is continuous and agrees
  with a count made without reading its labels.
* **The Jonah background answer that prompted B4 and B5 is unchanged.** Its
  Assyrian-period BC years stay at the unverified tier.

## Not a basis for a third try on the same bar

B4 and B5 have now both read this edition's manuscript agreement, pooled
and split. Any further track on these texts would be registered knowing
both rates. It would have to be a different test, for example an audit of
the non-adjacent pairs by an explicit variant rule, with its own bar not
argued from these numbers. That is the owner's call.
