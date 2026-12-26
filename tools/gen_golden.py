#!/usr/bin/env python3
"""Regenerate golden/ from the Python V8 engine.

Inputs come from SplitMix64 streams that crates/testkit reproduces, so the
golden files carry only FNV-1a hashes of the Python outputs (plus one explicit
edge grid for debugging a mismatch).

    python3 tools/gen_golden.py
"""
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "clanker"))

from engine.shared import VADUG  # noqa: E402
from engine.solver import optimal_b_temperature, solve_for_b_range, state_transition  # noqa: E402
from engine.zones import ZONES  # noqa: E402

MASK = (1 << 64) - 1
CHUNK = 4096
TRANSITION_STREAMS = [(0xC1A4_0001, 0.6, 640), (0xC1A4_0002, 0.5, 120),
                      (0xC1A4_0003, 0.75, 120), (0xC1A4_0004, 0.3, 120)]
SOLVER_SEED, SOLVER_STATES, SOLVER_CHUNK = 0xC1A4_0010, 2000, 100
EDGE_V = [0, 1, 124, 125, 126, 127, 128, 129, 134, 135, 136, 254, 255]
EDGE_I = [0, 1, 39, 40, 41, 59, 60, 61, 119, 120, 121, 127, 128, 129, 154, 155, 156,
          199, 200, 201, 254, 255]
EDGE_D = [0, 127, 128, 129, 255]
EDGE_A = [(128, 128, 128, 0, 128, 128, 128), (22, 174, 41, 76, 51, 15, 19),
          (240, 220, 200, 0, 220, 200, 192), (0, 255, 0, 255, 0, 0, 255)]


class SplitMix64:
    def __init__(self, seed):
        self.state = seed & MASK

    def next_u64(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return z ^ (z >> 31)

    def bytes7(self):
        z = self.next_u64()
        return [(z >> (8 * j)) & 0xFF for j in range(7)]


def fnv(data, h=0xCBF29CE484222325):
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & MASK
    return h


def vec(c):
    return [c.v, c.a, c.d, c.u, c.g, c.w, c.i]


def transitions(out_dir):
    with open(os.path.join(out_dir, "legacy_transition.txt"), "w") as f:
        f.write("# stream <seed> <a_weight> <chunks>, then one FNV-1a64 per 4096-case chunk\n")
        for seed, weight, chunks in TRANSITION_STREAMS:
            rng = SplitMix64(seed)
            f.write(f"stream {seed} {weight!r} {chunks}\n")
            for _ in range(chunks):
                buf = bytearray()
                for _ in range(CHUNK):
                    a = VADUG(*rng.bytes7())
                    b = VADUG(*rng.bytes7())
                    buf.extend(vec(state_transition(a, b, weight)))
                f.write(f"{fnv(buf):016x}\n")


def edges(out_dir):
    with open(os.path.join(out_dir, "legacy_transition_edges.txt"), "w") as f:
        f.write("# a(7) b(7) c(7), a_weight 0.6: every branch boundary of state_transition\n")
        for a in EDGE_A:
            for bv in EDGE_V:
                for bi in EDGE_I:
                    for bd in EDGE_D:
                        b = (bv, 128, bd, 0, 128, 128, bi)
                        c = vec(state_transition(VADUG(*a), VADUG(*b)))
                        f.write(" ".join(map(str, [*a, *b, *c])) + "\n")


def solver(out_dir):
    rng = SplitMix64(SOLVER_SEED)
    names = list(ZONES)
    with open(os.path.join(out_dir, "legacy_solver.txt"), "w") as f:
        f.write(f"# seed {SOLVER_SEED}, {SOLVER_STATES} states, zones in table order; "
                f"one FNV-1a64 per {SOLVER_CHUNK} states\n")
        f.write("zones " + " ".join(names) + "\n")
        for _ in range(SOLVER_STATES // SOLVER_CHUNK):
            buf = bytearray()
            for _ in range(SOLVER_CHUNK):
                a = VADUG(*rng.bytes7())
                for name in names:
                    for steps in (100, 256):
                        ranges = solve_for_b_range(a, name, steps)
                        buf.append(len(ranges))
                        for lo, hi in ranges:
                            buf.extend((lo, hi))
                    best = optimal_b_temperature(a, name)
                    buf.extend((0, 0) if best is None else (1, best))
            f.write(f"{fnv(buf):016x}\n")


if __name__ == "__main__":
    out = os.path.join(ROOT, "golden")
    os.makedirs(out, exist_ok=True)
    edges(out)
    transitions(out)
    solver(out)
    print("golden written to", out)
