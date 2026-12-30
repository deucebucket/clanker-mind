# Keeping the public explanation current

Review /about with every release. When a change affects how Clanker answers, learns, remembers, trains, handles privacy or works between turns, or changes what visitors can inspect, update the explanation in crates/mind/ui/about.html in the same PR. Check the deployed behavior and keep unresolved limitations visible. Review major changes even if they are made outside the UI.

Put the newest shipped entry first in the timeline in crates/mind/ui/changes.html. Put offline results first under #lab, with supporting measurements in /tests. About reads both summaries from the matching release and reads version, training sources and measurements from /facts. Keep those values dynamic. Never promote a lab result by changing its label.

Verify with tools/check_about.py and tools/check_structure_dashboard.py on the test system against the built release. After deployment compare the public /about, /facts and /changes versions, the two summaries, links and privacy notice. Include evidence in the PR.

Review README.md with every change. Keep its capabilities, limits, privacy statements and reproduction steps consistent with About and the actual implementation. For a new view update tools/readme_screenshots.py and the image list in tools/refresh_readme.sh. The coordinator timer checks main every five minutes and renders the public About and word trace on the test system after deployment. Chat, Flow and phone must show a real live exchange. For each new release, use tools/readme_screenshots.py --visitor Codex --out <temporary-directory> interactively on the test system. Speak naturally, follow up on what Clanker actually says and leave the replies intact. Never substitute a test bank, scripted dialogue, another visitor’s history, an owner profile or replayed responses. Inspect the images, copy the three conversation PNGs and CHAT_VERSION into docs, and update the README caption with the exchange. A documentation-only change with an unchanged running build can retain its real exchange. Verify the published versions and screenshots on readme-screenshots after merging.

Keep machine names, private directory layouts, local usernames and internal addresses out of all public materials, including screenshots, commit messages, issues and pull requests. Use private environment configuration for deployment details. Describe the method and resources used in test reports.

## Versioning the Lambek–VADUGWI guide

When a change adopts, revises or rejects part of the architecture, update docs/lambek-vadugwi.md and its version history. Separate live behavior, offline measurements and proposals. Cite the tested revisions, include counterexamples and update the README and research brief links. Publish matching versioned Markdown and PDF copies and refresh the research packet in the project’s Drive folder. Retain earlier versions and keep private source links out of public files.
