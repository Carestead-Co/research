# Track B2: parallel fields in held-out poetry (Song of Songs and Lamentations, poetry only)

**Status: run 2026-11-27, V FAILED (V0: the held-out poetry joined 88.7% of
content tokens, bar 90%), so F1, F3 and F4' are not read.** Result:
[`../results/B2-parallel-fields-held-out-poetry-2026-11-27.md`](../results/B2-parallel-fields-held-out-poetry-2026-11-27.md).
Pre-registered 2026-11-27 (owner accepted defaults); the text below is the registration as merged, true when written, before any held-out byte was read.
No byte of the held-out books' TAHOT or SDBH data has been read. After the
merge, a change is a dated pre-run amendment, written before the first run,
and none may change a bar, a cutoff, a seed or a claim.

Tier B track 2. Its registration, code, run and result note live in this
repository only (Carestead's Tier B admission ruling, firewall rule 3).

## Why this track, and why on other books

[B1](B1-parallel-fields.md) failed validation: prose joined 88.3% of its
content tokens to SDBH, under the 90% bar
([result](https://github.com/Carestead-Co/research/pull/6)). Poetry joined
92.9% and passed. So the one follow-up B1 leaves open is a design that does
not need prose's fields: poetry against its own nulls.

It cannot be run on B1's poetry. B1's report printed every claim's statistic
before its gate closed them (Psalms, Proverbs and Job: real field score 0.508
against a null 0.101, and the rest). A "poetry-only" registration on those
verses would be written knowing its answer. So B2 reads only poetry no track
of this tier has read: **the Song of Songs and Lamentations**, both poetry
throughout and both outside B1's and Carestead's track 36's text. That makes
B2 a blind replication of B1's poetry-only claims on new text, not a re-read.

**What was seen before this was written.** Everything in B1's registration,
amendment and result, including its printed statistics for Psalms, Proverbs
and Job and its join rates by book. Nothing of the Song of Songs or
Lamentations: no TAHOT row of either was parsed and no SDBH reference to
either was counted. V1 is a property of the dictionary, not of the text, and
B1 measured it (22 of 30); B2 re-runs it and its result is known.

## The data and the code

As B1: SDBH v0.9.4 (the three files pinned in [`../manifest.toml`](../manifest.toml)),
TAHOT at STEPBible-Data commit `aca7d691414e00b0d669157d98bfd68195e64e1e`
(the Job-Sng file for the Song, the Isa-Mal file for Lamentations), and
`code/carestead-research` (B1's module). The join is by position only, by the
rule below, which is B1's.

## The join rule, stated in full

This is B1's pre-run amendment 1, items 1 and 7, restated so this track
stands on its own text. SDBH numbers Scripture in the Hebrew versification,
and its books in canonical order (`001` Genesis). A reference is
`BBBCCCVVVSSWWW` with an even word number `WWW`; any note marker after the 14
digits is ignored. Take a Hebrew verse's main TAHOT words (its `L` and `Q`
rows, else its `R` rows) in TAHOT word order, across English verse
boundaries. Read each word's morphology codes in order, after the language
letter, split on `/`, with an empty code (the `//` of a two-word Qere)
dropped. Skip every code beginning `S` (pronoun, directional and paragogic
suffixes), and number the rest 1, 2, 3 and on through the Hebrew verse. A
maqqef-joined word is its own TAHOT row and is numbered like any other. The
morpheme numbered k names the SDBH senses whose reference is its book, Hebrew
chapter and verse, and word `2k`. A Strong's number "agrees" with an entry
when one of the entry's `StrongCodes`, cut to `H` and four digits (`H0835b`
is `H0835`), equals the token's base Strong's number; `A` codes match
nothing.

## Text and units

* **Poetry:** the Song of Songs and Lamentations, every verse. Both are in
  the prose accent system, so a verse's main divider is atnach (track 25's
  prose rule): exactly one atnach, both halves non-empty.
* No prose group.
* Grammar profiles, content tokens, fields (the most specific domain), the
  score `f(v, w)`, the verses left out for colliding TAHOT ids, and the donor
  pools (same book, another chapter, B length matched, widened to at least 5)
  are B1's, unchanged. Chapters are the bootstrap unit.
* **Seed:** 20261128. **Draws, in order:** the placebo donors (Song, then
  Lamentations, in text order); 9,999 replicates; then the F3 and F4
  bootstraps, in that order, 9,999 replicates each.

## V: validation, read first. If any part fails, the claims are not read.

* **V0:** at least 90% of the held-out poetry's content tokens join to an
  SDBH sense (B1's bar, unchanged).
* **V1:** at least 20 of track 36's 30 classic pairs share a field (B1's,
  unchanged; known to hold).
* **V2:** the placebo's unadjusted p (the placebo B halves scored against
  the replicates) is at least 0.001.

## The claims

* **F1 (fields stand opposite):** the mean real `f(v, v)` exceeds the
  mismatched-halves null. `p = (1 + #{null >= T}) / 10,000`.
* **F3 (more than the next line):** over verses whose next verse in the
  chapter also splits cleanly, the summed `f(v, v)` exceeds the summed
  `f(v, v+1)`. Chapter bootstrap; wrong side at or below 0.
* **F4' (grammar and fields together, against the placebo):** a verse's real
  halves are **parallel** when the grammatical similarity exceeds the 90th
  centile of its own donor similarities AND the field score exceeds the 90th
  centile of its own donor field scores (B1's definition and quantile). The
  real parallel share exceeds the share of verses whose placebo B half,
  judged against the same two centiles, is parallel. Chapter bootstrap of the
  difference; wrong side at or below 0. This replaces B1's prose comparison:
  the placebo half is a B half the A half was not written beside.

F1, F3 and F4' are Holm-adjusted together (`kernel::v1::holm`) and each
passes strictly below 0.001. A claim that misses is **not shown**, nothing
more. The track stands only if V passes.

## Descriptive (decides nothing)

* D1: the join by book; the Strong's agreement share among joined tokens (as
  B1's D5); the verses left out.
* D2: F1 and F4' at coarser domain levels and at the lemma level (B1's
  switches).
* D3: per book: verses, mean real and expected field score, lift, parallel
  share.
* D4: B2's statistics beside B1's printed poetry figures (which decide
  nothing in B1), to show whether the held-out books look like Psalms,
  Proverbs and Job.

## What this track cannot show

B1's list, and two more. **The lens's "wrong if"** names prose, and B2 has
none, so B2 cannot test the lens as stated; F4' tests its spirit against a
null half instead. **Size:** the two books hold about 270 verses. A miss on a
small text is weaker than a miss on a large one, and is still only "not
shown".

## Output

A result note in [`../results/`](../results/), CC BY-SA 4.0, with B1's
credit lines. Aggregates, domain names and Strong's numbers only.
