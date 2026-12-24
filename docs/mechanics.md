# Mechanics reference

Target: Super Smash Bros. Ultimate, patch 13.0.x, 1v1, items off. Simulation rate: 60 ticks per second, 1 tick = 1 frame.

## Conventions

- Distances are game units, speeds are units per frame, angles are degrees (0 = away from the attacker, 90 = up, 270 = down). Y is up.
- Frame ranges are inclusive and start at 1. `total N` means the fighter can act on frame N+1. `FAF` = first actionable frame = total + 1.
- `floor` rounds down. `clamp(x, lo, hi)` limits x. `lerp(a, b, t)` = a + (b - a) * t.
- Names in `code style` such as `cliff_max_count` are the game's own parameter names, given so values can be traced.
- **(unverified) [Un]** marks a value with no source, with conflicting sources, or known only from one unofficial source or a parameter name. All are listed again at the end.

Short names for the sources used throughout:

| Short name | URL |
|---|---|
| Params | Datamined parameter sheet (fighter tabs 13.0.1): https://docs.google.com/spreadsheets/d/1UdH2L0xi8dO6jyPCcO5e5-8j7SGzezxkeZuF1uP8uOw |
| Motions | Datamined 13.0.1 animation data: https://github.com/rubendal/ssbu |
| Calculator | https://github.com/rubendal/SSBU-Calculator (js/formulas.js, js/knockback.js) |
| UFD | https://ultimateframedata.com/stats and https://ultimateframedata.com/mario |
| Dragdown | https://dragdown.wiki/wiki/SSBU/System_Mechanics |

## Damage

| Rule | Value |
|---|---|
| Percent range | 0 to 999 |
| Final percent added | `base * charge * S * shorthop * oneVsOne` |
| charge | 1.0 to 1.4, smash attacks only |
| S | stale multiplier, 0.4695 to 1.05 |
| shorthop | 0.85 for a short-hop aerial, else 1 |
| oneVsOne | 1.2 with exactly 2 players and items off, else 1 |

Which systems see which damage value:

| System | charge | S | shorthop | oneVsOne |
|---|---|---|---|---|
| Percent added | yes | yes | yes | yes |
| Knockback, percent term `p` | yes | yes | yes | no for this hit, yes for all earlier hits |
| Knockback, damage term `d` | yes | 30% of its deviation | no | no |
| Hitlag, shieldstun, shield damage | yes | yes | yes | no |
| Clank and damage-armor comparison | yes | yes | yes | no |

### Stale moves

Queue of the last 9 moves that hit. For a move, sum the reductions of every slot it occupies.

| Slot (1 = newest) | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|
| Reduction | 0.09 | 0.08545 | 0.07635 | 0.0679 | 0.05945 | 0.05035 | 0.04255 | 0.03345 | 0.025 |

- Not in queue: `S = 1.05` (freshness bonus). In queue: `S = 1 - sum`. Minimum 0.4695.
- A slot filled by a hit on a shield or a parry counts for 0.85 of its reduction (`shield_pattern_power_mul`).
- One entry per move use, not per hitbox. A pummel is a move and enters the queue. Thrown items do not.
- Losing a stock empties that fighter's queue.

### Rage

`rage = 1 + 0.1 * (clamp(a, 35, 150) - 35) / 115`, where a = the attacker's own percent. Range 1.0 to 1.1. Multiplies knockback only.

### 1v1 multiplier

- 1.2 on all damage taken when the match starts with 2 fighters and items are off.
- Does not change knockback, hitstun, hitlag, shieldstun or shield damage of the hit itself. It raises later knockback through percent.
- Healing and the damage value stored by counters ignore it. Recoil damage uses it.

Sources: https://www.ssbwiki.com/Stale-move_negation · https://www.ssbwiki.com/Rage · https://www.ssbwiki.com/1v1_multiplier · https://www.ssbwiki.com/Short_hop · Params

## Knockback

```
KB = ((((p/10 + p*d/20) * 200/(w + 100) * 1.4) + 18) * s + b) * r
d  = base * (1 - (1 - S) * 0.3)
```

| Variable | Definition |
|---|---|
| p | target percent after this hit's damage is added (see the Damage table: no 1.2 for this hit) |
| d | hitbox damage including smash charge, with only 30% of the stale or fresh deviation. Fully fresh: base * 1.015 |
| base | hitbox damage including smash charge |
| S | stale multiplier |
| w | target weight; 100 if the hitbox is weight independent |
| s | knockback growth / 100 |
| b | base knockback |
| r | product of the modifiers below |

| Modifier in r | Value |
|---|---|
| Rage | 1.0 to 1.1 |
| Target crouching | 0.85 (`squat_damage_reaction_mul`) |
| Match launch rate option | 0.5 to 2.0, default 1.0 |
| Target interrupted while charging a smash | 1.0 (no bonus) |

**Set knockback** (hitbox has a fixed value FKB > 0) ignores percent, damage and staleness:

`KB = ((1 + FKB/2) * 200/(w + 100) * 1.4 + 18) * s + b`

- Weight still applies unless the hitbox is weight independent.
- Rage and launch rate do not apply. Whether the crouch 0.85 applies is disputed: SmashWiki says no, the Calculator applies it **(unverified) [U1]**.

Edge cases:

- Knockback-reducing armor subtracts its value after everything else.
- A hitbox with zero knockback (pure damage) causes no hitstun and no victim hitlag.
- KB is capped at 2500 (`reaction_max`). KB >= 160 triggers the cosmetic screen flash.

Test vectors (computed from these formulas; r includes rage only; hitlag for the non-electric hit at multiplier 1):

| Percent before | base | S | w | growth | b | Attacker % | KB | Launch speed | Hitstun | Hitlag |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 10 | 1.05 | 98 | 100 | 30 | 0 | 57.020 | 1.7106 | 21 | 12 |
| 50 | 10 | 1.05 | 98 | 100 | 30 | 0 | 99.975 | 2.9992 | 34 | 12 |
| 100 | 14 | 1.05 | 98 | 95 | 40 | 0 | 181.992 | 5.4597 | 46 | 15 |
| 100 | 14 | 1.05 | 77 | 95 | 40 | 0 | 196.809 | 5.9043 | 48 | 15 |
| 100 | 14 | 1.05 | 135 | 95 | 40 | 0 | 162.328 | 4.8698 | 43 | 15 |
| 100 | 14 | 1.05 | 98 | 95 | 40 | 150 | 200.191 | 6.0057 | 49 | 15 |
| 100 | 14 | 0.4695 | 98 | 95 | 40 | 0 | 155.689 | 4.6707 | 43 | 10 |

Sources: https://www.ssbwiki.com/Knockback · Calculator · Params

## Launch

- Initial speed: `v = KB * 0.03` along the launch angle. A target that stays grounded is capped at 8.3.
- Decay: launch speed drops 0.051 per frame along the original launch vector (x by `0.051*|cos|`, y by `0.051*|sin|`), each axis stopping at 0. A target sliding on the ground is slowed by its traction instead.
- Launch velocity and the fighter's own velocity are separate and are summed. During launch the fighter has no air drift or air friction; gravity still builds the fighter's own falling speed up to its fall speed.
- Per-frame order: position += launch + own velocity; decay launch; apply gravity to own velocity.

Tumble hits only:

- Vertical boost: `launch.vy += 5 * (gravity - 0.075)`. Skipped for weight-independent hitboxes and for launch angles 70 to 110.
- Launch angles 70 to 110 use common gravity during hitstun: fall speed 1.8 and a per-fighter gravity (Fox 0.067872, Mario 0.074928, Bowser 0.08736), so vertical KO percents depend mostly on weight.

Angle rules:

| Hitbox angle | Result |
|---|---|
| 361 (Sakurai), target airborne | 38 |
| 361, target grounded, KB < 60 | 0 |
| 361, target grounded, 60 <= KB < 88 | `min((KB - 60)/28 * 38 + 1, 38)` |
| 361, target grounded, KB >= 88 | 38 |
| 0 or 180, KB >= 120 | 32 above the horizontal, same side |
| 0 on a grounded target | launch speed * 0.8 |
| 362 | from hitbox center to hurtbox center |
| 363 to 368 | autolink: follows the attacker's movement so multi-hits connect |

Horizontal direction: by default away from the attacker's position. A hitbox flag can force the attacker's facing (most forward attacks) or its opposite (back aerials).

Sources: https://www.ssbwiki.com/Knockback · https://www.ssbwiki.com/Sakurai_angle · https://www.ssbwiki.com/Angle · https://www.ssbwiki.com/Autolink_angle · Calculator · Params

## Hitstun

`hitstun0 = floor(max(KB * 0.4, 5)) - 1` (minimum 4 for any flinching hit; windboxes 0). The victim acts on frame hitstun + 1.

**Tumble hits are sped up**, so real hitstun is shorter than hitstun0. Not applied to set knockback.

```
F = floor(KB * 0.4) + moveHitstunBonus
maxMag = lerp(1, 6, clamp((F - 30)/50, 0, 1))
frame = F; mag = maxMag; i = 0
while mag > 1:
    mag = maxMag * clamp((0.3*F - frame) / (0.3*F - F), 0, 1)
    frame -= max(mag, 1)
    i += 1
FAF = i + ceil(frame);  hitstun = FAF - 1
```

On each real frame, run `mag` sub-steps of launch physics (fractional), so the trajectory is unchanged but travelled faster. Launch angle has no effect.

| KB | 80 | 90 | 100 | 120 | 145 | 160 | 180 | 200 | 250 | 300 |
|---|---|---|---|---|---|---|---|---|---|---|
| Hitstun | 31 | 33 | 35 | 38 | 41 | 43 | 46 | 49 | 61 | 74 |

(90 and 145 match SmashWiki's published examples; the rest are computed.)

Edge cases:

- Landing during non-tumble hitstun: the landing lasts the remaining hitstun + 1 frame, or the normal landing lag + 1, whichever is higher.
- Bouncing off a surface multiplies the remaining hitstun by 0.8. Not applied to the ground bounce of a grounded meteor.
- Escaping hitstun early: air dodge once 40 real frames have passed and launch speed < 2.5; aerial once 45 real frames have passed and launch speed < 2.0. Not available for jumps or specials. The speed-up does not shorten the 40 and 45.

Sources: https://www.ssbwiki.com/Hitstun · https://www.ssbwiki.com/Hitstun_canceling · Calculator · Params

## Tumble

- Enter tumble when `floor(KB * 0.4) >= 32`, which is KB >= 80. A per-move hitstun bonus does not count.
- During hitstun: only DI, tech and the early escapes above.
- After hitstun, still in tumble: can drift, attack, use specials, jump, air dodge, grab the ledge. Cannot fast fall.
- Landing in tumble without a tech = knockdown.
- Reeling variant: 30% chance if percent >= 100 after the hit and launch angle outside 70 to 110; never if hit from behind. Cosmetic.

Sources: https://www.ssbwiki.com/Tumbling · Params

## Hitlag

```
H      = floor((dmg * 0.65 + 6) * h * e * s)
H      = min(H, 30)
hitlag = floor(floor(H * P) * c)
```

| Variable | Definition |
|---|---|
| dmg | damage of the hit, stale and charge included, 1v1 multiplier excluded |
| h | per-hitbox multiplier, default 1. 0 = no hitlag at all |
| e | 1.5 for electric hits, else 1 |
| s | 0.67 if the hit lands on a shield, else 1. On shield, h < 1 is treated as 1 |
| c | 0.67 if the target is crouching (applies to attacker and target) |
| P | player-count factor, 1 with 2 players |

With more than 2 players and H > 10: `P = 1 - ((H - 10)/20) * (1 - k)`, k = 0.925, 0.862, 0.8116, 0.77464, 0.752464, 0.75 for 3 to 8 players. The Calculator multiplies the damage term by k instead **(unverified) [U2]**. Irrelevant in 1v1.

- Attacker and target freeze for the same number of frames. For a projectile only the target freezes.
- Hitting an invincible target freezes the attacker only. Intangible targets cause nothing.
- Zero-damage hits: no hitlag. Throws: none at the release, their blows have their own (see Pummel and throws).
- Fighter-to-fighter pushing is off during hitlag.
- DI, SDI and tech inputs are read during hitlag.

Sources: https://www.ssbwiki.com/Hitlag · https://x.com/Ruben_dal/status/1068700946455252992 · Dragdown · Params

## DI, LSI, SDI

Stick input: deadzone 24/128, saturates at 120, normalised to X, Y in -1..1.

### DI (launch angle)

- Only for hits that cause tumble. The stick is sampled on the last frame of hitlag.
- `delta = 0.17 rad * |X*vy - Y*vx| / |v|`, rotated toward the stick side. Maximum 9.74 degrees, when the stick is perpendicular to the launch.
- The Calculator applies no DI when the launch angle is within 0.17 rad of horizontal, forward side.

### LSI (launch speed)

- Same frame, tumble only. Up: speed * `(1 + 0.095*Y)`, max 1.095. Down: speed * `(1 - 0.08*|Y|)`, min 0.92.
- Disabled if the angle after DI is inside 65 to 115 or 245 to 295.

### SDI (position during hitlag)

| Rule | Value |
|---|---|
| Distance per input | 2 units * the hitbox's SDI multiplier |
| Stick threshold | 0.7, flicked within 4 frames |
| First possible frame | frame 2 of hitlag (needs hitlag >= 2) |
| Between inputs | 4 frames; the latest input in between is buffered |
| Maximum | 16 inputs per hit |
| Long multi-hits | distance * 1.15 for each 5 consecutive hits taken |
| What counts as a new input | neutral to a direction, or orthogonal to diagonal. Diagonal to orthogonal does not count. The eight directions share the circle equally, 45 degrees each |
| Grounded target | horizontal only. Upward allowed if the first input is upward on exactly hitlag frame 2 of a launching hit, for electric hits, or after 20 hits |

- ASDI (holding the stick when hitlag ends): 1.3 units (2 * 0.65), only for electric, paralyze and crumple hits. The sheet notes it is applied twice **(unverified) [U3]**.
- Shield SDI: 0.66 of the normal distance, horizontal only, no 4-frame limit, ignores the hitbox SDI multiplier.
- Hitting a ceiling untechably: one shift of up to 3 units left or right.

Sources: https://www.ssbwiki.com/Directional_influence · https://www.ssbwiki.com/Launch_speed_influence · https://www.ssbwiki.com/Smash_directional_influence · Calculator · Params

## Shield

| Constant | Value |
|---|---|
| Maximum health | 50 |
| Damage taken | `(dmg + extraShieldDamage) * 1.19` |
| Decay while held | 0.15 per frame (full to broken in 5.56 s) |
| Regeneration while down | 0.08 per frame |
| Health after a break | 37.5 |
| Active | frame 1 |
| Minimum hold | 3 frames |
| Drop | 11 frames |
| Radius | `fighterShieldRadius * (health/50 * 0.85 + 0.15)` |

- Health does not decay during shield hitlag or shieldstun.
- Regeneration starts 10 frames after the drop begins (from a parameter name) **(unverified) [U4]**.
- Usable when grounded and idle, walking, running or crouching. Not in the initial dash, run skid or run turnaround.
- The stick tilts the shield. Holding a second shield button (or special) blocks dodge and jump inputs while tilting.
- A soft platform cannot be dropped through while shielding.
- If a hitbox touches both shield and hurtbox, the shield takes it. **Shield poke**: a hitbox touching only exposed hurtbox does normal damage and knockback.
- Hitboxes that only hit grounded or only airborne targets both hit shields.

### Shieldstun

`shieldstun = min(floor(0.8 * dmg * t * m * q + 2), 60)`

| Variable | Value |
|---|---|
| dmg | staleness, charge and short hop included; 1v1 excluded |
| t | 0.725 smash attack, 0.33 aerial, else 1. Aerial landing hits and grab aerials use 1 |
| m | per-move multiplier, default 1 |
| q | 0.29 for projectiles, only when t and m are both 1; else 1 |

- Two hits on the same frame: use the larger value.
- After 10 or more consecutive blocked hits, shieldstun can be cancelled into a roll or spot dodge.

| Damage | Kind | Shieldstun |
|---|---|---|
| 4 | normal | 5 |
| 10 | normal | 10 |
| 17.7 | smash | 12 |
| 10 | aerial | 4 |
| 10 | projectile | 4 |

Advantage on shield (attacker's point of view): grounded melee `shieldstun - (total - hitFrame)`; aerial that lands right after hitting `shieldstun - landingLag`. Checked against UFD: Mario forward tilt 7 - (25 - 5) = -13, neutral aerial 4 - 6 = -2.

### Shield pushback

- Defender: `min((0.8*dmg*t*m*q + 3) * 0.09, 1.3)`, multiplied by 0.15 on a parry. Slowed by the defender's traction.
- Attacker: `dmg * 0.04 + 0.025`, no cap. Slowed by 1.1 * traction on the ground, 0.05 per frame in the air. None for projectiles.
- Pushback stops at the edge; it never pushes a fighter off.

### Shield break

1. Launched upward at 80 degrees to a per-fighter height (Mario 44.1 units), then lands lying down.
2. Stands up: 49 frames. A parameter suggests the first 31 are intangible **(unverified) [U5]**.
3. Stunned for `400 - percent` frames (0 at 400% or more). Each stick input removes 3 frames, each button 5.4.
4. Recovers: 33 frames, then acts. Shield health = 37.5.

Any hit that causes flinch ends the stun. Going airborne ends it too.

Sources: https://www.ssbwiki.com/Shield · https://www.ssbwiki.com/Shieldstun · https://www.ssbwiki.com/Stun · Motions · Params · UFD

## Parry

- Release shield; a hit that lands in **frames 1 to 5 of the 11-frame drop** is parried. Because of the 3-frame minimum hold, the earliest parry is frame 4 after pressing shield.
- After blocking a hit, a parry is only possible if the drop starts at least 3 frames after shieldstun ends.
- One parry per drop, except follow-up hits that arrive 1 frame apart.
- The parry volume is the full-size shield. No shield damage. The move still enters the stale queue at 0.85.
- The defender can act as soon as its own hitlag ends (no shieldstun, no drop lag) and is intangible until then.

Extra hitlag on top of the normal shield hitlag (base capped at 30):

| Attack | Attacker | Defender | Net for defender |
|---|---|---|---|
| Direct melee | +14 | +11 | 3 frames earlier |
| Indirect melee | +14 | +2 | 12 frames earlier |
| Direct projectile | 0 | +8 | 8 frames later |
| Indirect projectile | 0 | -1 | 1 frame earlier |

The +14 is confirmed by the parameter `just_shield_hitstop_frame_add`. The Calculator uses +11/+8 for melee, same net of 3.

Sources: https://www.ssbwiki.com/Perfect_shield · Dragdown · Params

## Out of shield

| Action | From held shield | During the 11-frame drop |
|---|---|---|
| Jump, up smash, up special | immediate | immediate, any frame |
| Grab | immediate; +4 frames if shieldstun just ended | no |
| Roll, spot dodge | immediate | no |
| Everything else | wait for the drop (11 + startup) | wait |

- Aerial out of shield = 3 (jumpsquat) + startup.
- Grab after shieldstun = grab startup + 4 (Mario 6 + 4 = 10, matches UFD).
- A parry removes the drop, so every action is available at once.

Sources: https://www.ssbwiki.com/Out_of_shield · Dragdown · UFD

## Dodges

Intangible frames and total frames, fresh / fully stale:

| Dodge | Light (Fox) | Middle (Mario) | Heavy (Bowser) |
|---|---|---|---|
| Spot dodge, intangible | 3-14 / 6-15 | 3-17 / 6-17 | 3-18 / 6-18 |
| Spot dodge, total | 23 / 30 | 25 / 33 | 28 / 37 |
| Forward roll, intangible | 4-12 / 8-12 | 4-15 / 8-14 | 4-16 / 8-15 |
| Forward roll, total | 26 / 34 | 29 / 38 | 32 / 42 |
| Back roll, intangible | 4-14 / 8-13 | 5-16 / 9-14 | 5-17 / 9-15 |
| Back roll, total | 32 / 49 | 34 / 51 | 37 / 56 |

Spot dodge can be cancelled 5 frames early into jab, tilts, smashes or specials. Not into grab, dash attack or movement.

### Dodge staling

One counter (0 to 5) shared by spot dodge, rolls and air dodges. Ledge rolls, getup rolls and techs neither add to it nor suffer from it.

| Level | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Spot dodge and forward roll duration | 1.06 | 1.12 | 1.18 | 1.24 | 1.30 |
| Back roll duration | 1.1 | 1.2 | 1.3 | 1.4 | 1.5 |
| Directional air dodge distance | 0.933 | 0.867 | 0.8 | 0.733 | 0.667 |

- At level 5 intangibility starts 3 frames later (spot and air dodge) or 4 frames later (rolls).
- Recovery: 1 level per 120 frames since the start of the last dodge, and 1 more when 60 frames have passed since that dodge became interruptible.
- Air dodge duration does not grow, only its intangibility and distance shrink.

### Air dodge

One per airtime. Restored by landing, being hit, or grabbing the ledge. The fighter is not helpless afterwards.

| | Light (Fox) | Middle (Mario) | Heavy (Bowser) |
|---|---|---|---|
| Neutral, intangible / total | 2-26 / 38 | 3-29 / 52 | 4-32 / 46 |
| Directional, intangible | 2-19 | 3-21 | 4-22 |
| Directional total, side | 64 | 87 | 75 |
| Directional total, up / down | 75 / 54 | 116 / 71 | 95 / 63 |
| Directional total, diagonal up / down | 70 / 59 | 102 / 77 | 88 / 67 |

- Neutral keeps current momentum and has no drift until it ends. Landing lag 10.
- Landing ends the intangibility of the dodge, wavedashes included. So it does for a move that the ground cuts short.
- A dodge cut short by a ledge or a tech becomes interruptible, for staling, when the snap or the tech ends.
- Directional (stick >= 0.66): short reverse wind-up, then a burst of 20 units. Aimed at least 11.5 degrees down (sine 0.2), it has no wind-up (ours). Landing lag 11 to 19, longer the earlier the landing.
- **Wavedash** (ours, freer than the reference): touching the ground during the burst keeps its horizontal speed, which traction then stops. Landing within the first 8 frames of the dodge costs 10 frames of lag and does not stale dodges. A diagonal air dodge lands on soft platforms even though the stick is down.
- Shield pressed up to 3 frames before the jump still air dodges at takeoff if the stick points down by then (ours).
- Directional air dodges can grab the ledge from frame 24 on.
- An air dodge used out of tumble that touches the ground within 15 frames of the press becomes a tech (`air_escape_passive_trigger_frame`).

Sources: https://www.ssbwiki.com/Spot_dodge · https://www.ssbwiki.com/Roll · https://www.ssbwiki.com/Air_dodge · UFD · Params

## Grabs and throws

Active and total frames (Mario, UFD), for scale:

| Grab | Active | Total | Trait |
|---|---|---|---|
| Standing | 6-7 | 34 | fastest |
| Dash | 9-10 | 42 | slowest recovery |
| Pivot (during a turnaround) | 10-11 | 36 | longest range |

- Grabs ignore shields. Grabs miss fighters lying down after a knockdown, and reach airborne targets with a much smaller box: half the radius.
- Grab meets hitbox on the same frame: the attack wins; the grabber takes the full hit, the attacker is released and takes 3%.
- **Command grab**: a special whose hitboxes are grabs, followed by its own throw instead of a hold, so there is no pummel and no mashing. All the rules above apply. A long one reels its victim in: the throw starts from the frame where it holds a victim that far away, so a close catch comes sooner and nobody is teleported (ours).
- **Aimed command grab** (Ghanta's side special): once the victim is in hand, holding the stick back, up or down goes on to that throw of hers, with the same threshold as after a normal grab. Neutral or forward keeps the grab's own ending. The choice is open on frames 19 to 24 of the reel, so the stick can be held before the catch, and it counts as the side special in the stale queue (ours).
  - **Slam**, the ending of a hook that catches on the ground: the bell crushes the victim on the floor on frame 28, with double hitlag, and it bounces up within reach on frame 30. She acts first: it starts a combo at low and mid percent, and leaves a read for a KO around 100%. It launches every weight alike. There is no floor to slam on in the air: a hook that catches there throws forward on frame 27, even if she lands meanwhile. The state at the catch decides.
  - **Aimed down** (ours): in the air, a stick held forward and down, between 22.5 and 67.5 degrees under the horizontal and pushed at least 0.5, throws the hook 42 degrees down to catch someone on the floor. It is read on frames 1 to 12, until the bell leaves, and letting go of the stick later in the wind-up does not straighten it. On the ground the hook always goes straight, and so does an aimed one that lands during these frames. Landing later ends it, with 30 frames of lag, so that a miss costs about as much as the straight one. Aiming cancels a fast fall, or the same push of the stick would drop her on the floor before the bell leaves.
  - The aimed hook has the frames of the straight one. Its reel starts from the frame where it holds a victim that far away in both directions, height included, and ends like any hook that caught in the air. A stick still held in the aim of an airborne hook is no choice of an ending: down has to be steeper.
  - Back and up are throws of the hook alone. They look like her normal ones and launch harder, back for a KO near the edge, up for a KO at high percent. Down is her normal down throw.
- Grab meets grab: both take 1% and bounce apart. Freeze 10 + rebound 15 frames (parameter names) **(unverified) [U6]**.

### Hold time and mashing

`hold = floor(90 + 1.7 * p)` frames, p = target percent when grabbed (pummels excluded). Drops by 1 per frame.

| Input | Reduction |
|---|---|
| New stick direction | 8 frames |
| Button press | 14.4 frames (8 * 1.8) |

- The hold always lasts at least 19 frames.
- The same input cannot count on two consecutive frames. After a button, the next input counts 2 frames later (same button) or 3 frames later (other input).
- The C-stick and taunts do not count.
- Release: both fighters have 29 frames of lag, so it is neutral. Grounded slide 1.9 units per frame. If the target pressed jump 4 or more times, or has no ground, it is released upward.
- The target cannot be grabbed again for 60 frames.
- A third fighter breaks the grab by dealing 11% in one hit or 10% in total to the target.

### Pummel and throws

- Pummel: 1 to 1.6% (typically 1.3), Mario hits on frame 1, total 19 including 14 of hitlag.
- Four throws: forward, back, up, down. The thrower is intangible from frame 1 until release. Throws cannot be mashed.
- Throw damage and knockback use the normal knockback formula at the release frame. Throw speed does not depend on weight.
- A throw may hit its victim before the release, as multi-hit throws do in Ultimate. Such a **blow** adds its damage without launching or letting go. It freezes both fighters for its own hitlag (1.0 times the normal formula by default), counts once with the release in the stale queue, and only the release can KO.
- Every frame of a throw says where the victim is: a point on the floor or on a limb of the thrower, how it is held (upright, carried by the middle, or crushed on the floor) and by how much it is turned. It never goes through a floor that the thrower stands on, and nobody but the thrower's data moves it.
- Hold distance: 9.4 units for the ermine, 10.1 for the ferrywoman, so that both bodies stay readable.

Sources: https://www.ssbwiki.com/Grab · https://www.ssbwiki.com/Pummel · https://www.ssbwiki.com/Throw · https://www.ssbwiki.com/Button_mashing · Dragdown · Motions · Params

## Teching and knockdown

| Rule | Value |
|---|---|
| Tech window | shield pressed at most 11 frames before contact |
| Lockout after a press | 40 frames, counted from the press |
| During hitlag | the press is buffered |
| Holding shield | also techs on the floor |
| Wall and ceiling | must still be in hitstun |
| Too fast to tech, wall or ceiling | launch speed >= 6 |
| Too fast to tech, floor | launch speed > 3 (Calculator only; SmashWiki just says "much smaller") **(unverified) [U7]** |
| Never techable | grounded meteor bounce |

| Option | Intangible | Total |
|---|---|---|
| Tech in place | 1-20 | 26 |
| Tech roll, either way | 1-20 | 40 |
| Ceiling tech | 1-17 | 26 |
| Wall tech | 1-20 | acts almost at once |
| Wall tech jump (jump input within 5 frames) | none | acts at once; every fighter can do it |

### Hitting a surface without a tech

- Bounces if in tumble and launch speed >= 1 (walls, ceiling) or downward speed >= 0.8 (floor). Slower: slides or lands.
- Speed after the bounce: * 0.95 on walls and ceilings, * 0.9 on floors. Dragdown says a 20% loss everywhere.
- Freeze on impact: launch-dependent, 2 to 20 frames.

### Missed tech

1. Knockdown bounce: 25 frames, no action.
2. Lying down: any option below. After 220 more frames the fighter stands up automatically.

| Option (input) | Intangible | Total |
|---|---|---|
| Stand (up or shield) | 1-22 | 29 |
| Roll left or right (stick) | 1-19 to 1-27 by fighter and direction | 35 |
| Attack (attack button), hits both sides, 7% (Mario) | 1-22 to 1-25, through the last hit | 45 |

### Jab lock

- A lying fighter hit with KB from 7 up to the tumble threshold, by a horizontal or downward hit, stays down and replays a down-damage animation; KB >= 15 plays a longer one. The 7 and 15 are parameters; the upper limit is from the Calculator **(unverified) [U8]**.
- Maximum 2 locks in a row. The victim then has every getup option.
- Animation length: one video guide says 38 frames **(unverified) [U9]**.
- Teching prevents the lock.

### Trip

A grounded target hit by a horizontal hit with KB > 55 that does not lift it has a 7% chance to trip (plus a per-move bonus). At most one trip per 60 frames. Tripped fighters can be grabbed and cannot be jab locked. Options open after 39 frames (intangible for the first 5); without input the fighter stands up on frame 100. Stand: intangible 1-16, total 21. Rolls: intangible 1-9, total 28. Trip attack: intangible 1-7, total 49, damage 5 or 7.

Sources: https://www.ssbwiki.com/Tech · https://www.ssbwiki.com/Lock · https://www.ssbwiki.com/Floor_getup · https://www.ssbwiki.com/Tripping · https://www.ssbwiki.com/Lucario_(SSBU)/Floor_getups_(back) · https://www.ssbwiki.com/Mario_(SSBU)/Floor_attack_(front) · Motions · Calculator · Params

## Ledge

### Grabbing

- Automatic when airborne, near the ledge, not holding down (stick y <= -0.66), not in an attack or the early part of an air dodge.
- Range behind the fighter is 60% of the range in front.
- Snap animation: 19 frames, act on frame 20.
- **Two-frame**: when grabbing from below, the first 2 frames are vulnerable.
- Maximum hang: 360 frames after the snap by parameter; SmashWiki and Dragdown say 6.5 s (390) **(unverified) [U19]**. At the end the fighter drops in tumble.
- No regrab for 44 frames after letting go and 30 after being hit (parameter names). Dragdown says 60 and 45, SmashWiki 55 after a hit **(unverified) [U10]**.

### Intangibility

```
hang  = max(4, 60 * min(a, 300)/300 + 44 - 44 * min(p, 120)/120)
total = 19 + hang
```

a = frames airborne since last grounded or hit; p = percent. Total range 23 to 123.

| a | p | total |
|---|---|---|
| 0 | 0 | 63 |
| 300 | 0 | 123 |
| 0 | 120 | 23 |
| 300 | 120 | 79 |
| 150 | 60 | 71 |

- Letting go ends intangibility at once.

| Grab number without landing or being hit | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Snap and hang intangibility | yes | none | none | none | none | none |
| Getup option intangibility | 1 | 0.8 | 0.5 | 0 | 0 | 0 |
| Snap animation speed | 1 | 1 | 0.9375 | 0.875 | 0.8125 | 0.75 |

After 6 grabs the ledge cannot be grabbed until the fighter lands or is hit.

### Five options

| Option | Input | Intangible | Total |
|---|---|---|---|
| Neutral getup | stick toward stage | 1-31 to 1-33 | 32 to 34 |
| Attack | attack or special | 1-19 to 1-30, ends with the 3-frame hitbox | 55 |
| Roll | shield | 1-20 to 1-29 | 45 (animation data says 49) **(unverified) [U11]** |
| Jump | jump or up | 1-10 to 1-12 | 12 to 14, then free to act |
| Drop | away, or down to fast fall | none | acts at once |

Mario: getup 1-33/34, attack 1-26/55 (9%, hits 24-26), roll 1-25/45, jump 1-12/14. Percent does not slow any option.

Up jumps however slowly it is pushed, and a push during the snap counts when the snap ends. A stick already up when the ledge is grabbed has to be pushed again, or every recovery aimed up would jump at once (ours).

### Trump

- Grabbing an occupied ledge throws the holder off with no control for **28 frames**, horizontal speed 0.9.
- The trumped fighter gets no intangibility if it grabs the ledge again before landing.
- The holder avoids it by buffering an attack, jump or roll during the snap.

Sources: https://www.ssbwiki.com/Edge · https://www.ssbwiki.com/Edge_getup · https://www.ssbwiki.com/Edgeguarding · https://www.ssbwiki.com/Mario_(SSBU)/Edge_attack · Dragdown · UFD · Motions · Params

## Meteor smashes

- Launch angle 230 to 310.
- Airborne target: launched down. No meteor cancel; normal hitstun and tech rules apply.
- Grounded target, tumble knockback: bounces upward off the ground, untechable, hitstun unchanged. Launch speed is reduced by 5% per SmashWiki; a parameter (`damage_down_on_ground_y_speed_mul`) suggests vertical speed * 0.8 **(unverified) [U12]**.
- Grounded target, below tumble: hitstun only, no vertical launch.
- A meteor-smashed fighter with launch speed >= 3 is KO'd before the bottom blast line, about 25 units below the camera's bottom edge.

Sources: https://www.ssbwiki.com/Meteor_smash · https://twitter.com/Ruben_dal/status/1221151119172345858 · Params

## Ground movement

| Rule | Value |
|---|---|
| Walk | speed scales with stick tilt up to walk speed; any action available |
| Dash input | stick x >= 0.85, reached within 3 frames (ours, see Engine choices) |
| Initial dash | sets speed to dash speed at once; capped at 3 units per frame |
| Initial dash length | 7 to 15 frames by fighter, typically 10; +2 when reversing |
| Dash dance | reverse freely on frames 1-5 (UFD; SmashWiki counts 6); later reversals wait for the end of the dash |
| Buffered turn | a full push back during a dash or a run turnaround is kept until the fighter can turn, even if the stick is let go; a newer push replaces it (ours). A flick let go in the air is not kept, or air drift would turn into dashes |
| Same-direction re-dash | from frame 15 |
| During initial dash | no shield, no tilt. Allowed: jump, dash attack, dash grab, up smash. On frames 1-6, the flick window, a smash input gives the smash attack and stops the dash (ours) |
| Run | after the initial dash if held; shield, jump, dash attack, dash grab, up smash at once |
| Run stop | starts when the stick is let go (x < 0.25). About 19 frames of skid. No shield. A flick forward dashes from frame 5 (ours). Any grounded attack at once (jab, tilts, smashes), never a dash attack, even on the tick the stick is let go. Pushing back (x >= 0.66) turns it into a run turnaround |
| Run turnaround | can be cancelled into any grounded attack ("pivot cancel") or a jump, which keeps the speed of the run (reverse aerial rush) |
| Turn and jump | a full push back in the last 9 frames that no turn has answered turns a dash or a run around before it jumps (ours) |
| Late reverse aerial rush | a jump on frames 1-8 of a dash that came out of a run turnaround still leaves the ground facing back, with the speed of the dash (ours) |
| Standing turn | 11 frames of animation |
| Stick let go | springs past the center: for 4 frames after a push (x >= 0.5) to one side, a tilt below 0.5 to the other side turns nobody around. Attacks still follow it (ours) |
| Crouch | stick y <= -0.66. Knockback * 0.85, hitlag * 0.67 |
| Traction | speed lost per frame with no input |

There is **no perfect pivot**: turning out of a dash does not give a sliding standing state, because a flick let go always becomes a dash. Its use lives on in the pivot smash below, the pivot grab and the run-turnaround cancel.

### Movement techniques

Ours, freer than the reference: they reward practice with speed and spacing, and none of them is needed to play. Each one is made of ordinary inputs.

| Technique | Input | Result |
|---|---|---|
| Wavedash | jump, then an air dodge aimed at the ground | slides with 10 frames of lag, facing unchanged. Perfect, it lands on the tick it takes off: 14 frames in all. The shallower the angle, the longer the slide, but under 11.5 degrees the dodge winds up and is lost |
| Waveland | the same dodge just above a floor or a platform | the same slide, without the jumpsquat. Sliding off an edge at more than 1 unit per frame cancels the rest of the lag |
| Dash slide | down from frame 7 of a dash | a crouch that keeps the speed of the dash, with every standing option, shield included |
| Pivot smash | dash, flick back, smash on frames 1-3 of the new dash | the smash faces back and slides the way of the first dash, at 0.75 of the dash speed |
| Skid dash | flick forward from frame 5 of a run stop | a new dash, instead of waiting for the end of the skid |

### Soft platforms

- Passable from below. Tap down (stick y <= -0.6875 within 6 frames) while standing or walking to drop at 0.5 units per frame downward. A tap that is seen on its way, already past the crouch threshold, still drops.
- No drop while running, attacking, crouching or shielding. Duration of the drop before acting: about 2 frames (parameter name) **(unverified) [U13]**.
- A falling fighter holding down passes through. Tumbling fighters land on them.

Sources: https://www.ssbwiki.com/Dash · https://www.ssbwiki.com/Dash-dancing · https://www.ssbwiki.com/Crouch · https://www.ssbwiki.com/Platform · Dragdown · UFD · Motions · Params

## Jumps and air movement

| Rule | Value |
|---|---|
| Jumpsquat | 3 frames, whole cast except one fighter |
| Short hop | jump released before jumpsquat ends, or two jump buttons pressed together |
| Aerial input during jumpsquat | always a short-hop aerial |
| Full hop rise | at least 55% of its height in the first 4 frames |
| Short-hop aerial damage | * 0.85 until landing or a midair jump |
| Midair jumps | 1 for most fighters, up to 5. Restored by landing, ledge grab or being grabbed. Not by being hit |
| Horizontal air speed | `vx += (base + add * abs(stick)) * sign(stick)`, limited to air speed |
| Air friction | only with a neutral stick |
| Gravity | subtracted from vy each frame down to -fall speed |
| Fast fall | tap down (y <= -0.66 within 4 frames) while vy <= 0; vy becomes the fast-fall speed at once |
| Fast fall speed | 1.6 * fall speed for most fighters |
| Fast fall blocked | tumble, air dodge. An aerial attack can be used during one |
| Hard limits | horizontal 2.5, vertical 10, for drift and momentum. A speed set by a move raises the limit on that axis, until its next speed event or its end |

Jump curve that reproduces measured air times (third-party fit, not game code) **(unverified) [U14]**:

```
full hop:  rise J/4 per frame for 4 frames, then v0 = sqrt(2*g*(H - J)) + g/2
short hop: v0 = sqrt(2*g*h) + g/2
each frame: v = max(v - g, -fallSpeed); y += v
```

J = initial rise (0.55 * H), H = full-hop height, h = short-hop height, g = gravity.

### Landing

| Landing | Lag |
|---|---|
| Soft | 1 frame |
| Hard | 2 to 5 frames by fighter (Mario 3), after falling at full speed for 4 or more frames (Bowser 7) |
| Aerial attack | per-move landing lag |
| Aerial in its autocancel window | same as an ordinary landing |
| Neutral / directional air dodge | 10 / 11 to 19, 10 for a wavedash |
| Helpless fall | 29 frames of animation by default; moves override it |

UFD lists soft 2 and hard 4 because it counts the frame on which the fighter can act.

- Each aerial has a landing-lag window. Outside it (first frames and late frames) it autocancels. Example: Mario neutral aerial, landing lag 6, autocancels on frames 1-2 and from 39.

### Wall jump

- Only some fighters. Flick the stick away from the wall (x >= 0.8 within 3 frames).
- 5 frames of startup, no air control for 4 frames. Mario: 1.3 horizontal, 2.3 vertical.
- Each further wall jump before landing: speed * 0.96. Does not use the midair jump.

Sources: https://www.ssbwiki.com/Jump · https://www.ssbwiki.com/Short_hop · https://www.ssbwiki.com/Fast_fall · https://www.ssbwiki.com/Air_acceleration · https://www.ssbwiki.com/Auto-canceling · https://www.ssbwiki.com/Wall_jump · Dragdown · UFD · Params · fit: https://github.com/krishhgg/coolmathsmash/blob/main/docs/physics-reference.md

## Attacks

| Type | Input | Rule |
|---|---|---|
| Jab | attack, neutral stick | 1 to 3 hits, or a rapid jab ended by a finisher |
| Tilts | stick >= 0.25 + attack | forward, up, down |
| Dash attack | attack during dash or run | not once the run is let go, see Run stop |
| Smash attacks | flicked stick + attack, C-stick, or attack + special | chargeable; forward, up, down |
| Aerials | attack in the air, 0.4 stick for direction | neutral, forward, back, up, down |
| Specials | special + direction | neutral, side, up, down |
| Final Smash | optional, meter below | |

**Smash charge**: `charge = 1 + 0.4 * f/60` for f = 0 to 60 frames, then up to 120 more frames held at 1.4 with no further gain. Release starts the remaining startup. Per-move exceptions exist (for example 1.2 maximum).

**Hitbox selection**
- When several hitboxes of one attack touch the same target on the same frame, the lowest hitbox ID wins. This is how sweetspots and sourspots are ordered.
- Each hitbox carries: ID, frames, damage, angle, growth, base or set knockback, hitlag and SDI multipliers, extra shield damage, effect, clank and rebound flags, facing rule, air/ground target filter.
- One attack hits one target once. Multi-hits use separate hit groups or a rehit interval.
- Late hits are later hitboxes with lower damage in the same group.
- A disjoint is a hitbox with no hurtbox on the same area.

**Grounded and aerial specials**
- A special may be two different moves, one started on the ground and one in the air, as in Ultimate. Both count as one attack for staling and for the Signature.

**Turnaround and B-reverse**
- Turnaround special: hold back up to 9 frames before a neutral special to face the other way; momentum kept.
- B-reverse: flick back within the first frames of a special to flip facing and horizontal momentum. 4 frames by parameter, 5 per Dragdown **(unverified) [U15]**. The stick may take 3 frames to get there (x >= 0.66, ours), like a dash.
- Reverse up special: during the startup of an up special, on the ground, in the air or out of shield, the stick leaning back (x >= 0.4, ours) turns the fighter around, momentum kept. The facing follows the stick up to and including the frame on which the move strikes or sets off, then it is locked (ours).

**Footstool**: jump while above an opponent's head, the nearest one if there are several. Airborne victim: tumble, techable. Grounded victim: briefly stunned. No damage. Each repeat before landing rises 0.75 as much. Not possible for 16 frames after attacking.

**Final Smash meter** (optional rule): 2000 points; +1 per 15 frames, +9 per 1% taken, +3 per 1% dealt. When full it drains after 20 s. Meter Final Smashes are weaker than Smash Ball ones: damage typically * 0.7, knockback * 0.91 to 0.98.

Sources: https://www.ssbwiki.com/Smash_attack · https://www.ssbwiki.com/Hitbox · https://www.ssbwiki.com/B-reversing · https://www.ssbwiki.com/Footstool_jump · https://www.ssbwiki.com/Final_Smash_Meter · Dragdown · Params

## Clank and priority

Let D1 >= D2 be the damages of the two overlapping hitboxes, before the 1v1 multiplier.

| Pair | D1 - D2 <= 9 | D1 - D2 > 9 |
|---|---|---|
| Ground vs ground | both stop and rebound | weaker stops and rebounds; stronger continues and can hit from the next frame |
| Ground vs projectile | attack rebounds, projectile destroyed | weaker one stops or is destroyed |
| Aerial vs projectile | aerial continues, projectile destroyed | stronger projectile continues, else destroyed |
| Projectile vs projectile | both destroyed | weaker destroyed |
| Aerial vs ground or aerial | no interaction: both can hit | same |

- Rebound: freeze for the hitlag of the stronger attack, then `min(58, floor((floor(D1) + 4) * 15/8))` frames, same for both. D1 = 5, 10, 15, 27 gives 16, 26, 35, 58.
- Electric multiplies the freeze only for the fighter whose own hitbox is electric.
- Per-hitbox flags: **transcendent** (never clanks), **trample** (clanks but the user never rebounds).
- Grab vs hitbox: see Grabs.
- An attack that meets several others on one tick is settled against all of them at once, so no player slot has an advantage.
- Several hits on one fighter in one tick: shields first, then bodies, weakest first, by real damage: staleness, charge, short hop and Signature bonus included. A parry or a shield break holds for the whole tick.
- A Signature is judged on the strokes present before the tick. Only the strongest smash or special of its owner spends them.
- Exact ties are settled by the parity of the tick, never by a fixed slot: equal hits on one fighter, or two fighters on the same spot with the same past and facing.

Sources: https://www.ssbwiki.com/Priority · Dragdown · Params

## Projectiles, reflectors, counters

- A projectile is an entity with its own hitbox, speed, gravity and lifetime. Only the target gets hitlag. Shieldstun uses 0.29.
- **Reflectors**: ownership flips; damage and speed multiply per reflection (damage 1.2 to 2.0, typically 1.4; speed 1.0 to 2.5, typically 1.3; lifetime restarts at 0.5 to 1.25 of the projectile's full length, not cumulative). At most 7 reflections per projectile, then it disappears. A reflector has a maximum damage it can reflect, 50 for most; a stronger projectile ignores the reflector and hits.
- **Counters**: during the active window, an incoming hit is cancelled and answered with damage `clamp(incoming * m, min, max)`, m commonly 1.2 to 1.5, min commonly 8 to 10, max commonly 50. The incoming value excludes the 1v1 multiplier.

Sources: https://www.ssbwiki.com/Reflection · https://www.ssbwiki.com/Counterattack · https://www.ssbwiki.com/Projectile · UFD (reflector table)

### Echoes (our own rule)

A bell hit of a smash, a throw or a special leaves an echo at its point of impact. Jabs, tilts, dash attacks and aerials leave none: quick moves pay for themselves with their frame data.

- The echo waits until its victim leaves the hitlag of that hit, then 16 frames more, and rings. Nothing shows or sounds during the hitlag. Counted from the hit, it would strike a victim still frozen in place and replace its launch.
- It sends whoever is still there toward the current position of its owner, not toward where she stood at the hit. A shield slides the same way. On the exact same spot, it sends opposite to her facing.
- **It never prevents a KO.** A hit that draws in passes over a fighter still frozen by the hit that launches it, and over one whose launch crosses a blast line before its hitstun ends.
- Only a hit of the fighter leaves one, and only on a body: an echo, the wave of Toll and a blocked hit leave none.
- An echo enters the stale queue with the hit it comes from, once.
- The wave of Toll draws in the same way, toward whoever owns it: once reflected, toward the reflector. It leaves on the first active frame of the blow, so it passes whoever the blow has just frozen, and the blow decides their launch.

### Quills on threads (our own rule)

Istra carries five quills in her crest, each tied to her hand by a thread. A thrown quill plants, and a pull brings every planted one back in a straight line. The whole thread is the blade: it strikes everyone between the quill and her hand as soon as it goes taut.

| Rule | Value |
|---|---|
| Quills in a full crest | 5 |
| Planted quill answers a pull | from 12 frames after it stuck |
| Stays in the stage, or hanging in the air | 480 frames |
| Stays in a body | 300 frames, at most 3 in the same one |
| Grows again | 120 frames after it fell or broke, 45 after she reeled it in from the void, 240 after a reflector took it |
| Pull | 4.5 units per frame, oldest first, one quill every 2 frames |
| Hits of one pull on one victim | two that draw it in, then a burst that launches. Never a fourth |
| Draws in | set knockback 90 toward her at 58 degrees, the same for every weight: always a tumble |
| Throw held | up to 20 frames, 28 units for a tap to 60 for a full charge |
| Shaken out | a hit of 10% or more on Istra drops every quill planted in a body |

- A planted quill has no hitbox. It hurts on its way out and on its way back.
- A thrown quill that hits a body stays in it, at the place it touched, and moves with it. On a shield, a counter or an invincible body it drops on the floor in front of them, and plants there.
- One thrown past the stage is reeled in once it is 5 units below the lowest floor. One that was knocked loose falls until the blast line. The quill of Lifeline weighs nothing: it hangs where its flight ends, and an attack that touches it knocks it down. She follows it in 14 frames. When the underside of a stage stops it, she keeps the course she aimed for.
- A quill coming back passes through every victim, shields included, cannot be reflected and never clanks. It ignores a fighter whose launch will KO, as an echo does.
- One pull is one use of the move for staling, whatever comes back.
- Reflected, a quill loses its thread. It belongs to the reflector and ends like any other projectile.
- The point of Lancet and the second stitch of Cross-Stitch leave a quill in their victim. The rest of the arm does not.
- Quills vanish with their owner, and their threads snap. A quill in a fighter who is KO'd goes back to growing.

### Rows of scales (our own rule)

Kawara's rolling lights his scales one row at a time, from the tail to the shoulders. His next heavy blow spends every lit row. Speed is what he threatens with, and both players can read it on his back.

| Rule | Value |
|---|---|
| Rows | 3 at most |
| Lit by | 16 frames of roll on the ground, in one roll or several; a blow or a shot stopped while closed |
| Goes out | one row after 70 frames without rolling, then one more every 70 |
| Spent by | the three smashes and Ridge Punch, all at once on frame 1. Chimney spends them for height |
| Each row adds | 7% damage, 4% knockback, 3 units of slide during the startup |
| With three rows | the startup ignores the knockback of hits up to 8%, the charge included |
| All lost | when he is grabbed, and with the stock |

- Tilts, aerials, grabs and throws spend nothing.
- **Roll** (Rooffall): the ball goes from 1.5 to 2.6 units per frame in 33 frames, for 90 frames at most, and cannot turn round. Attack unrolls it into Ridge Punch, down (with or without attack) into Ridge Slam, jump leaves it with all of its speed, and letting go brakes for 18 frames.
- A shield stops the ball and sends it back at 1.2 units per frame, open for 20 frames. An attack of 9% or more, or a blade of any strength, goes through the ball. A weaker one clanks with it, which stops it. A shot hits it: a ball has nothing to parry with.
- Past an edge the ball falls, without lighting anything. It can still be left by all four ways. Out of the air it starts at 1 unit per frame.
- **Closed** (Storm Shutters): from frame 6, for 12 to 60 frames. He takes 40% of the damage and no knockback, shots break on him, and each attack or shot lights one row however many times it hits. He cannot walk, jump or shield. A grab beats it like any other stance.
- **Climb** (Chimney): 46 units straight up in 13 frames, plus 4 for each row.
- **Travelling with a victim** (Under the Eaves): 28 units along the ground in 26 frames, plus 4 for each row, which stay lit. The stick of the victim adds or takes away up to a third. It stops at an edge.
- In the air, attacker and victim fall at 4 units per frame. They open on the first floor or, past the edge, at the height of the nearest ledge. Caught lower than that, they open on the spot.

### Moult, tail and page (our own rule)

Vellum sheds his skin where he stands. The moult is blank paper: it never walks, and repeats his attacks a moment later. It is worth one clap, or as many trades as he can make while it stands.

| Rule | Value |
|---|---|
| Moults per Vellum | 1 |
| Stands for | 600 frames, or until it has taken 12% |
| Grows again | 300 frames after it is gone |
| Copies | tilts and smashes, 14 frames after his, held as long as his for a smash |
| Damage of a copy | x 0.6, same angle and knockback formula |
| Trade | both blank on frames 3-8, places change on frame 5, intangible on 4-6, one every 90 frames |
| Close the Book with the moult | up to 45 units away and 6 units of height, crosses on frames 12-20 and stops 13 units from him |
| First page | set knockback 34 toward the other page, and freezes nobody |
| Tail grows again | 360 frames after it is thrown |
| Without a tail | ground speed x 1.1, and the short version of five moves |
| Tail on the floor | 240 frames, trips below 60%, throws up from 60% on |
| Climb the Margin | 46 units on frames 9-28 in the direction held, then stuck for up to 24 frames |
| Hold on a wall | up to 60 frames, once per airtime |

- A copy starts 14 frames after his move whatever happens to him in between, from where the moult stands on that frame. It faces the way the moult was laid. It always uses the move with the tail.
- A blow and its copy are one use of the move for staling. A copy does not count as his own hit for hitlag: only the moult freezes.
- Any blow on the moult stops its copy and freezes the attacker. Grabs pass through it, and it never clanks. Its 12% counts the damage of the attacks before the 1v1 multiplier.
- He keeps his speed through a trade. The moult keeps its facing, and falls at 0.7 units per frame when it has no floor. It is lost past a blast line.
- The second page to touch a victim is the clap: 9%, nearly straight up. It spends the moult, even on a shield. A page stopped by a blow leaves the other one alone, for 7%.
- Any attack sweeps a tail that lies on the floor, without a clank.
- When he is KO'd the moult goes with him, and he comes back with a new one.
- He is helpless after Climb the Margin, and not after a hold on a wall.

## Armor and invulnerability

| Type | Rule |
|---|---|
| Super armor | no knockback or flinch, whatever the hit |
| Damage-based | ignores knockback if the hit's damage <= threshold (before the 1v1 multiplier); otherwise full knockback |
| Knockback-based | ignores knockback if KB <= threshold; otherwise full knockback, or KB minus the threshold for the subtractive kind |
| Cumulative | damage-based with a pool that breaks after enough total damage |
| Intangible | hitboxes pass through; no hitlag for anyone |
| Invincible | the hit connects, attacker gets hitlag, no effect on the target |

- Armored fighters still take full damage and full hitlag. Grabs ignore armor. Windboxes still push.

Sources: https://www.ssbwiki.com/Armor · https://www.ssbwiki.com/Invincibility · https://www.ssbwiki.com/Intangibility · Dragdown

## KOs, stocks and respawn

### Blast lines

| Side | KO condition |
|---|---|
| Left, right | crossed at any time |
| Bottom | crossed at any time; earlier for a meteor-smashed fighter (see Meteor smashes) |
| Top | only while being launched, with initial launch speed >= 2.4. Otherwise the fighter flies above it safely |

Reference stage bounds, origin at stage center on the ground:

| Stage | Left / right | Top | Bottom | Camera left-right / top / bottom | Main stage half-width |
|---|---|---|---|---|---|
| Battlefield | -240 / 240 | 192 | -140 | ±170 / 130 / -80 | 80 |
| Final Destination | -240 / 240 | 180 | -140 | ±180 / 130 / -60 | 80 |

Battlefield platforms: two at height 24.1, x from 24.8 to 59.4 on each side; one at height 47.2, x from -17.3 to 17.3.

Every stage has four forms: its original layout, and three competitive ones whose ground is the same everywhere (`data/forms.ron`).

| Form | Platforms | Bounds |
|---|---|---|
| Flat | none | Final Destination |
| 2 platforms | the two low ones of Battlefield | Battlefield |
| 3 platforms | those of Battlefield | Battlefield |

- Outside the camera: 1% per 60 frames, up to 150%.

### Star and screen KOs (top line)

- Launch speed > 4.7: ordinary instant KO.
- Launch speed <= 4.7: Star KO, or at random a Screen KO. Odds **(unverified) [U16]**.
- Star KO lasts about 2 s (140-frame flight).

### Stocks and timer

- Losing a stock resets percent to 0 and empties the stale queue.
- A fall counts as a self-destruct only if no opponent hit the fighter in the last 3 minutes (10800 frames). Landing does not clear the credit.
- At time out: most stocks wins. Equal stocks: sudden death, one stock each at 300%. Percent is not a tiebreaker in the game; tournaments usually replace sudden death with their own rule.
- Both fighters losing their last stock on the same frame is also a tie. A tie inside sudden death picks a random winner.

### Respawn

| Step | Frames |
|---|---|
| KO to platform appearing | 60 |
| Platform descends, no control | 60 |
| Maximum time on it | 240 more (5 s in all) |
| Intangible on it | always |
| Invincible after leaving | 120 if leaving early, 60 if waiting to the end |

The invincibility starts to shrink after 120 frames of waiting. The shape between 120 and 60 is assumed linear **(unverified) [U17]**. Any action leaves the platform; the fighter counts as airborne on it.

Sources: https://www.ssbwiki.com/Blast_line · https://www.ssbwiki.com/Star_KO · https://www.ssbwiki.com/Screen_KO · https://www.ssbwiki.com/Revival_platform · https://www.ssbwiki.com/Magnifying_glass · https://www.ssbwiki.com/Sudden_Death · https://www.ssbwiki.com/Self-destruct · Calculator (Data/Stages/ssbustagedata.json) · Dragdown · Params

## Input

| Rule | Value |
|---|---|
| Buffer | a press up to 9 frames before the fighter can act runs on the first actionable frame |
| Held buffer | an input held into the 9-frame window also runs, however early it was pressed. A C-stick counts like a button |
| Buffered flicks | a dash flicked on the ground during a move, landing lag or a dodge, and a roll or spot dodge (shield and flick together), are kept for the same 9 frames even if the stick is let go. A newer direction replaces the dash |
| Not bufferable | full-hop aerial; neutral getup and drop from the ledge |
| Buffer priority | special > shield > attack > jump > stick; on the ledge jump > attack > roll. Documented for the previous game's identical system **(unverified) [U18]** |
| Jump and attack both buffered | a jump button pressed before the attack, or at most 2 frames after it, comes first; the aerial follows, however long the jump takes to leave the ground. Up flicked for an up smash still smashes when the attack came at most 3 frames after the jump, as it would unbuffered. In the air without a jump left, the attack comes out alone (ours) |
| Tap jump and attack both buffered | the up belongs to the attack: no jump is used. It never replaces a jump button already buffered (ours) |
| Smash flick window, forward | 6 frames (sensitivity low 5, high 7) |
| Smash flick window, up / down | 4 frames (3, 5) |
| Tap jump | stick y >= 0.7 within 3 frames. Option on/off; when off, up still jumps from the ledge |
| C-stick | assignable: smash, tilt or special. In the air: aerials |
| Attack + special | direct smash attack, option on/off. Both presses within 3 frames of each other (ours): holding one of them for longer leaves the other its own meaning |
| Remapping | every button can be assigned to attack, special, jump, shield, grab or taunt |

Sources: https://www.ssbwiki.com/Buffer · https://www.ssbwiki.com/Controls · https://www.ssbwiki.com/Tap_jump · https://www.ssbwiki.com/C-Stick · https://dragdown.wiki/wiki/SSBU/Controls · Params

## Fighter attributes

Calibration only. Ranges cover the 89 playable fighters in the 13.0.1 fighter table.

| Attribute | Min | Median | Max | Light (Fox) | Middle (Mario) | Heavy (Bowser) |
|---|---|---|---|---|---|---|
| Weight | 62 | 95 | 135 | 77 | 98 | 135 |
| Walk speed | 0.62 | 1.115 | 1.575 | 1.523 | 1.155 | 0.901 |
| Initial dash speed | 1.45 | 1.914 | 2.45 | 2.09 | 1.936 | 2.255 |
| Run speed | 1.18 | 1.72 | 3.85 | 2.402 | 1.76 | 1.971 |
| Traction | 0.076 | 0.11 | 0.138 | 0.115 | 0.102 | 0.104 |
| Air speed | 0.735 | 1.05 | 1.344 | 1.11 | 1.208 | 1.155 |
| Air acceleration, base + add | | | 0.13 total | 0.01 + 0.08 | 0.01 + 0.07 | 0.01 + 0.04 |
| Air friction | 0.00375 | 0.01 | 0.05 | 0.015 | 0.015 | 0.0075 |
| Gravity | 0.053 | 0.09 | 0.23 | 0.23 | 0.087 | 0.125 |
| Fall speed | 0.98 | 1.6 | 2.1 | 2.1 | 1.5 | 1.77 |
| Fast-fall speed | 1.568 | 2.528 | 3.36 | 3.36 | 2.4 | 2.832 |
| Full-hop height | 16.5 | 32.5 | 50.51 | 35 | 36.33 | 33 |
| Short-hop height | 10 | 16.02 | 22.11 | 16.4 | 17.54 | 15.7 |
| Midair jump height | 19.79 | 33.5 | 57.35 | 37 | 36.33 | 32.61 |
| Hard landing lag | 2 | 3 | 5 | 3 | 3 | 5 |
| Shield radius | 8 | 11.6 | 18.5 | 9.2 | 9.7 | 18.5 |

Fox is light but falls the fastest. A floaty light fighter (Jigglypuff) has weight 68, gravity 0.053, fall speed 0.98, air speed 1.332.

Air time in frames, short hop / full hop / short-hop fast fall / full-hop fast fall: Fox 24/36/17/27, Mario 40/56/28/39, Bowser 31/45/22/31.

Sources: Params (fighter_param 13.0.1) · UFD

## Engine choices

No source gives these values. They are ours: tune them by feel, here first, then in `blood/sim/consts.blood`.

| Value | Choice |
|---|---|
| Run turnaround | 20 frames. From frame 10, a flick the other way dashes; an earlier one is buffered until then |
| Dash flick | 3 frames. The reference value is 2, but a real stick sampled 60 times per second often needs 3 |
| Directional air dodge | 3 frames of windup, none when aimed at the ground, then 16 to cover its 20 units |
| Wall and ceiling tech | 6 frames before acting |
| Jab lock, weak hit | 24 frames (38 when strong, see U9) |
| Getup roll | intangible for 23 frames |
| Footstool | reach 3 sideways, 5 above and 4 below the victim's head, jump height 24, grounded victim stunned 20 frames |
| Screen KO instead of Star KO | 25% (see U16) |
| Countdown, end of match | 180 and 150 frames |
| Signature | at most 16 strokes. Every hit of a chain counts as the move that started it |
| Ground jump | keeps 0.85 of the ground speed, plus 0.25 * stick, limited to max(air speed, 0.85 * run speed). A squat that reaches an edge stops there and keeps the speed for the jump |
| Air jump | horizontal speed 0.9 * air speed * stick. Keeps 0.5 of the speed with a neutral stick |
| Backward air jump | stick held away from the facing: a backflip, with its own animation and hurtboxes. Same height, speed and facing as any air jump |
| Recovery under a stage | a rising move that can grab the ledge follows a sloped underside outward at its full speed. A flat one stops it, like any other move |
| Hitting a surface in tumble | freeze `2 + 2 * speed`, at most 20 frames. A knockdown keeps 0.4 of the speed |
| Body height, for ceilings and footstools | 0.65 crouching, 0.35 lying |
| Distances | tech roll 0.9 * roll, ledge roll 34, ledge getup 7. Defaults that a fighter can replace: roll 32, hold 9 |
| Counter | 12 frames of hitlag, then 8 intangible |
| Clank recoil speed | 0.6 |
| Projectile bounce | keeps 0.8 of the vertical speed |
| Autolink angle | 0.12 of the distance to the hitbox centre, plus 0.9 of the distance the attacker covered on this tick (not its speed: a slide under a stage turns it). Knockback limited to 12 to 75 |
| Launched body | turns 11 degrees per frame toward its flight, leans 0.9, spins from a launch speed of 4.2 |

## Unverified values

| ID | Value | What is known |
|---|---|---|
| U1 | Crouch 0.85 on set knockback | SmashWiki: no modifiers. Calculator: applied |
| U2 | Hitlag formula with 3 or more players | SmashWiki and Calculator place the factor differently |
| U3 | ASDI applied twice | one note in the parameter sheet |
| U4 | Shield regeneration delay of 10 frames | from the parameter name only |
| U5 | 31 intangible frames when standing up after a shield break | from the parameter name only |
| U6 | Grab clash: 10 freeze + 15 rebound frames | from the parameter names only |
| U7 | Floor tech speed limit of 3 | Calculator only |
| U8 | Jab lock upper knockback limit | Calculator only |
| U9 | Jab lock animation of 38 frames | one video guide |
| U10 | Ledge regrab lockouts, 44 and 30 frames | sources disagree: 60 after letting go; 45 or 55 after a hit |
| U11 | Ledge roll total, 45 frames | UFD 45, animation data 49 |
| U12 | Speed kept by a grounded meteor bounce | SmashWiki 0.95, parameter 0.8 |
| U13 | Platform drop lag of 2 frames | from the parameter name only |
| U14 | Jump curve formula | third-party fit to measured air times |
| U15 | B-reverse window, 4 frames | parameter 4, Dragdown 5 |
| U16 | Odds of Star KO against Screen KO | no source found |
| U17 | Respawn invincibility between 120 and 60 | end values confirmed, curve assumed |
| U18 | Buffer priority order | documented for the previous game |
| U19 | Maximum ledge hang | parameter 360 frames, two wikis 390 |
