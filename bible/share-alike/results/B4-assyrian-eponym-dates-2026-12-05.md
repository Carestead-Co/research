# Results: track B4, the years the Assyrian sources give for Israel's and Judah's contacts with Assyria: no-answer, the answer was not computed (V2 manuscript agreement 94.9%, bar 95%) (2026-12-05)

The run validates first. Its second validity gate, V2, failed: the eponym
manuscripts agree with Millard's composite on 94.9% of adjacent name pairs
(693 of 730), against a bar of 95%. Under the registration, **no claim (C1-C6) is read**,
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
| V2, manuscripts against the composite | 95% of found pairs | 693 of 730 found pairs adjacent in order (94.9%), on the registered 746 candidates | **fail** |
| V3, palû calibration | per king | only Tiglath-pileser III calibrates (3 pairs, one offset). Shalmaneser III's 24 pairs disagree, and Sargon II's 7 disagree | descriptive |

## A post-run correction to the code, disclosed

The first run's code differed from the registration in eight places. Peer
review found them on this PR, over three rounds. The code was corrected to the registration
and run again. The outcome is the same: V2 fails both times.

1. **V2's population.** The first run counted pairs whose first name began
   with any capital: 1,094 candidates, 94.4%. The registration's 746 came
   from a count that used an ASCII `A`-`Z` rule. The corrected code uses that
   rule and finds exactly 746: 94.9%.
2. **E1, E3 and E5 read every text naming the person.** The events table
   fixes their source texts (E1: Kurkh; E3: Tell al-Rimah; E5: Sargon II 001,
   007, 008 and 009). The corrected code reads only those.
3. **E7's Y1 took each Judah text's last eponym date.** The registration
   defines it as the largest (earliest) date. Corrected.
4. **D2's site spans kept only each text's last date.** Corrected.
5. **The `N šattu` year-count note was matched loosely.** Any digit on a line
   with an RN and `šattu` counted, and the span went to every RN on the line.
   It now needs the numeral, `šattu` and the king's RN in that order, and
   the first note for a king is kept.
6. **E1 could fall through to R3.** The events table registers E1 as R2, so
   it now falls back to R4 only. The run also flags C5 when Sennacherib's
   accession bound is an eponym-year fallback.
7. **R2 skipped a nearer `līmu` line whose name gave no year,** and dated the
   event from a farther one. The nearest `līmu` line now governs; if it gives
   no year, there is no R2 date.
8. **E5 also matched the gentilic `Samerinayu`.** The events table registers
   `Samerina`, so the code now matches that only.

The corrections touch only rules that are read after V2 passes, and V2's own
rule now matches the registered count. Nothing was tuned toward a result: the
same bar fails under every version.

## What this does and does not show

* **The validity gate was not met, so nothing is claimed.** Under the
  registration, the years in the run report do not stand as findings. They
  are not given here.
* **V1 passed.** The edition's year count is continuous and agrees with a
  count made without reading its labels.
* **V2's shortfall is 37 adjacent pairs.** In those pairs, a
  manuscript's neighbouring names are not neighbours in the composite. That
  is either real disagreement among the manuscripts or a limit of the
  first-word name rule. This track cannot tell which.
* **The Jonah background answer that prompted B4 is unchanged.** Its
  Assyrian-period BC years stay at the unverified tier.

## What a follow-up would change

A follow-up would be a new track with its own registration, and that is the
owner's call. Three changes would address what this run showed:

* **Count units with the same rule the code runs.** This run's first
  version did not.
* **Separate the eponym-list manuscripts (A) from the chronicle manuscripts
  (B) in V2.** The chronicle's line-initial words are not always names.
* **Tighten R3's place match.** Repeated campaigns to the same place (Que,
  Namri) are why Shalmaneser III fails V3.
