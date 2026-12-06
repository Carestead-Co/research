# Track B5: the years the Assyrian sources give for Israel's and Judah's contacts with Assyria, with each manuscript family checked against its own composite (assyrian-eponym-dates-split)

Pre-registered 2026-12-05. After the merge, any change is a dated pre-run
amendment, written before the first run. No amendment may change a rule, a
bar or a claim.

Tier B track 5, B4's follow-up. Its registration, code, run and result note
live in this repository only, under the share-alike tier's firewall.

## The claims are not blind

**Read this first.** B4's run report printed the year or range it derived
for every event (E1-E7). The author of this registration has read that
report. B4's validity gate failed, so those figures
are not findings and may not be cited, but they are known. The eponym List
and Chronicle are unique texts, so no held-out copy exists to run B5 on, as
B2 used held-out books.

So **B5's claims C1-C6 are registered knowing their likely outcome.**

* B5 cannot test whether the years are right.
* What B5 adds is a derivation by fixed rules, read only if the edition
  passes validity gates that were **not** seen. B4's V2 compared the
  Chronicle's manuscripts with the List, a different text. B5 checks each
  family against its own composite, and no agreement rate on either family
  has been computed.
* A reader should give C1-C6 the weight of a rule-based reading of the
  edition, not of a blind test.

The owner chose this framing on 2026-12-05: "register, disclose it", over
"validation only" and "do not register".

## What it would take

B4's section applies unchanged
([`B4-assyrian-eponym-dates.md`](B4-assyrian-eponym-dates.md), "What it
would take"):

* a continuous year count;
* one external anchor (the 763 BC eclipse), which is named and not tested;
* a date formula per event, read by fixed rules;
* Kings' reign lengths for Jeroboam II, who is held only by a bracket.

B5 meets the same obligations as B4 and leaves the same ones.

## What changes from B4, and why each change is argued from design, not from B4's numbers

1. **V2 is split by manuscript family.**
   * **V2a:** the Eponym List manuscripts (SAAS 2 designations `A..`)
     against the composite List.
   * **V2b:** the Eponym Chronicle manuscripts (`B..`) against the composite
     Chronicle.

   B4 compared both families with the List. But a Chronicle manuscript is a
   copy of the Chronicle, which interleaves event lines and need not list
   every eponym the List does, so its neighbours need not be the List's
   neighbours. That was a category error in B4's design. **The bar stays 95%
   for each family**, and both must pass. B4 reported only the pooled rate
   (94.9%); no per-family rate has been computed, so the split is not chosen
   from them.
2. **A name is a name by lemma.** V2's candidate is two consecutive lines
   whose first word ORACC tags as a personal or royal name (`PN` or `RN`).
   B4 used a capital-letter test, and its unit count and its code
   disagreed: ASCII against any capital, giving 746 against 1,094 pairs.
   The part-of-speech tag is what the rest of the track already reads.
3. **R3 counts a calibration place only if it is unambiguous.** A place
   counts only when it appears with exactly one palû number among the king's
   palû-numbered campaigns, and with exactly one year among his dated
   campaigns. A king who campaigns to one place in several years cannot say
   which year a palû-numbered campaign there was. This is the design reason
   behind B4's Shalmaneser III failure (Que, Namri): those were the place
   names in B4's printed pairs, but no year from them enters this rule.
4. **The unit count is made by the run's own code.** `b5 --count` prints the
   counts below from the functions the run uses, and reads no agreement
   rate, no offset and no year.

## Everything else is B4's, by reference

B5 reads the same five pinned bundles and 802 pinned files
([`../manifest.toml`](../manifest.toml), `code/carestead-research/b4-files.tsv`).
It uses these from B4's registration as merged at `5a2a0ec`, with every
amendment, **unchanged**:

* R1 (the year count from the eclipse);
* R2 (eponym dates, nearest `līmu` line, 25 lines);
* R3 (palû dates, 10 lines, numerals), except change 3 above;
* R4 (reigns, the widest bound wins, the succession year in both reigns,
  fallbacks reported);
* R5 (several texts);
* V1 (continuity and anchor, 100%);
* V3 (calibration agreement per king);
* the events table E1-E7, including E7's bracket from Sennacherib's
  accession down to Y1;
* the four outcomes (confirmed, consistent not pinned, contradicted, not
  dated);
* claims C1-C6;
* descriptives D1-D3.

The code is B4's: `code/carestead-research/src/b4.rs` with the `B5`
configuration (`split_v2`, `unique_places`), run as
`b5 ~/research-assets-tier-b/oracc/2026-12-05`. B4's own run is unchanged
by this code. Its output was re-checked byte for byte after the change.

## V: validation, read first. If V1, V2a or V2b fails, no claim is read.

* **V1:** as B4. Bar 100%.
* **V2a:** of the List manuscripts' candidate pairs whose two names are both
  in the composite List, at least 95% are adjacent there in the same order.
* **V2b:** the same for the Chronicle manuscripts against the composite
  Chronicle, at least 95%.
* **V3:** as B4, with change 3.

## The claims

**C1-C6 are B4's, word for word.** Each claim's outcome is confirmed,
consistent not pinned, contradicted, or not dated, every year conditional
on the 763 eclipse.

## Unit count

Made by `b5 --count`, the run's own code, on the pinned data. Its output
has sha256
`da5249f9174ece9fa96dd1fb0f78e1c39b44d473a0b422e031bfb3a563c6483c`, saved as
`~/research-assets-tier-b/oracc/b5-unit-count-2026-12-05.txt`.

* **List:** 262 year lines.
* **V2a:** 830 candidate pairs, 817 with both names in the List. The 95% bar
  needs 777 adjacent.
* **V2b:** 252 candidate pairs, 247 with both names in the Chronicle. The
  bar needs 235 adjacent.
* **Calibration pairs under change 3** (the count only):
  * Shalmaneser III: 11;
  * Tiglath-pileser III: 3;
  * Sargon II: 7;
  * every other king: 0.
* **Texts with an R2 date:**
  * Shalmaneser III: 5 of 131;
  * Sennacherib: 11 of 261;
  * no other king has any.
* **Texts naming each event's person or place:**
  * E1: 1;
  * E2: 5;
  * E3: 1;
  * E4: 6;
  * E5: 9, of which the events table reads the 4 it fixes;
  * E7: 17.

There is no power gate: no claim is a statistical test.

## Already seen, before this was written

Everything in B4's registration, run and result note:

* V1's pass;
* V2's pooled rate, on both B4's code (1,094 pairs, 94.4%) and its
  registered count (746 pairs, 94.9%);
* V3's pairs for every king;
* the event years and ranges B4's run printed;
* the reign brackets with their sources.

Not seen: any per-family V2 rate, and any offset under change 3.

## The strongest case against the design

* **The claims are not blind.** See the first section.
* **The split is a second try at the same bar on the same data.** It is
  argued from the design: B4 compared one text's manuscripts with another
  text. But it follows a near miss, and a reader may discount a pass for
  that.
* **V2b's composite is the Chronicle itself,** which Millard built partly
  from these manuscripts. As with V1, a pass shows consistency, not
  correctness.
* **Change 3 can leave a king with no calibration,** which sends his
  palû-dated events to the wider R4 reign. That is conservative, and it
  widens results.

## Not shown, whatever happens

As B4:

* the fall of Nineveh (612);
* any year outside the List's span;
* any reading of Kings' theology or of Jonah.

## Completion (2026-12-05)

**No-answer: the answer was not computed.** V1 passed (262 of 262 year
lines). V2a failed: the List manuscripts agree with the List on 766 of 817
found pairs (93.8%). V2b failed: the Chronicle manuscripts agree with the
Chronicle on 234 of 247 (94.7%). The bar is 95% for each, so no claim is
read. Result:
[`../results/B5-assyrian-eponym-dates-split-2026-12-05.md`](../results/B5-assyrian-eponym-dates-split-2026-12-05.md).
