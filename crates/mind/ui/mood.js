// A readable gloss for the seven VADUGWI bytes, for display only.
// Bands are deliberately broad: this is an interpretation of the current
// coordinates, not an emotion classifier or a claim about why they arose.
const moodReading = (coord) => {
  if (!Array.isArray(coord) || coord.length !== 7 || coord.some(x => !Number.isInteger(x) || x<0 || x>255)) {
    return { label: "Unknown", explanation: "A complete seven-axis reading is not available." };
  }

  const [v, a, d, u, g, w, i] = coord.slice(0, 7).map(Number);

  // 96–160 is a broad near-center band for the six axes centered at 128.
  // Urgency starts at 0, so 0–63 means little pressure, not a low mood.
  const near = (n, low, high, below, middle, above) =>
    n < low ? `${below} (<${low})` : n > high ? `${above} (>${high})` : `${middle} (${low}–${high})`;
  const cues = [
    `valence V ${v} · ${near(v, 96, 160, "negative", "near neutral", "positive")}`,
    `arousal A ${a} · ${near(a, 96, 160, "low activation", "midrange activation", "high activation")}`,
    `dominance D ${d} · ${near(d, 96, 160, "low agency", "balanced agency", "strong agency")}`,
    `urgency U ${u} · ${u < 64 ? "little time pressure (<64)" : u > 160 ? "high time pressure (>160)" : "some time pressure (64–160)"}`,
    `gravity G ${g} · ${near(g, 96, 160, "heavy", "grounded", "light")}`,
    `self-worth W ${w} · ${near(w, 96, 160, "strained", "steady", "strong")}`,
    `intent I ${i} · ${i < 80 ? "withdrawal-leaning (<80)" : i > 176 ? "connection/control-leaning (>176)" : "deflecting or neutral (80–176)"}`,
  ];

  // Composite labels follow the engine's axis meanings and the README's
  // examples: anger tends toward negative/high-energy/high-agency/urgent;
  // worry toward negative/high-energy/low-agency/urgent. Gravity and worth
  // remain in the explanation rather than deciding those labels by themselves.
  let label = "Mixed";
  if (v < 96 && a > 160 && d > 160 && u > 128) {
    label = "Angry";
  } else if (v < 112 && a > 144 && d < 112 && u > 128) {
    label = "Worried";
  } else if (v < 112 && a < 136 && d < 112 && g < 112 && w < 128) {
    label = "Subdued";
  } else if (a < 96 && v >= 96 && d >= 96 && u < 160 && w >= 96) {
    label = "Calm";
  } else if (v >= 96 && v <= 160 && a <= 160 && d >= 96 && u < 128 && g >= 80 && g <= 176 && w >= 96) {
    label = "Settled";
  } else if (v > 160 && w >= 128 && a <= 160 && u < 160) {
    label = "Upbeat";
  } else if (v < 96 && a > 160) {
    label = "Tense";
  } else if (i < 80 && w < 112) {
    label = "Withdrawn";
  } else if (a > 160) {
    label = "Energized";
  }

  return {
    label,
    explanation: `${cues.join("\n")}. The label is a broad reading of their combination. These coordinates do not identify a cause or a certain emotion.`,
  };
};
