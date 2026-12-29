# VADUGWI

**How Clanker reads a message, carries a mood and weighs a reply**

Clanker Mind  ·  29 December 2026  ·  Implementation reference

Say **“I love you.”** The sentence engine reads it twice. The first pass estimates the feeling expressed by the speaker. The second estimates how the same words land on the person being addressed. Clanker then combines that second reading with its own previous state.

| What we measured | V | A | D | U | G | W | I |
|---|---:|---:|---:|---:|---:|---:|---:|
| Words from the speaker’s side | 196 | 144 | 144 | 0 | 160 | 184 | 170 |
| Same words from the listener’s side | 203 | 145 | 145 | 0 | 161 | 185 | 163 |
| Estimate of a new speaker after speaking | 155 | 134 | 134 | 0 | 141 | 150 | 145 |
| Clanker after hearing it from its default baseline | 172 | 135 | 144 | 0 | 150 | 153 | 128 |

All four rows describe one turn. The first two describe the message. The other two describe states that can carry into the next turn. Sections 4 and 9 work through the numbers.

**The important limit** is that several different sentences can produce the same seven numbers. There is no way to decode “who loved whom” from the vector alone. Clanker needs the words, their grammatical roles and evidence from the conversation to answer that question.

### How to use this guide

| Question | Sections |
|---|---|
| What do the seven numbers mean? | 1 |
| Where do word weights, context and direction enter? | 2–4 |
| How do sarcasm, intent and multiple sentences work? | 5–7 |
| How does one person affect another? | 8–9 |
| How do memory, ranking and feedback use the numbers? | 10–12 |
| What is experimental, and how can I reproduce the math? | 13–14 |

**Version boundary.** This guide follows [Clanker Mind a2682f0](https://github.com/deucebucket/clanker-mind/tree/a2682f0e5ac510d596cd271dd8d327111e44784d) and its pinned [V8 engine f021c82](https://github.com/deucebucket/clanker/tree/f021c8246e707b1310ff664d9d5a79e500dadc02/engine). Section 13 identifies newer lab work separately. The coefficients describe this particular program. They are not measurements of human psychology.

## 1. Read the seven numbers

The byte order is always **V A D U G W I**. Each coordinate is an integer from 0 to 255. The resting point is `R = (128,128,128,0,128,128,128)`.

| Axis | Lower end | Higher end | What to watch |
|---|---|---|---|
| V · Valence | Unpleasant | Pleasant | Which way does it feel? |
| A · Arousal | Quiet | Activated | Excitement and anger can both run high. |
| D · Dominance | Powerless | In control | Does the speaker have agency? |
| U · Urgency | No pressure | Immediate | Zero is rest. Even 128 is substantial. |
| G · Gravity | Heavy | Light | A lower number means more weight. |
| W · Self-worth | Diminished | Strong | Does it reflect on the self? |
| I · Intent | Withdrawal | Control | It passes through deflection, neutrality and connection. |

**Read combinations.** A high A says little about whether someone feels good. V helps distinguish excitement from distress. D can help separate feeling threatened from feeling in charge. The website assigns broad labels using the rules in section 12.

### Notation used throughout

`x[k]` means one axis of a vector. `abs` is magnitude. `clip(x,l,h)` keeps x inside the interval. `trunc` discards the fractional part toward zero. `Q` clips to 0…255 and rounds to the nearest integer, breaking exact ties toward the even number. `exp` and `ln` use base e. `tanh` compresses large displacements smoothly. All formulas use ordinary real arithmetic until a stated rounding or conversion.

```text
offset[k] = x[k] - R[k]
distance²(x,y,w) = sum over k of w[k] × (x[k] - y[k])²
distance = sqrt(distance²)
```

For **feeling distance**, use weights `(1,1,1,1,1,1,0)`. A change only in intent has zero distance here, yet intent can still change the effect on another person. For **seven-axis review error**, use `sqrt(sum((x[k]-y[k])²)/7)`. A 21-point difference on one axis gives 21 points of feeling distance if that axis counts, but about 7.94 points of seven-axis review error.

A seven-byte reading occupies 56 bits before surrounding records. It contains no word positions, owner, truth value, timestamp or certainty field. A reading of 128 on V can mean weak evidence or strong opposing evidence that canceled.

## 2. Turn words into forces

The V8 reader begins each sentence at rest. A vocabulary entry supplies five signed changes `f = (v,a,d,u,g)`. The reader derives W from self-involvement and computes I separately. At the pinned revision the combined table contains **8,218 keys**. Rated entries overwrite matching curated keys. These lookup values and the word associations learned from conversation have different jobs.

### Which word is being scored?

1. Normalize curly apostrophes, split on whitespace and handle recognized compounds, repeated letters and special uses. For example, certain uses of “killed it” collapse before individual scoring. Token positions can therefore differ from the visible word count.
2. Classify left to right, then attach both neighbor roles. Words can act as self references, other people, relations, negators, amplifiers, emotional words and other roles. The speaker pass treats first person as self. The listener pass moves those references to other and recognized second person references to self.
3. Reconsider the roles in context. A discourse “no” before an affirmation or self statement can become filler. Some negative adjectives immediately before a positive force of at least 20 become zero-force amplifiers. Some literal contexts zero a slang reading.
4. Resolve a force from the contextual override, then the vocabulary, then fuzzy recovery. Recovery tries repeated-letter reduction, text-speak mapping, internal-letter scrambling and stemming. General edit distance is disabled. A missing force skips the state update. A present zero vector can still move an earlier state toward rest.

**Phase** is a lexical category. Solid entries resist casual reinterpretation. Liquid entries can change sign. Other words default to gas. A listed casual marker, called a solvent in the code, can flip liquid forces with v below −5 to `(−v,a,abs(d),u,abs(g))`. This changes a reading for this context. It does not rewrite the dictionary.

### Register and scope

Let n be the number of roles. Count articles, third-person words, and past-like words ending in “ed” or matching was, were, had or been. The indicator brackets contribute 1 when true.

```text
observation = (articles + thirdPerson + 0.3 × pastLike) / max(n,1)
            + 0.1 × [no casual markers] + 0.2 × [literary verb present]
```

Instructional cues select factor 0.35 first. Casual cues, a detected exclamation ending or paired double quotes select 1 next. Otherwise a score of at least 0.5 with no first or second person, no casual markers and at least 10 roles selects literary factor 0.55. Everything else uses 1. Some tests inspect cleaned tokens, so punctuation may already be gone. Section 7 uses raw text for emphasis.

## 3. Calculate each word’s influence

For target j, start its coefficient c at 1. For each other role i use `h = 0.90^abs(i-j)`. Skip h below 0.1. This includes distances 1–21. Multiply c by `1 + m × h` for each applicable modifier. Negators only act forward.

| Neighbor | m | Exception |
|---|---:|---|
| Amplifier | +0.965 | Adjacent factor 1.8685 |
| Negator | −2.464 | Multiply m by 0.15 for listed resistant targets with attached force |
| Self reference | +0.466 | Adjacent factor 1.4194 |
| Hedge | −0.416 | Adjacent factor 0.6256 |
| Compressor | −0.301 | Zero against person roles |
| Casual register | varies | For attached force, use −2h for negative liquid, +0.4h for positive liquid, 0 for solid, +0.3h otherwise. Without attached force use 0. |

A negator that finds a strong positive v above 25 in the next three roles first reverses that word’s v and d, then becomes filler. A nearby listed communication verb can also consume the negator. Only remaining negators participate in the ordinary coefficient.

### Strong neighbors and relationships

When both forces are attached and an emotional neighbor has `abs(v_i) > 1.5 × abs(v_j)`, let e count intervening emotional roles. The ordinary distance cutoff still applies.

```text
pull = 0.90^(1+e) × min(0.15 × abs(v_i)/max(abs(v_j),1), 0.8)
negative neighbor → c ×= 1 - pull
positive neighbor → c ×= 1 + 0.5 × pull
```

For an attached target with v below −20, every nearby relation contributes another factor `1 + 0.3 × h × relationG/20`. Use `max(5, dictionary g)` or 20 if missing. If “the”, “a” or “an” precedes the relation, first use `trunc(0.3 × relationG)`. If the resulting c is negative and the attached target v is negative, halve c. Finally clip c to [−2.63, 2.63].

### Who acts on whom?

Choose the earliest strongest absolute valence of at least 10. Seek the closest person on each side. If the actor is missing, try noun heads. An unopposed self actor also becomes its own target. A strong other or relation actor can imply a self target at magnitude 25. Command compounds and short, strong unassigned utterances can infer a direction. Listener view reverses the command roles. This is a heuristic, so even an isolated adjective can acquire an implied actor.

## 4. Move the sentence state

Apply the following adjustments **in order**. The proximity coefficient uses the roles from section 3, while the update uses this adjusted force. Integer conversions here truncate toward zero.

1. Possession contributes only g, with a minimum of 5. At V ≥ 128 the reader skips certain near-zero filler, temporal, connector, amplifier and casual forces. Mark a present non-emotional force as plain before scaling if `abs(v) ≤ 8` and `abs(v)+abs(a)+abs(d)+abs(u) ≤ 16`.
2. Multiply v, a and d by the register factor. In literary mode also multiply by `1 − exp(−0.05 × abs(v))` using the original v. Truncate each. A counterfactual marker changes v above 10 to `trunc(−0.75v)`. Otherwise a past-trust marker halves v above 5 with truncation.
3. For an emotional force with `abs(v) ≥ 25`, inspect up to seven earlier positions. A person blocks mundane damping. If an eligible mundane subject has absolute gravity b below 15, scale v and a by `(b+1)/(b+0.04 × abs(v))` and truncate. An unknown subject can supply b = 0.
4. A recognized forced choice inverts positive v in its scope. In an absence scope with v below −10, multiply v, a and d by 0.2, 0.3 and 0.3 respectively and truncate. A qualifying “without” zeroes its own v, a and d.
5. Apply the following direction multipliers to the main force only. Truncate v and d. The sign comes from the resolved force, reversed when the flow is negated. All unlisted multipliers are 1.

| Direction | Sign | v | d | W coupling |
|---|---|---:|---:|---:|
| Other or relation toward self | − | 1.30 | 0.80 | 1.20 |
| Other or relation toward self | + | 1.10 | 1 | 0.90 |
| Self toward self | − | 1 | 0.85 | 1.50 |
| Self toward self | + | 1 | 1 | 0.70 |
| Self outward | − | 1 | 1.10 | 0.43 for explicit self hurting an explicit other or relation |
| Self outward | + | 1 | 1.05 | 1 |

Negation for direction scans from two positions before the actor, or the beginning if absent, up to the force. Certain negative subjects also count. This scan and proximity are separate operations. A step can affect both.

### The numerical update

Let S = 1.405, B = 0.557, and x be the state just before the word. Use the old A for every momentum calculation. Define `sgn0(z)` as −1 if z < 0 and +1 otherwise, including zero.

```text
p = min(1, (abs(v)+abs(a)+abs(d)+abs(u)+abs(g)) / 86.2)
if c < 0 and v < 0, multiply p by min(1, -c)

T[k] = 128 + S × c × f[k]       for V,A,D,G
P[k] = p × S × abs(f[k]) × sgn0(c × f[k])
T[U] = S × abs(c) × u           P[U] = p × S × abs(u)

m0 = B + 0.25 × (x[A]-128)/255
m[A] = m[D] = clip(m0, 0.30, 0.95)     m[U] = m[G] = B
m[V] = clip(m0 × bias, 0.30, 0.95)
```

Use bias 1.15 when V is below 128 and its target is higher than V. Use 0.90 when V is above 128 and its target is lower than V. Otherwise use 1. The target pulls the state partway toward the word. The direct push P adds a second movement in the force direction.

```text
spare[k] = (x[k] - R[k]) × (0.75 - m[k]) if plain, else 0
next[k] = m[k] × x[k] + (1-m[k]) × T[k] + P[k] + spare[k]
```

For W, require nonzero adjusted v and a self reference within four other positions, or explicit self involvement in the main flow. Let `b = 0.7 × W coupling`. Use the A momentum, target `128 + b × S × c × v`, push `b × P[V]` and no spare. Otherwise W stays put. I waits until section 6.

### Worked example · “I love you.”

The raw love force is `(40,10,10,0,20)`. The adjacent self gives c = 1.4194. The outward positive D multiplier gives `trunc(10 × 1.05) = 10`. Thus p = 80/86.2 and the V target is 207.77028. The first actual V movement is `0.443 × 79.77028 + (80/86.2) × 56.2`, taking V to **215.496** approximately. The final plain “you” leaves 75% of that deviation, giving **193.622**. W holds at **189.2472**. Coupling takes V to 205.70253 and saturation returns **196**. The displayed word trace rounds earlier than the underlying state.

## 5. Let sentence structure change the reading

The detector returns ordered matches. Each carries a pattern, confidence q, matched positions and weights b for V, A, D, U, G and W. A normal match adds `1.405 × q × b[k]` per axis. Order matters because some rules depend on the current state. Role-pair detectors normally search within five positions and use `0.90^distance`. Each detector has its own conditions and weights in [structures.py](https://github.com/deucebucket/clanker/blob/f021c8246e707b1310ff664d9d5a79e500dadc02/engine/structures.py).

Keep confidence above 0.3. Complexity `C = n/10 + 0.5 × commaEndingRoles + subordinators`. For sarcasm inversion, social nullity, directed positive, directed label and passive resignation, multiply q by 1 for C ≤ 3, otherwise `max(0.4,1/(1+0.3(C−3)))`, then apply the threshold again. Only commas surviving on role words count. Crisis-tier matches suppress mundane hyperbole. A grievance pattern listed in section 6 also suppresses rarity and mundane hyperbole.

### Exceptions to the ordinary V update

| Match | Replacement operation on V |
|---|---|
| Slang death humor | Sum matched dictionary v below −10 as L. If L < 0 add `1.9 × abs(L) × S × q`. Otherwise add `1.2 × (128−V) × q`. Raise W to at least 128. |
| Ambiguity hold | Move `0.85q` of the way from V toward W. |
| Recovery milestone | Add the ordinary V adjustment. |
| Hedged assessment | Add `1.3S` times the magnitude of the negative matched v sum, then the ordinary V adjustment. The extra W correction uses the negative **fifth** force components, which are g. |
| Positive-state reversal family | When V > 128 multiply the ordinary V adjustment by `1+(V−128)/50`. Rhetorical self-negation also scales its W adjustment once when W > 128. |
| Chopper split | If V > 128 and the subsequent v sum is negative, or zero with a following negator, subtract `1.5q(V−128)`. If V < 128 and that sum exceeds 10, add `0.4q(128−V)`. Otherwise leave V. |

Other axes receive their normal adjustments, subject to the W exceptions. The reversal family comprises sarcasm inversion, bravado, directed and excluded positive, grief loss, atmospheric grief, rhetorical self-negation, reported comfort, passive resignation, masking and the five grievance patterns.

Before the matches, if the earliest strongest raw v lies at or beyond `floor(n/2)` and has magnitude at least 20, add `0.3Sv` when V’s direction disagrees or `abs(V−128) < 0.3 × abs(v)`. After the matches, each recognized two- or three-word compound key with `abs(v) ≥ 25` adds `0.4Sv`. Then apply the separate sarcasm penalty below.

### Sarcasm has two paths

**Context penalty.** Without a solvent, a listed ironic opening, no detected amplifier, at least one negative force, at least as many negatives as positives and a negative total v set a penalty of −15. If that did not fire, a span of at most 15 words with a v ≥ 15 and another v ≤ −15 sets −12, again requiring no solvent. Multiply this penalty by S and add it once to V.

**Structure match.** A relation role blocks this detector. It does not by itself block the separate context penalty. For this detector, positive emotional forces start at 15 and negative ones are strictly below −15.

| Evidence | Feature value before combining |
|---|---|
| Mock praise | Ironic title plus praise 0.9, otherwise title plus competence noun 0.8, otherwise competence plus praise within a span of at most six roles 0.3 |
| Dismissive assent | Hollow affirmation and a distinct echo within two positions 0.85, or at least 0.8 for initial “what a” plus positive |
| Hostile permission | Hollow affirmation, permission verb and negative context 0.75 |
| Surface mismatch | Hollow affirmation, praise and mundane context 0.8, otherwise praise and mundane context in at most seven roles 0.5 |
| Swing | `clip((largestSwing−40)/60,0,1)` across emotional tokens at most four positions apart. Skip directly negated tokens. |
| Compressed praise | Hollow plus positive without genuine permission gives 0.9 at up to four roles or 0.6 at up to seven. Raise to at least 0.7 for three positives or two plus hollow at up to ten. Initial positive plus other reference at up to five gives at least 0.6. |

Let k count positive features. With k = 0, stop. Brevity B is 0.30 up to four roles, 0.15 up to seven and 0 after that.

```text
q0 = min(0.95, max(features) + 0.1 × (k-1) + 0.15 × B)
b[V] = -20 - 50 × q0         b[D] = 5 + 8 × q0
```

Dismissive assent or mock praise above 0.5, or initial “what a”, supplies structural evidence. With neither that evidence nor a sarcasm opener, reject if `15 × casualTokenCount > 100q0`. With neither and no negative context or ironic title, also reject weak mock praise below 0.5 with swing below 0.3. Scores below 0.15 fail internally. The common detector threshold and complexity adjustment still apply. The weights use q0, while their application uses the surviving q.

**Why a flag needs inspection.** “Great, another failure.” scored `(60,196,11,120,35,139,26)`. Sarcasm inversion, ambiguity hold and mundane hyperbole all fired. Assigning the final score to any single detector would give the wrong explanation.

## 6. Compute intent and self-worth

Intent is a directional code. Let r be the main force’s original valence after contextual role interpretation, and e be −r if the flow is negated, r otherwise. In this table `//` means floor division of a nonnegative magnitude. Start at 128 and apply the matching branch.

| Direction and condition | I |
|---|---|
| Self outward, e > 0 | `160 + min(e // 4,60)` |
| Self to self, accountability word, negative r, unnegated | `170 + min(abs(r) // 5,40)` |
| Self to self, accountability word, negated | `80 + min(abs(r) // 5,30)` |
| Self to self, other negative r, unnegated | `40 − min(abs(r) // 6,30)` |
| Self to self, positive r after the preceding tests | `150 + min(r // 6,40)` |
| Other or relation to self, e < 0 | `80 − min(abs(e) // 4,60)` |
| Self outward, e < 0, listed self-assessment | `40 − min(abs(e) // 6,30)` |
| Self outward, other e < 0 | `200 + min(abs(e) // 4,55)` |
| Other or relation to self, e > 0 | `155 + min(e // 5,50)` |

A qualifying futility construction caps I at 64. Otherwise an agency construction with an eligible following action raises I in [90,160] to at least 168. Pull-away or finality caps at 80. Clip to the byte range. Finally, temporal grievance, exclusion contrast, ironic deference, faint praise or retrospective hope sets I to 168 if `90 ≤ I < 168`. The exact token sets and precedence are in [force_flow.py](https://github.com/deucebucket/clanker/blob/f021c8246e707b1310ff664d9d5a79e500dadc02/engine/force_flow.py).

**W changes how V is read.** After structures, use the floating-point W and V before compression.

```text
z = (W - 128) / 128           d = V - 128
if d < 0    gain = min(1.8, 1 + 0.5 × exp(-z))
if d > 0    gain = max(0, 0.7 + 0.3 × exp(z))
if d = 0    gain = 1
V = 128 + gain × d
```

With W exactly 128 a negative deviation is multiplied by **1.5**. A positive one is unchanged. Lower W strengthens negative readings up to the cap and reduces positive readings. The separate `apply_static_friction` function is absent from the default pipeline. Its squared damping must be left out when reproducing the current reader.

## 7. Finish a sentence and combine a paragraph

The optional Python personality vector scales all six offsets from rest by emotional sensitivity, then adds dominance baseline to D and gravity bias to G. The Rust bridge supplies no such vector. Clanker’s own disposition enters at the turn layer.

For emphasis, strip surrounding punctuation from whitespace tokens. Count alphabetic words longer than one letter and the fraction in all capitals, using zero for an empty denominator. Count exclamation marks in the original span.

```text
intensity = min(1, capsFraction + 0.15 × min(exclamations,3))
A = A + 72 × intensity
for V,A,D,G,W    byte = Q(128 + 120 × tanh((state-128)/120))
for U            byte = Q(255 × tanh(state/255))
for I            use the integer from section 6
```

This compresses extreme values. The five centered sentence axes can round to 8…248. Tracked states later have the full byte range. The engine’s per-word trace is captured before several adjustments and cannot be substituted for the final vector.

### The whole-message rule

Whitespace after a period, question mark or exclamation can start a sentence, with a guard against repeated periods. Within a sentence, a comma or semicolon can separate an independently negated clause from a following recognized subject. The bridge replaces line breaks with spaces. These boundaries are heuristic.

For each axis k independently take the already rounded sentence bytes and form `d_j = sentence_j[k] − R[k]`.

```text
mass = sum(abs(d_j))
if mass = 0    result[k] = R[k]
otherwise      result[k] = R[k] + roundEven(sum(d_j × abs(d_j)) / mass)
```

The engine also reads the unsplit span. Count that reading once more only if it finds a qualifying structure absent from every individual part. Across sentences this is restricted to farewell, self-removal, self-erasure, self-harm intent, divestiture, suspicious calm and three method-related patterns. Across split clauses the set also includes the keys in `STRUCTURE_WEIGHTS`. Trace entries are concatenated with shifted match positions. The strongest absolute V deviation supplies the representative flow.

**Example.** “I am happy.” has V = 171 and “I am sad.” has V = 62. Their offsets are +43 and −66. The combined value is `128 + roundEven((1849−4356)/109) = 105`. The full vector is `(105,144,131,0,128,106,63)`. A neutral sentence contributes zero mass to a neutral axis. Opposing offsets of equal size cancel. This aggregation loses order once the component readings are fixed.

## 8. Carry state between turns

Within a sentence, the engine uses the momentum in section 4. Between turns, Rust starts a new calculation. Let x be the previous tracked state, y the incoming message, and k the axis. Use the same previous A for all seven axes.

```text
base  = clip(0.60 + 0.25 × (x[A]-128)/255, 0.30, 0.95)
below = max(0, (128-x[k])/128)
above = max(0, (x[k]-128)/127)
tilt  = 1 - 2 × clip(outlook,-1,1)
drag  = 0.15 × tilt             ease = 0.10 × tilt
```

| Condition | Inertia before final clipping |
|---|---|
| V, G or W moving up | `base × (1 + drag × below)` |
| V moving down | `base × (1 − ease × above)` |
| U moving down | `base × (1 + drag × x[U]/255)` |
| All other cases | `base` |

Clip again to [0.30,0.95] to get h[k]. The shared operation is `settle = x[k] + share[k] × (1−h[k]) × (y[k]−x[k])`.

**Express** estimates the person who spoke. Use share 1 on every axis, then Q. A new participant starts at R. The speaker estimate uses the speaker-side reading and standard inertia. No directed force is added to the person simply for expressing a message.

**Receive** estimates the person addressed. Start with shares `(1,1,0.5,1,1,0.25,0)`, adjust D as in section 9, then add a directed force and clip. Keep these clipped reals for the solver. Use Q for stored states.

### Clanker’s own disposition

| Setting | Baseline V A D U G W I | Outlook | Tilt |
|---|---|---:|---:|
| Full, server default | 152 128 140 0 142 144 128 | +0.75 | −0.5 |
| Even | 128 128 128 0 128 128 128 | 0 | 1 |
| Empty | 104 128 116 0 114 112 128 | −0.75 | 2.5 |

Before receiving a turn, Clanker moves home by `Q(own + 0.2 × (baseline−own))`. Then it receives the listener-side reading using its own outlook. This homeward step is per update. It is not a continuous decay per second. The listener model used to predict the human’s response has a separately learned set of shares.

## 9. Turn intent into an effect on the listener

Intent has five landmarks. Between adjacent landmarks L and H assign `t = (I−L)/(H−L)`, give the lower one weight 1−t and the higher one t. The other three get zero. The last interval has width 63.

| 0 | 64 | 128 | 192 | 255 |
|---|---|---|---|---|
| withdraw | deflect | neutral | connect | control |

Using the **incoming message** V and I, compute these amounts. The labels are names for terms in the program, not judgments about the speaker.

```text
negative = max(0,(128-V)/128)       positive = max(0,(V-128)/127)
attack   = negative × (connect+control) × (1+control)
support  = positive × connect       dismissal = negative × deflect

delta[V] = -5 × attack
delta[D] = -15 × attack - 12 × control + 10 × support - 8 × withdraw
delta[W] = -15 × attack + 15 × support - 5 × withdraw - 8 × dismissal
delta[G] = -10 × withdraw           delta[A,U,I] = 0
effectiveShare[D] = share[D] × (1-control)
receiveRaw[k] = clip(settle[k] + delta[k], 0, 255)
```

**Check the arithmetic.** Feed the speaker-side “I love you” vector to a hypothetical neutral recipient with default shares. Here I = 170, so connect = 42/64 and control = 0. Support is `(68/127) × (42/64) ≈ 0.35138`. Base inertia is 0.60.

```text
D = 128 + 0.5 × 0.4 × 16 + 10 × support = 134.71378
W = 128 + 0.25 × 0.4 × 56 + 15 × support = 138.87067
received = (155,134,135,0,141,139,128)
```

For the actual opening example, Clanker starts from the full baseline and receives the **listener-side** vector instead. That gives `(172,135,144,0,150,153,128)`. Meanwhile the estimate of the person speaking uses express, giving `(155,134,134,0,141,150,145)`. Using one row in place of another changes the calculation even though the words stayed the same.

## 10. Recall a word through the web

The web keeps counts and seven running sums for words and links. The reading belongs to the context where a word appeared. If “garage” often occurs during frustrating repairs, its average can move downward even though the word itself supplies no negative force.

For each learning span, increment N, even if no content words survive. Tokenize to lowercase alphanumerics and apostrophes, remove function words, take the first 24 surviving tokens, then sort and deduplicate. This is a real limit on web observations. It does not limit the length of the sentence read by V8.

```text
mean[k]       = Q(sum[k] / max(count,1))
information   = ln(1 + N/max(count,1))
expected      = a × b / max(N,1)
link strength = (shared − expected) / sqrt(max(1,a × b))
```

Here a and b are the two word counts. A span increments each distinct word and unordered pair once. Cross-turn learning can add links between different words across turns, skipping pairs already shared by both sides. It does not increment N. Strength therefore has no interpretation as a probability. The sums use 32-bit floating point.

**Example.** Over 100 spans, two words appear 20 and 5 times. If they meet 4 times, the expected count is 1 and strength is (4−1)/10 = 0.30. A single meeting scores zero and drops out.

### Which associations reach a draft?

For each cue word, search the participant’s web and the shared web. The latter requires at least eight observations of the cue word. Take up to 48 positive links per source, then skip words already in the prompt. For each link use feeling distance d from section 1 and the listener model from sections 8–9.

```text
gap      = d(speaker, target)
landed   = receive(speaker, link mean)
left     = d(landed, target)
progress = clip((gap − left)/max(gap,1), −1, 1)
score    = strength × role × owner × (1 + progress)/2
```

Use the first matching role in the parse. Thing weighs 1, describer 0.8, action 0.6 and other roles 0.2. Owner weighs 2 for personal links and 1 for shared ones. A personal thing with strength 0.30 that halves a gap of 20 scores 0.45. Its shared equivalent scores 0.225.

Keep the strongest route per word, break word ties alphabetically and take 12 for recall. Divide by the strongest score with a floor of 10⁻⁹. Direct cue words carry 1. Twelve limits associations, not reply words.

**Two display effects.** A mood-filtered web can multiply strength by `exp(−d/64)`. Ordinary reply recall requests no such filter. The graph’s tint is `Q(0.6 × current + 0.3 × recent average + 0.1 × prior mean)`. Recent covers up to eight prior readings, the prior mean is rounded, and an empty history displays current alone. This temporary participant history resets on restart. Its tint never enters the reply score.

## 11. Find a target and choose a reply

Start with the disposition baseline. For V, D and W, take the larger of baseline and the person’s current value. Leave the remaining axes at baseline. Call this function `aim(x)`. It preserves high valence, agency and self-worth in the target.

### What message would get closest?

```text
target  = aim(speaker)
outcome = receiveRaw(speaker, candidate message)
cost    = sum over V,A,D,U,G,W of (outcome[k] − target[k])²
wanted  = message with minimum cost
```

The solver keeps clipped real outcomes before Q. Intent changes the force even though it carries no direct cost. With intent and valence fixed, each remaining output increases or stays flat as its own message byte increases. Binary search finds the first crossing and checks the lower neighbor, preferring the lower on equal error.

Solve A and U once. For each I from 0 to 255, solve G. For each V from 8 to 248, solve D and W. That is 61,696 V/I combinations. Keep only strict improvements. The engine box permits 8…248 on V, A, D, G and W, and 0…255 on U and I. The separate full box permits every byte on every axis. The optimum is exact within the box. There may be no sentence with those coordinates.

```text
speaker    155     134       134       0   141       150       145
target     155     128       140       0   142       150       128
wanted     155     119       186       0   157       177        30
outcome    155     128.0882  139.9971  0   141.9934  150.0040  145
cost       0.007854265787198   (before display rounding)
```

This continues the opening turn with default listener parameters. The unchanged 145 in the final column costs zero. The solver reports `wanted`. The draft generator does not directly translate that vector into words.

### Which prediction counts?

A recognized personal fact can bypass competition through `store.fill`. This path still uses fixed grammatical wording around retrieved values, a gap against the goal of fully learned phrasing. Otherwise Clanker requests 24 drafts. Let h be the speaker-side reading of the incoming words, y the speaker-side reading of a draft, x the smoothed speaker estimate, and d feeling distance.

```text
predicted = receive(x,y)
progress  = 1 − d(predicted,aim(x))/d(x,aim(x))   or 0 if already there
need      = min(1,d(h,R)/100)
steers    = need × (d(h,aim(h)) − d((h+y)/2,aim(h))) / 100
```

Progress reports the listener forecast. The ranker uses `steers` instead, a halfway estimate from the immediate reading. A good forecast alone cannot guarantee selection.

### How feeling competes with other evidence

For tone, each word carries observations of the prompts it answered and the replies it drew. Work in valence points. Let n count observations for a word in the relevant direction and let usual be the overall mean for that direction.

```text
lean(word,doubt) = (sumV − n × usual)/(n + doubt)
r(word) = max(0, ln(max(replies,1)/max(n_drew,1)))
glad = (h[V] − 128)/100
     + sum(r × lean_drew(word,60)) / max(sum(r),10⁻⁹) / 10
attuned = mean(lean_answered(word,30) × glad / 20)
```

The first sum uses prompt words. The last mean uses distinct eligible reply words with at least eight answered observations, returning zero if none qualify. The doubt terms shrink sparse estimates toward zero. A positive lean paired with a negative glad reduces the score.

```text
worth = 0.64 answers + 0.13 holds + 0.32 steers + 0.13 fit
      + 0.20 taught  + 1.00 called − 0.20 worn − 4.00 recites
      + 1.50 attuned + 3.00 keeps  + 3.00 agrees − 2.00 repeats
      + 0.03 ln(1 + word count) − 0.10 (sentence count − 1)
```

| Terms | What they contribute |
|---|---|
| answers, holds, fit | How well it answers, its weakest join and its composition score |
| taught, called | Feedback on the reply’s components generally and after this prompt’s words |
| worn, recites | Costs for overuse and evidence of reproducing a line |
| keeps, agrees | Topic fit and mean word-set overlap with other drafts, normalized by the geometric mean of set sizes |
| repeats | Freshness for this person. The winner resets to 1, older values multiply by 0.85 per reply and drop below 0.1. |
| Length terms | Count whitespace words and count tokens ending in . ? ! for sentences, with at least one sentence. |

The ranker also reports `suits` separately. It has no coefficient in this sum. The lexical features have their own implementation in [memory](https://github.com/deucebucket/clanker-mind/tree/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/memory/src). These coefficients combine features on different scales. They are not percentages.

**Why a generic reply can win.** An extra 0.1 of agreement contributes 0.30. An extra 0.1 of emotional steering contributes only 0.032. Several drafts can converge on familiar wording and support one another while missing the question. This arithmetic shows a possible mechanism. Explaining a particular loss requires that turn’s candidate scores.


## 12. Learn from what actually happened

When the same participant returns after a witnessed reply, use three speaker-side message readings. Let x be their previous remark, m Clanker’s sent reply and z their new remark. The fit uses raw readings because smoothing first would make the response appear weaker. Compute inertia and force with default parameters.

```text
skip axis k if z[k] is 0 or 255
transfer = 1 − control for D, otherwise 1
drive    = transfer × (1 − inertia[k]) × (m[k] − x[k])
moved    = z[k] − x[k] − delta[k]
X[k]    += drive²
Y[k]    += drive × moved
share[k] = clip((Y[k] + 20000 × prior[k])/(X[k] + 20000), 0, 1)
```

The default shares in section 8 supply the prior. A boundary observation can hide clipping, so it adds no evidence on that axis. Zero drive also adds nothing. With a prior of 0.5, drive 20 and moved 15, a first observation gives (300 + 10000)/(400 + 20000) ≈ 0.5049. A single exchange has limited influence.

Clanker saves the two seven-element sums and a turn count in 120 bytes. It refits a **shared** listener model, separate from Clanker’s own receiving parameters. Personal state and a shared estimate of how messages tend to land are different records. A subject change can also move z. This fit cannot tell which changes the reply caused.

**Decision review** uses seven-axis root mean square error from section 1. Comparing a sent reply with a recalculated alternative measures disagreement between forecasts. Only the sent reply has a real follow-up. An imagined outcome is never a measured improvement.

### How the site names a mood

Read the first matching row. A malformed reading gives Unknown. A valid reading that matches none gives Mixed. The label is display output.

| Label | All conditions required |
|---|---|
| Angry | V < 96, A > 160, D > 160, U > 128 |
| Worried | V < 112, A > 144, D < 112, U > 128 |
| Subdued | V < 112, A < 136, D < 112, G < 112, W < 128 |
| Calm | A < 96, V ≥ 96, D ≥ 96, U < 160, W ≥ 96 |
| Settled | 96 ≤ V ≤ 160, A ≤ 160, D ≥ 96, U < 128, 80 ≤ G ≤ 176, W ≥ 96 |
| Upbeat | V > 160, W ≥ 128, A ≤ 160, U < 160 |
| Tense | V < 96, A > 160 |
| Withdrawn | I < 80, W < 112 |
| Energized | A > 160 |

The opening speaker estimate reads **Settled**. Clanker’s own result reads **Upbeat**. The same utterance leaves each participant in a different estimated state.

## 13. Experimental work · Remember the order

This section describes [the numeric experience implementation at 91b674b](https://github.com/deucebucket/clanker-mind/blob/91b674b438f3298b348dcb5202e69e4b7b675a9b/crates/mind/src/experiences.rs) in [draft PR 82](https://github.com/deucebucket/clanker-mind/pull/82). It is isolated development work. Sections 1–12 describe the main revision. Do not assume these experimental weights influence the live site.

A stack keeps a whole-message reading plus ordered pairs of **sentence reading and ending marks**. Marks combine as bits. A period contributes 1, a question mark 2, an exclamation 4 and an ellipsis 8. Three ASCII dots set both 8 and 1. An open tail has 0. The stack stores no sentence text. Identical stacks can describe different events.

### Compare two stacks

Let r be the seven-axis root mean square distance. Align sentences by position. Let n be the larger part count.

```text
both present     part cost = r(left,right) + 16 if marks differ
                                         or + 0 if marks match
one missing      part cost = 32
difference = (r(whole left,whole right) + sum(part costs)/max(1,n))/2
```

For two otherwise identical two-part stacks, changing one ending adds 4 to the difference. Keeping the same whole reading and losing one of two identical parts costs 8. This preserves some distinctions that the weighted paragraph mean loses.

### How strongly did the exchange affect Clanker?

```text
impact    = r(own before, own after)
salience  = 1 + impact/255
sample    = receive(home, listener-side reading, own outlook)
weight    = 1 + r(home,sample)/255
impression = Q(sum(weight × sample)/sum(weight))
```

Impact uses the actual state change. The impression of a person starts each sample from home so an unrelated mood is less likely to carry over. No samples means no impression. Both weights range from 1 to 2. A large impact increases influence regardless of its sign. It confers no extra factual credibility.

### Forecast from observed follow-ups

For each prior exchange with both an actual reply and an observed next reading, compare the current input and proposed reply with the corresponding stacks from that exchange.

```text
d = difference(inputs) + difference(replies)
w = salience × exp(−d/24)
forecast = Q((prior forecast + sum(w × next reading))/(1 + sum(w)))
```

The prior carries one vote. A distance of 24 leaves about 37% of an episode’s salience. With no observations the forecast stays at the prior. These experimental records are in memory. They predict a later reading, not whether a reply was true, helpful or approved. Neither a dream nor an unspoken alternative supplies a witnessed next turn.

## 14. Check the numbers

These are outputs of the pinned reader, including surprising results. Use them to detect changes, not to grade human feelings.

| Input | Perspective | V A D U G W I |
|---|---|---|
| I love you. | speaker | 196 144 144 0 160 184 170 |
| I love you. | listener | 203 145 145 0 161 185 163 |
| You love me. | speaker | 218 150 150 0 171 185 163 |
| You love me. | listener | 212 150 150 0 170 184 170 |
| I am happy. | speaker | 171 142 145 0 145 149 155 |
| I am happy. | listener | 103 140 148 5 143 128 161 |
| I am sad. | speaker | 62 145 114 0 111 85 36 |
| I am happy. I am sad. | speaker | 105 144 131 0 128 106 63 |
| I am not happy. | speaker | 49 152 109 3 138 79 35 |
| I AM HAPPY!!! | speaker | 171 202 145 0 145 149 155 |
| The engine won't start. | speaker | 128 123 128 0 116 128 128 |
| Great, another failure. | speaker | 60 196 11 120 35 139 26 |
| My mother died. | speaker | 20 155 91 41 191 69 128 |
| We beat the topic to death. | speaker | 83 185 79 57 85 128 68 |

**One case to investigate.** “I am happy.” has listener V = 103, below neutral. A passing regression check confirms what this version does. It cannot establish that the interpretation is appropriate. The two uses of “death” also differ on several axes, but those differences alone do not demonstrate understanding of the idiom.

### Run from the Clanker Mind repository root

```sh
git submodule update --init clanker
python3 tools/check_vadugwi_reference.py
cargo test --release -p clanker-vadugwi -p clanker-dynamics
```

The Python check reads this table directly. The Rust reference test follows the opening message through express, receive and the inverse solver. The broader Rust suites exercise operator laws, calibration, compatibility and solver optimality.

### Where to look when a number changes

- **Word forces and structure** · [Reader](https://github.com/deucebucket/clanker/blob/f021c8246e707b1310ff664d9d5a79e500dadc02/engine/pendulum.py), [proximity](https://github.com/deucebucket/clanker/blob/f021c8246e707b1310ff664d9d5a79e500dadc02/engine/proximity.py) and [direction](https://github.com/deucebucket/clanker/blob/f021c8246e707b1310ff664d9d5a79e500dadc02/engine/force_flow.py)
- **State and prediction** · [Turn dynamics, solver and calibration](https://github.com/deucebucket/clanker-mind/tree/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/dynamics/src)
- **Word evidence** · [Web](https://github.com/deucebucket/clanker-mind/blob/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/memory/src/web.rs), [recall](https://github.com/deucebucket/clanker-mind/blob/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/memory/src/store.rs) and [tone](https://github.com/deucebucket/clanker-mind/blob/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/memory/src/voice.rs)
- **What runs together** · [Turn and ranking](https://github.com/deucebucket/clanker-mind/blob/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/mind/src/mind.rs), [history](https://github.com/deucebucket/clanker-mind/blob/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/mind/src/history.rs) and [mood labels](https://github.com/deucebucket/clanker-mind/blob/a2682f0e5ac510d596cd271dd8d327111e44784d/crates/mind/ui/mood.js)

