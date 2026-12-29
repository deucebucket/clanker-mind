# Keeping the public explanation current

Review /about with every release. When a change affects how Clanker answers, learns, remembers, trains, handles privacy or works between turns, or changes what visitors can inspect, update the explanation in crates/mind/ui/about.html in the same PR. Check the deployed behavior and keep unresolved limitations visible. Review major changes even if they are made outside the UI.

Put the newest shipped entry first in the timeline in crates/mind/ui/changes.html. Put offline results first under #lab, with supporting measurements in /tests. About reads both summaries from the matching release and reads version, training sources and measurements from /facts. Keep those values dynamic. Never promote a lab result by changing its label.

Verify with tools/check_about.py and tools/check_structure_dashboard.py on the test system against the built release. After deployment compare the public /about, /facts and /changes versions, the two summaries, links and privacy notice. Include evidence in the PR.

Review README.md with every change. Keep its capabilities, limits, privacy statements and reproduction steps consistent with About and the actual implementation. For a new view update tools/readme_screenshots.py and the image list in tools/refresh_readme.sh. The coordinator timer checks main every five minutes, renders a fresh disposable mind on the test system when main changes and publishes five PNG files and their source revision to readme-screenshots. Verify the timer and README images after merging. Never use a visitor profile, private transcript, owner key or live weight file in these captures.
