# Who did what?

Joachim Lambek, “[The Mathematics of Sentence Structure](https://doi.org/10.1080/00029890.1958.11989160),” *The American Mathematical Monthly* **65**(3), March 1958, pp. 154–170. See §§2–3, pp. 155–158 for directional types and examples, and §5, pp. 160–161 for competing analyses and coordination.

Lambek describes how the types of neighbouring expressions combine. In §3, a verb can take a noun on its right and produce a predicate. That predicate needs a subject on its left. Section 5 considers competing assignments and a conjunction joining two expressions of like type. A successful grouping can still express a false or implausible idea.

## A small example

Let `n` be a noun phrase and `s` a sentence. In a transitive reading the type of an action is `(n\s)/n`. The slash points toward its missing object. With that object supplied the remaining `n\s` needs a subject to its left.

| Input | Structure |
|---|---|
| Jerry and Sam repaired the bike. | Two names occupy one subject position and share a predicate. |
| Jerry repaired the bike and Sam painted the tank. | Two complete clauses keep their own actor, action and object. |
| Jerry repaired. | A transitive-only reading still needs an object. A different learned usage could permit this ending. |

These examples illustrate the calculation. The lab stores counts of observed uses of individual action words. It tries adjacent groupings and retains token positions for the current computation. Those transient bindings never become a fact about a person. A structural test cannot decide whether a speaker asserted, denied, questioned or imagined the result.

## What we added and what failed

Clanker's observation counts, parser inputs, role comparisons and tests are our experiments. This implements a limited application and coordination fragment of Lambek's work. It does not implement his complete calculus. The existing voice and VADUGWI judge remain unchanged.

In [the first trial](https://github.com/deucebucket/clanker-mind/issues/85) both frozen development banks passed 331 of 333 positive structural tests. Of those tests, 320 reused two verbs in different assignments. An embedded clause could not be resolved and a modifier displaced an actor. Eight controls produced no roles. A question and an ambiguous coordination were recorded separately.

Reproduce on [the experimental revision](https://github.com/deucebucket/clanker-mind/tree/4a87070) with a development bank. The test harness keeps its synthetic examples outside the learned weights.

```sh
cargo build --release --example equations
python3 tools/check_equations.py target/release/examples/equations FROZEN.words
```

The next test is whether a correction changes an actual answer while preserving unrelated facts. See [the testing dashboard](https://clanker.deucebucket.com/tests#structure).
