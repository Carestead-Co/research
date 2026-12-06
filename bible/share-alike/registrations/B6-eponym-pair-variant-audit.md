# Track B6: what the eponym manuscripts' non-adjacent pairs are: gaps in a shared order, or a different order (eponym-pair-variant-audit)

Pre-registered 2026-12-05. After the merge, any change is a dated pre-run
amendment, written before the first run. No amendment may change a rule, a
bar or a claim.

Tier B track 6. Its registration, code, run and result note live in this
repository only, under the share-alike tier's firewall. The owner ordered it
on 2026-12-05 ("register a variant-audit track for the mismatched pairs").

## Why this track

* **B4 and B5 failed their manuscript gate.** In B5, the Eponym List
  manuscripts agree with Millard's composite List on 766 of 817 adjacent
  name pairs (93.8%). The Chronicle manuscripts agree with the composite
  Chronicle on 234 of 247 (94.7%). The bar was 95% for each.
* **What a non-adjacent pair means is open.** Two neighbouring names in a
  manuscript that are not neighbours in the composite could mean two very
  different things:
  * **a gap in a shared order:** the copy omits or loses years the
    composite has, which is harmless to a year count built from all copies;
  * **a different order:** the copy puts eponyms in another sequence, which
    would challenge the composite's order and every year counted from it.
* **B6 asks which.** It makes no claim about any event's date.

B5's result note ruled out a third run of the same adjacency bar. B6 is a
different test of a different question, with its own bars, set below
without reading any pair's class.

## What it would take

**What must be shown.** For the composite's order to stand against its
manuscripts, the non-adjacent pairs must be overwhelmingly gaps (the second
name comes later in the composite than the first), and pairs in the
opposite order must be rare among all the pairs the manuscripts give.

**The counter-readings to account for.**

* **Repeats.** A name may follow itself, because a scribe repeated it or
  because one eponym held office twice. Such a pair is classed apart, never
  counted as a gap or an inversion.
* **Homonyms.** An eponym name that occurs more than once in the composite
  gives several possible positions. A pair is a gap if **any** combination of
  positions puts the second name later, and an inversion only if **none**
  does. That reads homonyms in the composite's favour, so a measured
  inversion rate is a lower bound.
* **A displaced gap.** If a skipped name appears elsewhere in the same
  manuscript, the copy may simply have the line in another place. That is
  classed apart from a plain omission.
* **What this cannot show.** Whether the composite's order is right. A copy
  and the composite can share an error. That needs an independent source,
  such as a Babylonian chronicle or the eclipse astronomy. B6 leaves it.

**Which obligations this track meets.** The manuscript side of the order
question. It leaves the anchor and every event date.

## The data and the code

The data is B4's five pinned bundles and 802 pinned files
([`../manifest.toml`](../manifest.toml), `code/carestead-research/b4-files.tsv`),
unchanged. The code is `code/carestead-research/src/b6.rs` and
`src/bin/b6.rs`, reading the corpus through B4's `load`. It is run as
`b6 ~/research-assets-tier-b/oracc/2026-12-05`. Its unit tests use synthetic
lines only.

## Units and rules, fixed now

**Pairs.** These are exactly B5's (V2a and V2b):

* a candidate is two consecutive lines of a manuscript whose first word
  ORACC tags as a personal or royal name (`PN` or `RN`);
* a pair is **found** when both names are in its family's composite: the
  List manuscripts (`SAAS 2 A..`) against the composite List, and the
  Chronicle manuscripts (`SAAS 2 B..`) against the composite Chronicle;
* a found pair is **adjacent** when some occurrence of the second name is
  the composite year line right after some occurrence of the first;
* **B6 classifies every found pair that is not adjacent.**

A composite's positions are its year lines (lines whose label has no letter
suffix), numbered in order. A name's positions are the year lines whose
first name (`PN` or `RN`) it is.

**Classes,** applied in this order, so each pair gets exactly one:

* **REPEAT:** the two names are the same citation form.
* **A skip,** when some position of the first name, i, and some position of
  the second, j, have j > i + 1. The combination with the smallest gap
  j - i is taken. The skipped names are the first names of year lines i+1
  to j-1. A skip is one of two kinds:
  * **DISPLACE:** at least one skipped name is the first name of some line
    of the same manuscript;
  * **OMIT:** none is.
* **INVERT:** no position of the second name is after any position of the
  first.

## V: validation, read first. If either fails, no claim is read.

* **V0:** the run's units equal the registered unit count exactly. In
  candidates, found and non-adjacent pairs, the List manuscripts give
  (830, 817, 51) and the Chronicle manuscripts (252, 247, 13).
* **V1:** every non-adjacent pair has exactly one class.

## The claims

Each claim is pooled over both families. Each is shown or not shown.

* **C1 (the mismatches are gaps):** OMIT + DISPLACE are at least 90% of the
  non-adjacent pairs: at least 58 of 64.
* **C2 (the order holds):** INVERT is at most 1% of all found pairs: at most
  10 of 1,064.

**Why these bars.**

* **C1's 90%** is "nine in ten": the plain meaning of "the mismatches are
  overwhelmingly gaps".
* **C2's 1%** is the rate at which a contrary order would still leave the
  composite supported by about 99 pairs in 100.

Both bars are set before any class is computed. Neither is derived from
B4's or B5's rates: those count adjacency, not direction.

A claim that misses its bar is **not shown**, nothing more.

## Descriptive (decides nothing)

* **D1:** classes per family.
* **D2:** the distribution of gap sizes among skips.
* **D3:** every non-adjacent pair, by manuscript, with its two names, class
  and gap, so a reader can check each one against the edition.

## Unit count

Made by `b6 --count`, which reads no class. Its output has sha256
`b2d4a0c98f40d92a4e6907ce1f350d13532af580d6f6572b34ec1d4df061a86c`, saved as
`~/research-assets-tier-b/oracc/b6-unit-count-2026-12-05.txt`.

* **List manuscripts:** 830 candidate pairs, 817 found, 51 non-adjacent.
* **Chronicle manuscripts:** 252 candidate pairs, 247 found, 13
  non-adjacent.

**For C1, 64 non-adjacent pairs.** At 64 units, each pair is about 1.6
points of share, and the bar needs 58. **For C2, 1,064 found pairs,** and
the bar allows 10 inversions. There is no power gate: neither claim is a
statistical test against a null. Each is a count against a fixed bar.

## Already seen, before this was written

* Everything in B4's and B5's registrations, runs and result notes,
  including each family's adjacency counts (the 51 and 13 non-adjacent
  pairs above).
* **No non-adjacent pair has been listed, read or classified.** The
  classifier's only runs have been on synthetic lines in its unit tests.

## The strongest case against the design

* **The first word of a line is not always its eponym.** A broken line, or a
  Chronicle line that opens with a king's name in an event, can put a name in
  the eponym's place. Such a pair can land in any class. D3 lists every pair
  so a reader can find them, but the claims do not exclude them.
* **The homonym rule favours the composite.** C2's inversion count is a
  lower bound.
* **The composite was built from these manuscripts.** A shared order is
  partly expected by construction, so C2 shows consistency, not
  correctness.
* **64 pairs is small.** A handful of pairs moves C1 across its bar.

## Not shown, whatever happens

* Any event date.
* Whether the composite's order is right in absolute terms.
* The eclipse anchor.
* Anything about the book of Jonah beyond the edition's reliability.

## Completion (2026-12-05)

**Neither claim shown.** V0 and V1 passed. C1: OMIT + DISPLACE are 52 of
the 64 non-adjacent pairs (81.3%), bar 58. C2: INVERT is 12 of the 1,064
found pairs (1.1%), bar at most 10. Result:
[`../results/B6-eponym-pair-variant-audit-2026-12-05.md`](../results/B6-eponym-pair-variant-audit-2026-12-05.md).
