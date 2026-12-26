FROM rust:1-slim AS build
WORKDIR /src
COPY rust/Cargo.toml rust/Cargo.lock ./
COPY rust/crates ./crates
RUN cargo build --release -p clanker-mind --bin clanker-mind

FROM python:3.12-slim
RUN useradd -m -u 1000 user
WORKDIR /app
COPY --from=build /src/target/release/clanker-mind /usr/local/bin/clanker-mind
COPY engine ./engine
# Both are left out where the mind is already at /data.
COPY README.md taught.* ./
USER user
EXPOSE 7860
# SPACE_HOST: every name the page answers to, the public one first.
# OWNER_AT: private names by which the owner may fetch the rating key.
# VISITOR_ADDRESS: the header in which a trusted proxy puts visitors' addresses.
# The mind lives on the container's own disk: it starts again from what it
# was taught each time the server restarts, unless a volume is at /data.
CMD ["sh", "-c", "d=/tmp; [ -w /data ] && d=/data; [ -e $d/mind.words ] || { cp /app/taught.from $d/mind.from && cp /app/taught.words $d/mind.words; } || exit 1; exec clanker-mind $d/mind.words --repo /app --port 7860 --log $d/chats --rate $d --public \"$SPACE_HOST\" ${OWNER_AT:+--owner-at \"$OWNER_AT\"} ${VISITOR_ADDRESS:+--visitor-address \"$VISITOR_ADDRESS\"}"]
