# Finding an old experiment

The [work log](../WORKLOG.md) records results, including failed comparisons. Use the links below to open the **offline source** at a fixed revision. These snapshots preserve the code as it was tested. Some contain older explanations. Use the [research brief](context-research-brief.md) for the current project guides.

## 30 December 2026

| Area | Source tree | Archive tag suffix |
| --- | --- | --- |
| Feedback and context | [1794a56d](https://github.com/deucebucket/clanker-mind/tree/1794a56d152f5c900684f9abc91f3430dc256e0b) | `context-votes-4` |
| Idle focus | [dd8a1cf9](https://github.com/deucebucket/clanker-mind/tree/dd8a1cf9e393219d589cc56eeccf8fe7fac4161d) | `idle-focus-101` |
| Operand order | [f08ad926](https://github.com/deucebucket/clanker-mind/tree/f08ad9266d85dedacec0ea9f0622839bd241408c) | `operand-order-55` |
| Question coverage, topic binding and draft selection | [4833d5b4](https://github.com/deucebucket/clanker-mind/tree/4833d5b4b8ea02b703dbb9fb63782e2c2fd42e39) | `question-coverage` |
| Rest schedules and reviewed word roles | [4a0776c2](https://github.com/deucebucket/clanker-mind/tree/4a0776c2f971a9b6774a9219db38db4fddfc7c7e) | `predicate-school` |
| Fixed-budget topic search | [01e912bf](https://github.com/deucebucket/clanker-mind/tree/01e912bf9b5528eeffa42a8aff2c76f89db06e70) | `reserved-topic` |
| Resuming an idle thread | [3529c063](https://github.com/deucebucket/clanker-mind/tree/3529c0632289424bdc8b20940e7e4461a14bb604) | `resume-thread-66` |
| Word web recall | [c61fd266](https://github.com/deucebucket/clanker-mind/tree/c61fd266bd24cc92535d2a738531fc28decaef53) | `web-recall-20261229` |
| Question scope | [75a34167](https://github.com/deucebucket/clanker-mind/tree/75a34167715e48b6ebbd3323938b3c338f4dc301) | `question-scope-62` |

Each suffix follows `archive/trials-20261230/`. The [index](trial-tags.tsv) lists the full commit, original branch and annotated tag. A branch can move or disappear while the tag still preserves the commit and its ancestors. Tags can also be deleted. Keep an independent recovery copy.

For example, compare the [binding checks](https://github.com/deucebucket/clanker-mind/blob/4833d5b4b8ea02b703dbb9fb63782e2c2fd42e39/tools/check_topic_binding.py) with the [generated answer audit](https://github.com/deucebucket/clanker-mind/blob/4833d5b4b8ea02b703dbb9fb63782e2c2fd42e39/tools/audit_topic_route.py). Retrieving the intended topic can still produce a bad answer. See [#210](https://github.com/deucebucket/clanker-mind/issues/210) for the comparison. The archive contains source code. Exact behavioral reproduction can also require the original frozen weights.

To open the source in a separate directory from a clone, run

```sh
git fetch origin 'refs/tags/archive/*:refs/tags/archive/*'
git worktree add --detach ../trial-inspection refs/tags/archive/trials-20261230/question-coverage
```

## Before retiring a branch

1. Fetch without pruning. Run `python3 tools/check_trial_archive.py` from a full clone. Include any additional branch names as arguments, for example `python3 tools/check_trial_archive.py fix/question-scope-62`. The check compares local and remote experiment branches and indexed branches against remote main and the indexed tag histories. Missing evidence needs investigation.
2. Inspect every worktree for staged, unstaged and untracked work. Check stashes, local branches and pull requests separately. A passing tag check covers committed trial history only. It cannot prevent a deletion on GitHub.
3. For new public work, review the source and history for privacy, publish a new dated annotated tag, append the exact revision to the index and link the result here. Preserve earlier tags. Keep private material in an access-controlled backup and test restoration separately.
4. Run the check again and verify the tag from an empty repository. Record the outcome on the issue before cleanup. A failed test is still evidence worth keeping.
