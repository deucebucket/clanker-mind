---
title: Clanker Mind
emoji: 🧠
colorFrom: indigo
colorTo: pink
sdk: docker
app_port: 7860
short_description: A mind you can watch think. No language model.
---

# Clanker, thinking out loud

Say something and watch what happens to it. The mind reads how your words
feel on seven scales (VADUGWI), sorts each word into its class, updates its
picture of you and its own mood, lets your words wake other words, builds
drafts one word at a time from what tends to answer what, reads its own
drafts and says the one that fits best.

There is no language model here. It is a deterministic engine plus a store
of words, their weights, their classes and how they felt. It builds replies from learned word order. Replies can sound rough.
When private review is enabled, the server keeps messages and candidate
replies for the owner for up to 90 days. They stay separate from learning.

This is a shared public demo and everyone teaches the same mind. Your words
can turn up in what it says to other people, so do not type anything private.

It learned how people answer each other from the SODA (CC BY 4.0) and
PersonaChat conversation sets.
