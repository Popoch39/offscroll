# Audit of the simulation against docs/mechanics.md

Paths are relative to `blood/`, and `sim_fixture` stands for `tools/sim_fixture`. Nothing in the game code, its data or the doc has changed.

| Verdict | Rows |
|---|---|
| matches | 310, of which 80 had no test before this audit |
| differs | 23, for 23 differences |
| untested | 0 |
| reference only, nothing to check | 3 |

120 new tests, marked **new**: the formulas in `sim/reference_tests.blood` (`make test PKG=sim`), the situations in `tools/sim_fixture/reference_tests.blood` (`make test PKG=sim_fixture`).

## Differences

**Likely bug: none.** No difference comes with evidence of a mistake. 4 are on purpose, 19 are unknown.

Every line of the doc involved comes from `b28dca7` "Set up the workspace, project rules and documentation". Unless said otherwise, the code comes from `1ece62d` "Add the deterministic simulation" (no body), written the same day in Rust and carried over by `8a1a856` "build!: replace Rust with Blood (#1)": neither explains its differences.

### D1. Parry of a direct projectile

- **Doc**: the defender freezes 8 frames longer
- **Code**: 1 frame shorter, for every projectile (`sim/strike.blood:110`, `sim/consts.blood:73`, `sim/data.blood:417`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: on purpose (the comment of `HitDef.indirect` says "It only changes a parry. Projectiles all are.", and the test "parrying a projectile frees the defender one frame sooner" asserts it)
- **Player**: Parrying a shot from up close would hold you 9 frames longer, so its owner could follow it in and stay safe. Today a parried shot never costs you your turn.
- **Recommendation**: Update the doc: every projectile counts as indirect.

### D7. Grab hold during a freeze

- **Doc**: the hold drops by 1 every frame
- **Code**: it stops while the holder is in hitlag (`sim/grab.blood:263`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: on purpose (the test "a hold does not run down during the freeze of a pummel" says so)
- **Player**: Each pummel would use up about 14 frames of the hold: fewer free pummels before a throw, and the victim gets out sooner.
- **Recommendation**: Update the doc.

### D9. 1v1 multiplier on flat damage

- **Doc**: 1.2 on **all** damage taken
- **Code**: the 3% of a beaten grab, the 1% of a grab clash and the 1% outside the camera are added as they are (`sim/consts.blood:161`, `sim/consts.blood:156`, `sim/flow.blood:221`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: on purpose (the tests "an attack beats a grab and takes three percent", "two grabs bounce apart" and "camping outside the camera hurts" assert the plain values in matches of two)
- **Player**: Nothing anyone would notice: 3.6% instead of 3%.
- **Recommendation**: Update the doc: the multiplier is for hits.

### D18. Hitlag with 5 to 8 players

- **Doc**: four more factors
- **Code**: 3 and 4 players only (`sim/consts.blood:5`, `sim/knockback.blood:81`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: on purpose (`README.md` announces "Versus for two to four", and a match holds four fighters at most)
- **Player**: Nothing: such a match cannot exist.
- **Recommendation**: Update the doc: remove the four factors.

### D8. 1v1 multiplier in training

- **Doc**: 1.2 in every match of two without items
- **Code**: 1.0 in training (`sim/strike.blood:212`, `sim/downhill.blood:262`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body), then `2259282` "feat(sim): rows of scales, a held roll, a closed stance and throws that travel" for the copy in `downhill.blood`
- **Class**: unknown (the condition is explicit, but no comment, commit, test or doc gives a reason)
- **Player**: Training shows a sixth less damage than a real match of two: a combo that reads 50% there deals 60% in a match, so a match reaches KO percent in fewer hits than training suggests.
- **Recommendation**: Your call, the one that matters most. Recommended: fix the code, so that training teaches the percents of a match, after checking the percents of the combo trials. Otherwise write the exception in the doc.

### D6. Follow-up hits after a parry

- **Doc**: hits that arrive 1 frame apart are parried too
- **Code**: the parry ends the drop and makes the defender intangible: only hits of the same tick are parried, one that comes a frame later passes through (`sim/strike.blood:160`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (measured with a throwaway test: second attacks 1 and 2 frames later gave neither a parry nor a hit)
- **Player**: No damage either way. Each extra hit would add its own flash and freeze its attacker again, so parrying a fast multi-hit would be a little more rewarding.
- **Recommendation**: Update the doc.

### D4. Second shield button

- **Doc**: holding it, or special, tilts the shield without dodging
- **Code**: only special does: every shield button is the same input (`sim/shield.blood:4`, `sim/button.blood:7`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (the comment and the test speak of special only)
- **Player**: Players used to holding two triggers to angle their shield roll or jump by accident.
- **Recommendation**: Fix the code, with a second shield bit like the second jump button. It changes the inputs sent online, so it needs its own change.

### D5. Bounce thresholds

- **Doc**: in tumble, launch speed of 1 on walls and ceilings, downward speed of 0.8 on floors
- **Code**: only the part of the launch that goes into the surface counts, and floors also need hitstun. The fall of the fighter itself is ignored (`sim/hurt.blood:126`, `sim/hurt.blood:63`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (measured: a tumble that falls at 1.5 lies down without rebounding, and a launch of (0.9, 4) slides along a wall)
- **Player**: Every late tumble would rebound off the floor before lying down, which delays the getup and the tech chase. Grazing a wall while flying up would throw you back.
- **Recommendation**: Update the doc.

### D2. Height of a broken shield

- **Doc**: one height per fighter (Mario 44.1)
- **Code**: 44.1 for everyone, and 20 intangible frames at the launch that the doc does not mention (`sim/consts.blood:82`, `sim/consts.blood:81`, `sim/shield.blood:51`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (no trace of a reason)
- **Player**: Heavy fighters would come down sooner than light ones, so the time to prepare a punish would depend on who broke.
- **Recommendation**: Update the doc: one height, and the 20 frames.

### D3. Subtractive and cumulative armor

- **Doc**: two more kinds of armor
- **Code**: only super, damage and knockback armor by threshold exist (`sim/data.blood:364`, `sim/strike.blood:281`)
- **Commit**: none: never written. The simulation came with `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (not implemented, no trace of a decision)
- **Player**: Nothing: no fighter uses them.
- **Recommendation**: Update the doc: mark them as not implemented until a fighter needs one.

### D11. Grabbing the ledge

- **Doc**: automatic when airborne and near it
- **Code**: not while rising, not while a wall jump starts, and never in a neutral air dodge (`sim/ledge.blood:9`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (no comment)
- **Player**: Rising past a ledge would snap to it: recoveries get easier and jumping up next to the ledge gets sticky.
- **Recommendation**: Update the doc.

### D20. Initial dash

- **Doc**: jump, dash attack, dash grab, up smash
- **Code**: specials as well (`sim/act.blood:44`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (explicit in the table of allowed actions, without a reason)
- **Player**: Specials would wait up to 15 frames for the end of a dash: a slow, unresponsive approach.
- **Recommendation**: Update the doc: add specials to the list.

### D13. Jab lock during the knockdown bounce

- **Doc**: a **lying** fighter
- **Code**: the 25 frames of bounce before it count too (`sim/strike.blood:310`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (its comment says "A lying fighter hit weakly stays down", the code lists the bounce)
- **Player**: Locks would need a wait of up to 25 frames after the knockdown, which leaves far less time to reach the victim.
- **Recommendation**: Update the doc.

### D12. Standing up from the floor

- **Doc**: up or shield
- **Code**: a jump press too (`sim/hurt.blood:32`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (no comment)
- **Player**: A jump pressed on the floor would do nothing until the fighter gets up.
- **Recommendation**: Update the doc.

### D10. Light back roll, fully stale

- **Doc**: 49 frames in the table
- **Code**: 48: 32 * 1.5, the factor given by the doc itself a few lines below (`sim/shield.blood:81`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (the two values of the doc contradict each other, and the source is not in the repo. Every other cell of the table agrees with the factors)
- **Player**: One frame on the fifth back roll in a row, and only for a fighter with the dodges of Fox, which nobody has.
- **Recommendation**: Update the doc: 48.

### D17. Star and Screen KOs in training

- **Doc**: launch speed of 4.7 or less at the top line
- **Code**: always an instant KO in training (`sim/flow.blood:256`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (the condition is explicit, but no comment, commit, test or doc gives a reason)
- **Player**: Training would make you wait more than 2 seconds after a weak vertical KO before the next try.
- **Recommendation**: Update the doc.

### D19. Stun at 400% or more

- **Doc**: 0 frames
- **Code**: 1 frame (`sim/act.blood:89`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (the hold is 0, but the state still takes the tick on which it ends)
- **Player**: Nothing: one frame, at 400%.
- **Recommendation**: Update the doc.

### D22. DI on a nearly horizontal launch

- **Doc**: ignored on the forward side only
- **Code**: ignored on both sides (`sim/knockback.blood:140`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (the comment above explains the mirrored arithmetic, not this choice)
- **Player**: A hit that pulls someone toward its attacker along the ground could be bent by 10 degrees. Such hits are rare.
- **Recommendation**: Update the doc.

### D16. ASDI

- **Doc**: electric, paralyze and crumple hits
- **Code**: electric only, and the stick has to be pushed 0.7: the two other effects do not exist (`sim/fighter.blood:315`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (not implemented, no trace of a decision)
- **Player**: Nothing until a move paralyzes or crumples.
- **Recommendation**: Update the doc.

### D21. Smash flick sensitivity

- **Doc**: low and high options: 5 or 7 frames sideways, 3 or 5 up and down
- **Code**: 6 and 4 only, no option (`sim/consts.blood:389`, `sim/consts.blood:390`)
- **Commit**: none: never written. The simulation came with `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (not implemented, no trace of a decision)
- **Player**: A player who gets smashes instead of tilts, or the reverse, cannot adjust it.
- **Recommendation**: Update the doc now: mark it as not implemented. Worth adding as an option later.

### D14. Reeling

- **Doc**: 30% of the tumbles from 100% use another animation
- **Code**: no such variant (`sim/strike.blood:403`)
- **Commit**: none: never written. The simulation came with `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (cosmetic, no trace of a decision)
- **Player**: Some strong hits would show the victim spinning flat. No effect on play.
- **Recommendation**: Update the doc: remove it.

### D15. Flash of strong hits

- **Doc**: screen flash from KB 160
- **Code**: no flash by knockback. The picture turns to its negative on a hit that will KO (`sim/strike.blood:484`)
- **Commit**: none: never written. The negative came with `cf77578` "Add rendering, match view, audio and input"
- **Class**: unknown (CLAUDE.md asks for a cue on hits that will KO, and nothing says that it replaces this one)
- **Player**: Strong hits that do not kill would flash too, which makes the KO cue less clear.
- **Recommendation**: Update the doc: describe the KO cue instead.

### D23. Ledge after a trump (missing from the doc)

- **Doc**: 44 frames after letting go, 30 after a hit, nothing about a trump
- **Code**: 28 frames for the trumped fighter, the time without control (`sim/flow.blood:197`)
- **Commit**: `1ece62d` "Add the deterministic simulation" (no body)
- **Class**: unknown (no comment)
- **Player**: With 44 frames, a trumped fighter would fall 16 frames longer before regrabbing, so a trump would kill more often.
- **Recommendation**: Update the doc: add the 28 frames.

## Rules

### Conventions

| Rule | Code | Test | Verdict |
|---|---|---|---|
| First tick of an action is frame 1, `total N` acts on N+1 | `sim/fighter.blood:97` | frame advantage is hitstun minus recovery (`sim_fixture/combat_tests.blood:64`)<br>techs on the floor (`sim_fixture/knockdown_tests.blood:31`) | matches |

### Damage

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Percent from 0 to 999 | `sim/consts.blood:10` | percent stops at 999 (`sim_fixture/reference_tests.blood:56`) **new** | matches (was untested) |
| Percent added = base * charge * S * short hop * 1v1 | `sim/strike.blood:194`, `sim/combat.blood:46` | a hit follows the reference vector (`sim_fixture/combat_tests.blood:39`)<br>short hop aerials deal less damage (`sim_fixture/combat_tests.blood:196`)<br>smash charge raises damage up to 40 percent (`sim_fixture/combat_tests.blood:216`) | matches |
| Short-hop aerial 0.85 | `sim/consts.blood:11` | short hop aerials deal less damage (`sim_fixture/combat_tests.blood:196`) | matches |
| 1v1 multiplier 1.2, percent only, not on knockback or hitlag | `sim/consts.blood:12` | a hit follows the reference vector (`sim_fixture/combat_tests.blood:39`)<br>a counter answers with the incoming damage (`sim_fixture/combat_tests.blood:454`) | matches |
| 1v1 multiplier on **all** damage taken, in every match of two | `sim/strike.blood:202` | an attack beats a grab and takes three percent (`sim_fixture/grabs_tests.blood:300`)<br>two grabs bounce apart (`sim_fixture/grabs_tests.blood:313`)<br>camping outside the camera hurts (`sim_fixture/rules_tests.blood:258`) | **differs** D8, D9 |
| Knockback terms p and d see charge, 30% of the staleness, no 1v1 | `sim/knockback.blood:33` | matches the reference test vectors (`sim/knockback_tests.blood:18`)<br>a hit follows the reference vector (`sim_fixture/combat_tests.blood:39`) | matches |
| Stale queue of 9 slots, reductions 0.09 to 0.025, minimum 0.4695 | `sim/consts.blood:13` | stale queue runs from fresh to fully stale (`sim/knockback_tests.blood:85`) | matches |
| Freshness bonus 1.05 | `sim/consts.blood:14` | stale queue runs from fresh to fully stale (`sim/knockback_tests.blood:85`)<br>moves get stale and fresh again (`sim_fixture/combat_tests.blood:137`) | matches |
| A shield or a parry counts for 0.85 | `sim/consts.blood:15` | a blocked or parried move is stale for 0.85 of a hit (`sim_fixture/reference_tests.blood:1328`) **new** | matches (was untested) |
| One entry per use of a move | `sim/strike.blood:85` | a multi hit enters the stale queue once (`sim_fixture/combat_tests.blood:156`)<br>hitting two fighters counts as one use of the move (`sim_fixture/combat_tests.blood:704`) | matches |
| A pummel enters the queue | `sim/combat.blood:398` | a pummel enters the stale queue (`sim_fixture/reference_tests.blood:79`) **new** | matches (was untested) |
| Losing a stock empties the queue | `sim/flow.blood:292` | a stock lost empties the percent and the stale queue (`sim_fixture/reference_tests.blood:1284`) **new** | matches (was untested) |
| Rage 1.0 at 35% to 1.1 at 150%, knockback only | `sim/knockback.blood:15` | rage grows from 35 to 150 percent (`sim/reference_tests.blood:11`) **new**<br>rage and crouch scale knockback (`sim_fixture/combat_tests.blood:120`) | matches |

### Knockback

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Knockback formula and its 7 test vectors | `sim/knockback.blood:33` | matches the reference test vectors (`sim/knockback_tests.blood:18`)<br>a hit follows the reference vector (`sim_fixture/combat_tests.blood:39`) | matches |
| Crouching target 0.85 | `sim/consts.blood:25` | rage and crouch scale knockback (`sim_fixture/combat_tests.blood:120`)<br>modifiers scale the whole knockback which stops at 2500 (`sim/reference_tests.blood:24`) **new** | matches |
| Launch rate option | `sim/strike.blood:225` | the launch rate of the match scales knockback (`sim_fixture/reference_tests.blood:61`) **new** | matches (was untested) |
| No bonus on a target that charges a smash | `sim/strike.blood:202` | charging a smash does not raise the knockback taken (`sim_fixture/reference_tests.blood:68`) **new** | matches (was untested) |
| Set knockback ignores percent, damage, staleness, rage and launch rate | `sim/knockback.blood:33` | set knockback ignores percent damage and modifiers (`sim/reference_tests.blood:17`) **new**<br>set knockback ignores percent and is not sped up (`sim_fixture/combat_tests.blood:682`) | matches |
| Zero knockback: no hitstun, no victim hitlag | `sim/strike.blood:202` | a hit without knockback only freezes the attacker (`sim_fixture/combat_tests.blood:672`) | matches |
| Capped at 2500 | `sim/consts.blood:23` | modifiers scale the whole knockback which stops at 2500 (`sim/reference_tests.blood:24`) **new** | matches (was untested) |
| Knockback-reducing armor subtracts its value | `sim/strike.blood:281` | armor takes the damage without the knockback (`sim_fixture/combat_tests.blood:417`) | **differs** D3 |
| Screen flash from 160 (cosmetic) | `sim/strike.blood:484` | none | **differs** D15 |

### Launch

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Speed = KB * 0.03, 8.3 at most on the ground | `sim/consts.blood:18`, `sim/consts.blood:20` | matches the reference test vectors (`sim/knockback_tests.blood:18`)<br>a slide is capped at 8.3 and a flat one loses a fifth (`sim/reference_tests.blood:53`) **new** | matches |
| Loses 0.051 per frame along the launch, each axis stops at 0 | `sim/consts.blood:19`, `sim/knockback.blood:162` | a launch loses 0.051 along its direction and each axis stops at zero (`sim/reference_tests.blood:76`) **new** | matches (was untested) |
| A sliding target is slowed by its traction | `sim/movement.blood:4` | a target that slides is slowed by its traction (`sim_fixture/reference_tests.blood:1268`) **new** | matches (was untested) |
| No air drift during the launch, gravity still builds | `sim/hurt.blood:4` | the stick does not move a launched body (`sim_fixture/reference_tests.blood:99`) **new**<br>a launched body moves then slows then falls (`sim_fixture/reference_tests.blood:1256`) **new** | matches (was untested) |
| Order: move, decay, gravity | `sim/movement.blood:170` | a launched body moves then slows then falls (`sim_fixture/reference_tests.blood:1256`) **new** | matches (was untested) |
| Vertical boost 5 * (gravity - 0.075), tumble only, not from 70 to 110, not weight independent | `sim/knockback.blood:114` | gravity lifts a tumble launch unless it is vertical or weight independent (`sim/reference_tests.blood:60`) **new** | matches (was untested) |
| Launch from 70 to 110: common gravity 0.074928, fall speed 1.8 | `sim/consts.blood:28`, `sim/knockback.blood:127` | a vertical launch falls with a gravity of its own (`sim_fixture/reference_tests.blood:87`) **new** | matches (was untested) |
| 361: 38 airborne; 0, ramp, 38 at 60 and 88 on the ground | `sim/knockback.blood:94` | sakurai angle depends on knockback and height (`sim/knockback_tests.blood:101`)<br>the sakurai angle climbs from 60 to 88 (`sim/reference_tests.blood:45`) **new** | matches |
| 0 and 180 leave at 32 from KB 120 | `sim/knockback.blood:94` | a horizontal hit of 120 leaves the ground at 32 degrees (`sim/reference_tests.blood:39`) **new** | matches (was untested) |
| 0 on the ground: speed * 0.8 | `sim/consts.blood:22` | a slide is capped at 8.3 and a flat one loses a fifth (`sim/reference_tests.blood:53`) **new** | matches (was untested) |
| 362: from the hitbox to the body | `sim/gather.blood:87` | angle 362 goes from the hitbox to the body (`sim_fixture/combat_tests.blood:182`) | matches |
| 363 to 368: autolink | `sim/gather.blood:126` | an autolink carries the victim along on both sides (`sim_fixture/combat_tests.blood:170`) | matches |
| Side: away from the attacker, or forced by the hitbox | `sim/strike.blood:202` | a vertical launch turns nobody round (`sim_fixture/grabs_tests.blood:115`)<br>aerials trade and both fighters take the full hit (`sim_fixture/combat_tests.blood:400`) | matches |

### Hitstun

| Rule | Code | Test | Verdict |
|---|---|---|---|
| floor(max(KB * 0.4, 5)) - 1, at least 4 | `sim/knockback.blood:67` | tumble starts at 80 and hitstun never goes under four frames (`sim/reference_tests.blood:32`) **new**<br>frame advantage is hitstun minus recovery (`sim_fixture/combat_tests.blood:64`) | matches |
| Tumble speed-up table, 31 at KB 80 to 74 at KB 300 | `sim/knockback.blood:57` | hitstun matches the reference table (`sim/knockback_tests.blood:46`)<br>a strong hit tumbles for the reference hitstun (`sim_fixture/combat_tests.blood:70`) | matches |
| The speed-up keeps the path | `sim/knockback.blood:48` | the speed up of tumble hitstun does not change the path (`sim_fixture/combat_tests.blood:85`) | matches |
| Set knockback is not sped up | `sim/knockback.blood:67` | tumble starts at 80 and hitstun never goes under four frames (`sim/reference_tests.blood:32`) **new**<br>set knockback ignores percent and is not sped up (`sim_fixture/combat_tests.blood:682`) | matches |
| Landing during light hitstun lasts the remaining hitstun + 1 | `sim/movement.blood:211` | landing in light hitstun lasts as long as the hitstun (`sim_fixture/knockdown_tests.blood:200`) | matches |
| A bounce leaves 0.8 of the hitstun | `sim/consts.blood:181` | a missed wall tech bounces (`sim_fixture/knockdown_tests.blood:126`)<br>a launch too fast bounces off the floor (`sim_fixture/knockdown_tests.blood:79`) | matches |
| Early air dodge: 40 frames and speed under 2.5; aerial: 45 and 2.0 | `sim/consts.blood:29`, `sim/consts.blood:30` | long hitstun is escaped early once slow enough (`sim_fixture/knockdown_tests.blood:325`) | matches |

### Tumble

| Rule | Code | Test | Verdict |
|---|---|---|---|
| From KB 80 | `sim/consts.blood:24` | tumble starts at 80 and hitstun never goes under four frames (`sim/reference_tests.blood:32`) **new**<br>no influence on a hit that does not tumble (`sim_fixture/combat_tests.blood:266`) | matches |
| After hitstun: every air action, no fast fall | `sim/hurt.blood:4` | a tumble can act but not fast fall (`sim_fixture/knockdown_tests.blood:345`) | matches |
| Landing without a tech is a knockdown | `sim/hurt.blood:63` | a missed tech ends lying down with every option (`sim_fixture/knockdown_tests.blood:173`) | matches |
| Reeling variant, 30% from 100% (cosmetic) | `sim/strike.blood:403` | none | **differs** D14 |

### Hitlag

| Rule | Code | Test | Verdict |
|---|---|---|---|
| floor((dmg * 0.65 + 6) * h * e * s), 30 at most | `sim/knockback.blood:81` | matches the reference test vectors (`sim/knockback_tests.blood:18`)<br>hitlag multipliers and caps (`sim/reference_tests.blood:106`) **new** | matches |
| Multiplier 0: none; electric 1.5 | `sim/consts.blood:54` | hitlag multipliers and caps (`sim/reference_tests.blood:106`) **new**<br>an electric hit freezes longer (`sim_fixture/combat_tests.blood:318`) | matches |
| Shield 0.67, a multiplier under 1 counts as 1 | `sim/consts.blood:55` | a shield keeps two thirds of the hitlag and ignores a multiplier under one (`sim/reference_tests.blood:119`) **new** | matches (was untested) |
| Crouch 0.67, after the cap | `sim/consts.blood:26` | hitlag multipliers and caps (`sim/reference_tests.blood:106`) **new** | matches (was untested) |
| 3 and 4 players: k = 0.925 and 0.862 over 10 frames | `sim/knockback.blood:81` | more than two players shorten a hitlag of more than ten frames (`sim/reference_tests.blood:125`) **new** | matches (was untested) |
| 5 to 8 players | `sim/consts.blood:5` | none | **differs** D18 |
| Both freeze alike; a projectile freezes its target only | `sim/strike.blood:76` | a hit follows the reference vector (`sim_fixture/combat_tests.blood:39`)<br>a projectile freezes only its target (`sim_fixture/combat_tests.blood:491`) | matches |
| Invincible: attacker only. Intangible: nothing | `sim/strike.blood:72` | an invincible body only freezes the attacker and an intangible one does nothing (`sim_fixture/combat_tests.blood:438`) | matches |
| No pushing during hitlag | `sim/grab.blood:327` | nobody is pushed during hitlag (`sim_fixture/frozen_tests.blood:86`) | matches |

### DI, LSI, SDI

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Deadzone 24, saturates at 120 | `sim/consts.blood:381`, `sim/consts.blood:382` | every stick ends on the circle at most in the same direction (`sim_fixture/sticks_tests.blood:261`) | matches |
| DI: tumble only, read on the last frame of hitlag, 9.74 degrees at most | `sim/knockback.blood:132`, `sim/fighter.blood:315` | directional influence turns the launch and changes its speed (`sim_fixture/combat_tests.blood:255`)<br>di turns a launch by at most ten degrees (`sim/knockback_tests.blood:93`)<br>no influence on a hit that does not tumble (`sim_fixture/combat_tests.blood:266`) | matches |
| No DI within 0.17 rad of horizontal, forward side | `sim/knockback.blood:132` | no di within 0.17 radians of horizontal (`sim/reference_tests.blood:84`) **new** | **differs** D22 |
| LSI 1.095 up, 0.92 down | `sim/consts.blood:34`, `sim/consts.blood:35` | lsi follows the height of the stick (`sim/reference_tests.blood:92`) **new**<br>directional influence turns the launch and changes its speed (`sim_fixture/combat_tests.blood:255`) | matches |
| No LSI when the angle after DI is in 65-115 or 245-295 | `sim/knockback.blood:132` | no lsi once di has made the launch vertical (`sim/reference_tests.blood:98`) **new** | matches (was untested) |
| SDI: 2 units, stick at 0.7, from hitlag frame 2, every 4 frames | `sim/consts.blood:36`, `sim/fighter.blood:327` | smash di moves two units every four frames (`sim_fixture/combat_tests.blood:274`) | matches |
| SDI: 16 inputs at most | `sim/consts.blood:42` | a hit takes sixteen smash di inputs at most (`sim_fixture/reference_tests.blood:143`) **new** | matches (was untested) |
| SDI: multiplier of the hitbox, 1.15 per 5 hits in a row | `sim/consts.blood:46` | smash di follows the hitbox and grows every five hits in a row (`sim_fixture/reference_tests.blood:154`) **new** | matches (was untested) |
| SDI: a new octant is an input | `sim/buffer.blood:310` | every new octant of the stick is an input (`sim_fixture/sticks_tests.blood:227`) | matches |
| SDI on the ground: horizontal, up on frame 2 of a launching hit | `sim/fighter.blood:327` | smash di of a grounded target is horizontal (`sim_fixture/combat_tests.blood:313`) | matches |
| SDI up at any time: electric, or after 20 hits | `sim/consts.blood:48` | late smash di lifts a grounded target from an electric hit or after twenty (`sim_fixture/reference_tests.blood:168`) **new** | matches (was untested) |
| ASDI 1.3 for electric hits | `sim/consts.blood:43` | a stick held as an electric hitlag ends moves the target 1.3 units (`sim_fixture/reference_tests.blood:184`) **new** | matches (was untested) |
| ASDI for paralyze and crumple hits | `sim/fighter.blood:315` | none | **differs** D16 |
| Shield SDI: 0.66, horizontal, no 4-frame limit | `sim/consts.blood:44` | shield sdi is shorter and has no cooldown (`sim_fixture/defence_tests.blood:325`) | matches |
| Untechable ceiling: one shift of up to 3 units | `sim/consts.blood:50` | a ceiling hit without a tech shifts three units (`sim_fixture/reference_tests.blood:260`) **new** | matches (was untested) |

### Shield

| Rule | Code | Test | Verdict |
|---|---|---|---|
| 50 health, 0.15 per frame, breaks in 5.56 s | `sim/consts.blood:60` | a held shield shrinks and breaks after five and a half seconds (`sim_fixture/defence_tests.blood:21`) | matches |
| Damage * 1.19 | `sim/consts.blood:59` | a blocked hit follows the formulas (`sim_fixture/defence_tests.blood:56`) | matches |
| 0.08 per frame, 10 frames after the drop begins | `sim/consts.blood:61`, `sim/consts.blood:62` | a dropped shield takes eleven frames and comes back after ten (`sim_fixture/defence_tests.blood:36`) | matches |
| Active on frame 1, held 3 frames at least | `sim/consts.blood:64` | a shield stays up for three frames at least (`sim_fixture/reference_tests.blood:1297`) **new** | matches (was untested) |
| Drop of 11 frames | `sim/consts.blood:65` | a dropped shield takes eleven frames and comes back after ten (`sim_fixture/defence_tests.blood:36`) | matches |
| Radius from 0.15 to 1 of the fighter's | `sim/combat.blood:360` | a small shield gets poked (`sim_fixture/defence_tests.blood:107`)<br>a held shield shrinks and breaks after five and a half seconds (`sim_fixture/defence_tests.blood:21`) | matches |
| No decay during shield hitlag and shieldstun | `sim/fighter.blood:255` | a shield neither shrinks nor grows during its hitlag and its stun (`sim_fixture/reference_tests.blood:1304`) **new** | matches (was untested) |
| Usable from idle, walk, run, crouch | `sim/act.blood:191` | a shield comes out at once of a walk a run and a crouch (`sim_fixture/reference_tests.blood:1318`) **new** | matches (was untested) |
| Not in the initial dash, skid or run turnaround | `sim/act.blood:191` | no shield during a dash or a skid (`sim_fixture/movement_tests.blood:286`)<br>a run turnaround cancels into attacks but not shield (`sim_fixture/movement_tests.blood:261`)<br>a skid lasts nineteen frames and refuses the shield (`sim_fixture/reference_tests.blood:707`) **new** | matches |
| Holding special tilts without dodging | `sim/shield.blood:4` | holding special tilts the shield without dodging (`sim_fixture/defence_tests.blood:310`) | matches |
| Holding a second shield button does the same | `sim/shield.blood:4` | none | **differs** D4 |
| No platform drop while shielding | `sim/shield.blood:4` | no platform drop while shielding or attacking (`sim_fixture/reference_tests.blood:450`) **new** | matches (was untested) |
| The shield takes a hit that touches both; poke | `sim/gather.blood:150` | a small shield gets poked (`sim_fixture/defence_tests.blood:107`) | matches |
| Grounded-only and airborne-only hitboxes hit shields | `sim/gather.blood:4` | hitboxes for one kind of target both hit shields (`sim_fixture/reference_tests.blood:396`) **new** | matches (was untested) |
| Shieldstun table, 60 at most | `sim/knockback.blood:182` | shieldstun matches the reference table (`sim/knockback_tests.blood:63`)<br>shieldstun stops at sixty and a multiplier replaces the projectile share (`sim/reference_tests.blood:134`) **new** | matches |
| 0.725 smash, 0.33 aerial, 0.29 projectile | `sim/gather.blood:102`, `sim/consts.blood:354` | shieldstun depends on the kind of attack (`sim_fixture/defence_tests.blood:79`) | matches |
| Two hits on one frame: the longer stun | `sim/strike.blood:168` | two hits blocked on one tick give the longer stun (`sim_fixture/reference_tests.blood:374`) **new** | matches (was untested) |
| After 10 blocked hits, roll or spot dodge out of the stun | `sim/consts.blood:90` | a long blocked string can be dodged out of (`sim_fixture/defence_tests.blood:336`) | matches |
| Pushback: formula, cap 1.3, 0.15 on a parry, attacker uncapped | `sim/knockback.blood:187` | shield pushback stops at 1.3 and a parry keeps 0.15 of it (`sim/reference_tests.blood:141`) **new**<br>a blocked hit follows the formulas (`sim_fixture/defence_tests.blood:56`) | matches |
| Pushback stops at the edge | `sim/movement.blood:4` | shield pushback stops at the edge (`sim_fixture/defence_tests.blood:95`) | matches |
| Break: launched at 80 degrees to a **per-fighter** height | `sim/consts.blood:82` | a broken shield launches then stuns (`sim_fixture/defence_tests.blood:214`) | **differs** D2 |
| Break: stands in 49 frames, 31 intangible | `sim/consts.blood:83`, `sim/consts.blood:84` | a broken shield protects for 31 of the 49 frames it takes to stand (`sim_fixture/reference_tests.blood:408`) **new** | matches (was untested) |
| Break: stunned 400 - percent frames, then 33 | `sim/consts.blood:85` | a broken shield launches then stuns (`sim_fixture/defence_tests.blood:214`)<br>a broken shield protects for 31 of the 49 frames it takes to stand (`sim_fixture/reference_tests.blood:408`) **new** | matches |
| Break: no stun at 400% or more | `sim/act.blood:88` | none | **differs** D19 |
| Break: 3 frames per stick input, 5.4 per button | `sim/consts.blood:87`, `sim/consts.blood:88` | a new stick direction takes three frames off the stun (`sim_fixture/reference_tests.blood:424`) **new**<br>mashing shortens the stun (`sim_fixture/defence_tests.blood:246`) | matches |
| Break: 37.5 health afterwards | `sim/consts.blood:63` | a broken shield launches then stuns (`sim_fixture/defence_tests.blood:214`) | matches |
| Any flinch ends the stun | `sim/strike.blood:403` | a hit ends the stun of a broken shield (`sim_fixture/reference_tests.blood:435`) **new** | matches (was untested) |

### Parry

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Frames 1 to 5 of the drop | `sim/consts.blood:67`, `sim/combat.blood:369` | a parry needs the first five frames of the drop (`sim_fixture/defence_tests.blood:140`) | matches |
| Earliest on frame 4 after pressing shield | `sim/consts.blood:64` | a shield stays up for three frames at least (`sim_fixture/reference_tests.blood:1297`) **new**<br>a parry needs the first five frames of the drop (`sim_fixture/defence_tests.blood:140`) | matches |
| After a block: the drop starts 3 frames after the stun | `sim/consts.blood:68` | no parry right after blocking (`sim_fixture/defence_tests.blood:162`) | matches |
| One parry per drop, except follow-ups 1 frame apart | `sim/strike.blood:160` | a parry answers every hit of its tick (`sim_fixture/crowd_tests.blood:60`) | **differs** D6 |
| No shield damage, stale at 0.85 | `sim/strike.blood:160` | a blocked or parried move is stale for 0.85 of a hit (`sim_fixture/reference_tests.blood:1328`) **new** | matches (was untested) |
| Free and intangible until its own hitlag ends | `sim/strike.blood:160` | a parry costs the attacker three more frames (`sim_fixture/defence_tests.blood:149`) | matches |
| Direct melee +14 / +11 | `sim/consts.blood:70`, `sim/consts.blood:71` | a parry costs the attacker three more frames (`sim_fixture/defence_tests.blood:149`) | matches |
| Indirect melee +14 / +2 | `sim/consts.blood:72` | parrying a strike that is not part of the body frees the defender sooner (`sim_fixture/defence_tests.blood:186`) | matches |
| Direct projectile 0 / +8 | `sim/strike.blood:110` | parrying a projectile frees the defender one frame sooner (`sim_fixture/defence_tests.blood:200`) | **differs** D1 |
| Indirect projectile 0 / -1 | `sim/consts.blood:73` | parrying a projectile frees the defender one frame sooner (`sim_fixture/defence_tests.blood:200`) | matches |

### Out of shield

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Jump, up smash, up special, grab, roll, spot dodge at once | `sim/shield.blood:4` | what comes straight out of a shield (`sim_fixture/defence_tests.blood:258`)<br>an up special out of shield turns to the stick (`sim_fixture/combat_tests.blood:763`) | matches |
| The rest waits for the drop | `sim/shield.blood:4` | an attack out of shield waits for the drop (`sim_fixture/defence_tests.blood:292`) | matches |
| Grab after shieldstun +4 | `sim/consts.blood:95` | a grab right after shieldstun costs four more frames (`sim_fixture/defence_tests.blood:303`) | matches |

### Dodges

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Middle column, fresh and stale | `sim/shield.blood:81` | dodges last and protect as in the reference (`sim_fixture/defence_tests.blood:382`)<br>stale dodges protect later and for fewer frames (`sim_fixture/defence_tests.blood:393`)<br>dodges of light and heavy fighters match the reference fresh and stale (`sim_fixture/reference_tests.blood:484`) **new** | matches |
| Light and heavy columns, fresh and stale | `sim/shield.blood:74` | dodges of light and heavy fighters match the reference fresh and stale (`sim_fixture/reference_tests.blood:484`) **new** | matches (was untested) |
| Light back roll, fully stale: 49 | `sim/shield.blood:81` | none | **differs** D10 |
| Spot dodge cancelled 5 frames early into attacks | `sim/consts.blood:118` | a spot dodge cancels into attacks five frames early (`sim_fixture/defence_tests.blood:426`) | matches |
| Not into grab or movement | `sim/act.blood:58` | a spot dodge does not cancel into a grab or a dash (`sim_fixture/reference_tests.blood:512`) **new** | matches (was untested) |
| One counter from 0 to 5; duration per level | `sim/consts.blood:108`, `sim/consts.blood:110` | each stale level makes a dodge longer (`sim_fixture/reference_tests.blood:505`) **new**<br>dodges get stale and recover (`sim_fixture/defence_tests.blood:440`) | matches |
| Directional air dodge distance per level | `sim/consts.blood:113` | a stale directional air dodge covers less ground but lasts as long (`sim_fixture/reference_tests.blood:555`) **new** | matches (was untested) |
| Ledge rolls, getup rolls and techs are left out | `sim/shield.blood:63` | rolls from the ledge and the floor ignore stale dodges (`sim_fixture/reference_tests.blood:1350`) **new**<br>a tech out of an air dodge protects no longer than another (`sim_fixture/defence_tests.blood:559`) | matches |
| One level per 120 frames, one more after 60 | `sim/consts.blood:116`, `sim/consts.blood:117` | dodges get stale and recover (`sim_fixture/defence_tests.blood:440`)<br>a dodge cut short by a ledge or a tech recovers like any other (`sim_fixture/defence_tests.blood:579`) | matches |
| Air dodge windows, light, middle, heavy | `sim/air.blood:147` | air dodges of light and heavy fighters match the reference (`sim_fixture/reference_tests.blood:537`) **new**<br>a neutral air dodge keeps momentum and does not drift (`sim_fixture/defence_tests.blood:457`)<br>directional air dodge totals depend on the direction (`sim_fixture/defence_tests.blood:505`) | matches |
| One per airtime, given back by a landing, a hit, the ledge | `sim/fighter.blood:136` | a hit gives back the air dodge but not the jump (`sim_fixture/reference_tests.blood:870`) **new**<br>a ledge and a grab give back the jump and the air dodge (`sim_fixture/reference_tests.blood:881`) **new** | matches (was untested) |
| Neutral keeps momentum, no drift, landing 10 | `sim/consts.blood:119` | a neutral air dodge keeps momentum and does not drift (`sim_fixture/defence_tests.blood:457`)<br>air dodge landings (`sim_fixture/defence_tests.blood:520`) | matches |
| Landing ends its protection | `sim/movement.blood:211` | landing ends the protection of an air dodge (`sim_fixture/defence_tests.blood:543`) | matches |
| Directional: 20 units, landing 11 to 19 | `sim/consts.blood:123`, `sim/consts.blood:120` | a directional air dodge travels twenty units (`sim_fixture/defence_tests.blood:489`)<br>air dodge landings (`sim_fixture/defence_tests.blood:520`) | matches |
| No wind-up from 11.5 degrees down | `sim/consts.blood:130` | a dodge aimed too flat still winds up (`sim_fixture/techniques_tests.blood:54`)<br>a perfect wavedash lands on the tick it takes off (`sim_fixture/techniques_tests.blood:21`) | matches |
| Wavedash: 8 frames, 10 of lag, no staling, soft platforms | `sim/consts.blood:132` | a perfect wavedash lands on the tick it takes off (`sim_fixture/techniques_tests.blood:21`)<br>wavedashes in a row do not get shorter (`sim_fixture/techniques_tests.blood:63`)<br>a wavedash lands on a soft platform (`sim_fixture/defence_tests.blood:603`) | matches |
| Shield up to 3 frames before the jump | `sim/consts.blood:135` | a wavedash slides whatever the order of shield and jump (`input/turning_tests.blood:145`) | matches |
| Grabs the ledge from frame 24 | `sim/consts.blood:136` | a directional air dodge grabs the ledge from frame 24 (`sim_fixture/ledge_tests.blood:301`) | matches |
| Out of tumble, a tech within 15 frames | `sim/consts.blood:137` | an air dodge out of a tumble turns into a tech near the ground (`sim_fixture/defence_tests.blood:614`) | matches |

### Grabs and throws

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Frame table (Mario), for scale | data and input packages | none | reference only |
| Grabs ignore shields and miss lying fighters | `sim/grab.blood:180` | grabs reach through shields but not lying fighters (`sim_fixture/grabs_tests.blood:423`) | matches |
| Airborne targets: half the radius | `sim/consts.blood:148` | a grab reaches airborne fighters with half its radius (`sim_fixture/grabs_tests.blood:162`) | matches |
| An attack beats a grab, its owner takes 3% | `sim/consts.blood:161` | an attack beats a grab and takes three percent (`sim_fixture/grabs_tests.blood:300`) | matches |
| Command grab | `sim/grab.blood:104` | a command grab joins the throw of the ground where it caught its victim (`sim_fixture/grabs_tests.blood:266`)<br>side special reels in from anywhere and through shields (`content/hook_tests.blood:44`) | matches |
| Aimed command grab, its slam and its aim down | `sim/moves.blood:230`, `sim/moves.blood:108` | side special throws where the stick points (`content/hook_tests.blood:101`)<br>a slam combos at low and mid percent (`content/combos_tests.blood:354`)<br>the aimed hook keeps the frames of the straight one (`content/hook_tests.blood:287`)<br>the hook goes down only in the air and with the stick (`content/hook_tests.blood:314`)<br>aiming the hook does not make her fall fast (`content/hook_tests.blood:419`) | matches |
| Grab meets grab: 1%, 10 + 15 frames | `sim/consts.blood:155` | two grabs bounce apart (`sim_fixture/grabs_tests.blood:313`) | matches |
| Hold floor(90 + 1.7 * p) | `sim/consts.blood:141` | a hold lasts longer with percent (`sim_fixture/grabs_tests.blood:18`) | matches |
| The hold drops by 1 per frame | `sim/grab.blood:263` | a hold does not run down during the freeze of a pummel (`sim_fixture/frozen_tests.blood:129`) | **differs** D7 |
| 8 per direction, 14.4 per button, 19 frames at least | `sim/consts.blood:142`, `sim/consts.blood:144` | mashing shortens a hold but never below nineteen frames (`sim_fixture/grabs_tests.blood:35`) | matches |
| Next input 2 frames later (same button) or 3 (other) | `sim/moves.blood:245` | the next input of a mash counts two or three frames later (`sim_fixture/reference_tests.blood:1367`) **new** | matches (was untested) |
| C-stick and taunts do not count | `sim/buffer.blood:295` | the cstick and taunts do not mash (`sim_fixture/reference_tests.blood:617`) **new** | matches (was untested) |
| Release: 29 frames for both, slide 1.9, upward from 4 jumps | `sim/consts.blood:145`, `sim/consts.blood:150` | four jump presses are released upward (`sim_fixture/reference_tests.blood:583`) **new** | matches (was untested) |
| No new grab for 60 frames | `sim/consts.blood:152` | a fighter let go cannot be grabbed for sixty frames (`sim_fixture/reference_tests.blood:568`) **new**<br>a thrown fighter cannot be grabbed again at once (`sim_fixture/grabs_tests.blood:289`) | matches |
| A third fighter: 11% in one hit or 10% in total | `sim/consts.blood:158`, `sim/consts.blood:159` | a third fighter breaks a grab by hitting hard enough (`sim_fixture/grabs_tests.blood:325`)<br>a third fighter breaks a grab with ten percent in several hits (`sim_fixture/reference_tests.blood:598`) **new** | matches |
| Pummel hurts without letting go | `sim/grab.blood:263` | a pummel hurts without letting go (`sim_fixture/grabs_tests.blood:76`) | matches |
| Four throws, thrower intangible until the release | `sim/strike.blood:559` | four throws (`sim_fixture/grabs_tests.blood:88`)<br>nothing touches a thrower before the release (`sim_fixture/crowd_tests.blood:309`) | matches |
| Same speed whatever the weight | `sim/moves.blood:128` | a throw takes as long on a light and on a heavy victim (`sim_fixture/reference_tests.blood:1381`) **new** | matches (was untested) |
| Blows hurt and freeze without letting go | `sim/strike.blood:551` | a blow hurts and freezes without letting go (`sim_fixture/grabs_tests.blood:241`) | matches |
| The data says where the victim is | `sim/grab.blood:206` | a throw turns its victim and puts it where the data says (`sim_fixture/grabs_tests.blood:223`)<br>every throw works at a ledge (`content/play_tests.blood:138`) | matches |

### Teching and knockdown

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Window 11 frames, lockout 40 from the press | `sim/consts.blood:164`, `sim/consts.blood:165` | the tech window is eleven frames and locks for forty (`sim_fixture/knockdown_tests.blood:72`) | matches |
| A press during hitlag is buffered | `sim/fighter.blood:295` | a tech pressed during hitlag waits for its end (`sim_fixture/reference_tests.blood:203`) **new** | matches (was untested) |
| Holding shield techs the floor | `sim/hurt.blood:63` | a shield held since long before techs the floor (`sim_fixture/reference_tests.blood:214`) **new** | matches (was untested) |
| Walls and ceilings only in hitstun | `sim/hurt.blood:126` | a wall is only teched during hitstun (`sim_fixture/reference_tests.blood:1449`) **new** | matches (was untested) |
| Too fast: 6 on walls and ceilings, above 3 on the floor | `sim/consts.blood:166`, `sim/consts.blood:167` | the fastest launches that can be teched (`sim_fixture/reference_tests.blood:224`) **new**<br>a launch too fast bounces off the floor (`sim_fixture/knockdown_tests.blood:79`) | matches |
| Never on a grounded meteor bounce | `sim/strike.blood:403` | a meteor bounces a grounded target that cannot tech (`sim_fixture/combat_tests.blood:633`) | matches |
| In place 1-20 / 26, roll 1-20 / 40 | `sim/consts.blood:168`, `sim/consts.blood:169` | techs on the floor (`sim_fixture/knockdown_tests.blood:31`) | matches |
| Ceiling 1-17 / 26 | `sim/consts.blood:171` | a ceiling tech protects for 17 of its 26 frames (`sim_fixture/reference_tests.blood:243`) **new**<br>ceiling tech and ceiling bounce (`sim_fixture/knockdown_tests.blood:149`) | matches |
| Wall 1-20 | `sim/hurt.blood:126` | wall tech and wall tech jump (`sim_fixture/knockdown_tests.blood:102`) | matches |
| Wall tech jump within 5 frames, by everyone | `sim/consts.blood:176` | a wall tech becomes a jump for five frames (`sim_fixture/reference_tests.blood:251`) **new**<br>wall tech and wall tech jump (`sim_fixture/knockdown_tests.blood:102`) | matches |
| Bounces from launch speed 1 (walls, ceiling) or downward speed 0.8 (floor) | `sim/hurt.blood:126`, `sim/hurt.blood:63` | a missed wall tech bounces (`sim_fixture/knockdown_tests.blood:126`)<br>a launch too fast bounces off the floor (`sim_fixture/knockdown_tests.blood:79`) | **differs** D5 |
| Keeps 0.95 on walls, 0.9 on floors | `sim/consts.blood:179`, `sim/consts.blood:180` | a missed wall tech bounces (`sim_fixture/knockdown_tests.blood:126`)<br>a launch too fast bounces off the floor (`sim_fixture/knockdown_tests.blood:79`) | matches |
| Freeze on impact 2 to 20 frames | `sim/hurt.blood:120` | a surface freezes a body longer the faster it comes (`sim_fixture/reference_tests.blood:269`) **new** | matches (was untested) |
| Knockdown bounce 25, lying 220, then stands up | `sim/consts.blood:197`, `sim/consts.blood:198` | a knockdown keeps 0.4 of the speed then lies for 220 frames (`sim_fixture/reference_tests.blood:278`) **new** | matches (was untested) |
| Stand 1-22 / 29, roll 23 / 35, attack 45 | `sim/consts.blood:199`, `sim/consts.blood:200` | a missed tech ends lying down with every option (`sim_fixture/knockdown_tests.blood:173`) | matches |
| Stand: up or shield | `sim/hurt.blood:32` | a missed tech ends lying down with every option (`sim_fixture/knockdown_tests.blood:173`) | **differs** D12 |
| Jab lock from KB 7 to tumble, longer from 15 | `sim/consts.blood:201`, `sim/strike.blood:310` | a jab lock takes 7 of knockback and lasts longer from 15 (`sim_fixture/reference_tests.blood:299`) **new**<br>a tumble hit or an upward one does not lock (`sim_fixture/knockdown_tests.blood:311`) | matches |
| Only a **lying** fighter is locked | `sim/strike.blood:310` | a body that falls flat can be jab locked (`sim_fixture/launched_tests.blood:124`) | **differs** D13 |
| Two locks at most | `sim/consts.blood:203` | a lying fighter can be locked twice (`sim_fixture/knockdown_tests.blood:213`) | matches |
| Trip: KB above 55, 7% | `sim/consts.blood:363`, `sim/consts.blood:364` | seven horizontal hits in a hundred trip above 55 (`sim_fixture/reference_tests.blood:308`) **new** | matches (was untested) |
| Trip: once per 60 frames | `sim/consts.blood:365` | a tripped fighter does not trip again for sixty frames (`sim_fixture/reference_tests.blood:358`) **new** | matches (was untested) |
| Trip: grabbed yes, locked no | `sim/strike.blood:310` | a tripped fighter can be grabbed but not locked or tripped again (`sim_fixture/knockdown_tests.blood:293`) | matches |
| Trip: options after 39 frames, 5 intangible, stands on 100; stand 16/21, roll 9/28, attack 7/49 | `sim/consts.blood:367`, `sim/consts.blood:373` | a trip can be left from its fortieth frame and ends on the hundredth (`sim_fixture/reference_tests.blood:338`) **new**<br>a tripped fighter sits then picks a getup option (`sim_fixture/knockdown_tests.blood:255`)<br>a getup attack from a trip is weaker (`sim_fixture/knockdown_tests.blood:280`) | matches |

### Ledge

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Not holding down, not attacking | `sim/ledge.blood:9` | the ledge is not grabbed holding down attacking or too far (`sim_fixture/ledge_tests.blood:54`) | matches |
| Automatic whenever airborne and near | `sim/ledge.blood:9` | none | **differs** D11 |
| Reach behind: 60% | `sim/consts.blood:226` | the ledge is reached from 0.6 of the distance behind the back (`sim_fixture/reference_tests.blood:681`) **new** | matches (was untested) |
| Snap 19 frames, act on 20 | `sim/consts.blood:212` | a snap lasts nineteen frames (`sim_fixture/ledge_tests.blood:12`) | matches |
| Two-frame | `sim/ledge.blood:37` | grabbing from below leaves two open frames (`sim_fixture/ledge_tests.blood:40`) | matches |
| Hang 360 frames, ends in tumble | `sim/consts.blood:213` | a hang ends in a tumble (`sim_fixture/ledge_tests.blood:189`) | matches |
| No regrab: 44 after letting go, 30 after a hit | `sim/consts.blood:214`, `sim/consts.blood:215` | letting go locks the ledge for 44 frames (`sim_fixture/ledge_tests.blood:194`)<br>a hit locks the ledge for thirty frames (`sim_fixture/reference_tests.blood:664`) **new** | matches |
| Intangibility formula and table | `sim/knockback.blood:196` | ledge intangibility matches the reference table (`sim/knockback_tests.blood:79`)<br>ledge intangibility follows airtime and percent (`sim_fixture/ledge_tests.blood:20`) | matches |
| Letting go ends it at once | `sim/ledge.blood:156` | letting go of the ledge ends its protection at once (`sim_fixture/reference_tests.blood:1391`) **new** | matches (was untested) |
| Per grab: snap speed and getup intangibility | `sim/consts.blood:218`, `sim/consts.blood:217` | each grab of the ledge snaps slower and protects its options less (`sim_fixture/reference_tests.blood:649`) **new** | matches (was untested) |
| Six grabs | `sim/consts.blood:216` | six grabs then the ledge refuses (`sim_fixture/ledge_tests.blood:210`) | matches |
| Five options and their frames | `sim/consts.blood:219`, `sim/consts.blood:220`, `sim/consts.blood:221` | five ways off the ledge (`sim_fixture/ledge_tests.blood:85`) | matches |
| Special attacks too | `sim/ledge.blood:166` | special attacks from the ledge (`sim_fixture/reference_tests.blood:674`) **new** | matches (was untested) |
| Up jumps however slowly; a stick already up is pushed again | `sim/ledge.blood:166` | up jumps from the ledge however it is pushed (`sim_fixture/ledge_tests.blood:150`)<br>a stick held since the snap does not climb (`sim_fixture/ledge_tests.blood:126`) | matches |
| Trump: 28 frames, speed 0.9 | `sim/consts.blood:222`, `sim/consts.blood:223` | grabbing an occupied ledge throws the holder off (`sim_fixture/ledge_tests.blood:233`) | matches |
| No regrab after a trump: the doc says nothing | `sim/flow.blood:197` | none | **differs** D23 |
| Trumped, no intangibility on the next grab | `sim/ledge.blood:37` | grabbing an occupied ledge throws the holder off (`sim_fixture/ledge_tests.blood:233`)<br>each grab of the ledge snaps slower and protects its options less (`sim_fixture/reference_tests.blood:649`) **new** | matches |
| A buffered option avoids the trump | `sim/flow.blood:176` | an option buffered during the snap avoids the trump (`sim_fixture/ledge_tests.blood:253`) | matches |

### Meteor smashes

| Rule | Code | Test | Verdict |
|---|---|---|---|
| From 230 to 310 degrees | `sim/consts.blood:206` | a meteor goes from 230 to 310 degrees (`sim/reference_tests.blood:150`) **new** | matches (was untested) |
| Airborne target sent down, normal hitstun | `sim/strike.blood:403` | a meteor sends an airborne target down (`sim_fixture/combat_tests.blood:600`) | matches |
| Grounded target in tumble: bounces at 0.95, no tech | `sim/consts.blood:207` | a meteor bounces a grounded target that cannot tech (`sim_fixture/combat_tests.blood:633`) | matches |
| Grounded target below tumble: hitstun only | `sim/strike.blood:403` | a weak meteor holds a grounded target in place (`sim_fixture/reference_tests.blood:107`) **new** | matches (was untested) |
| Speed 3 kills 25 units under the camera | `sim/consts.blood:208`, `sim/consts.blood:209` | a meteor of speed three kills 25 units under the camera (`sim_fixture/reference_tests.blood:1205`) **new**<br>a meteor kills before the bottom line (`sim_fixture/rules_tests.blood:74`) | matches |

### Ground movement

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Walk follows the tilt | `sim/ground.blood:5` | walking follows the stick (`sim_fixture/movement_tests.blood:275`) | matches |
| Dash input 0.85 within 3 frames | `sim/consts.blood:238`, `sim/consts.blood:239` | dash needs a fast push (`sim/buffer_tests.blood:40`)<br>a tap jump and a dash take three frames at most (`sim/reference_tests.blood:167`) **new** | matches |
| Dash speed at once, 3 at most, +2 frames when reversing | `sim/consts.blood:243`, `sim/consts.blood:247` | a dash starts at full speed then becomes a run (`sim_fixture/movement_tests.blood:205`)<br>a dash is capped at three and takes two more frames to reverse (`sim_fixture/reference_tests.blood:764`) **new** | matches |
| Dash dance on frames 1-5 | `sim/consts.blood:244` | dash dance reverses freely on the first five frames (`sim_fixture/movement_tests.blood:231`) | matches |
| Buffered turn | `sim/fighter.blood:202` | a short flick during a dash is kept after the stick is let go (`sim_fixture/turning_tests.blood:119`)<br>a flick in the air does not dash after landing (`sim_fixture/buffered_flicks_tests.blood:61`)<br>a newer direction replaces a buffered dash (`sim_fixture/buffered_flicks_tests.blood:76`) | matches |
| Same-direction dash from frame 15 | `sim/consts.blood:245` | the same way dashes again from frame fifteen (`sim_fixture/reference_tests.blood:736`) **new** | matches (was untested) |
| Initial dash: no shield, no tilt | `sim/ground.blood:65` | no shield during a dash or a skid (`sim_fixture/movement_tests.blood:286`) | matches |
| Initial dash: a smash input on frames 1-6 smashes and stops | `sim/act.blood:243` | a smash input during the first six frames of a dash is a smash (`sim_fixture/reference_tests.blood:751`) **new** | matches (was untested) |
| Initial dash allows jump, dash attack, dash grab, up smash | `sim/act.blood:44` | none | **differs** D20 |
| Run: shield, jump, dash attack, grab, up smash | `sim/ground.blood:106` | a dash starts at full speed then becomes a run (`sim_fixture/movement_tests.blood:205`)<br>the cstick gives a dash attack out of a run and an up smash in smash mode (`sim_fixture/sticks_tests.blood:161`)<br>a shield comes out at once of a walk a run and a crouch (`sim_fixture/reference_tests.blood:1318`) **new** | matches |
| Run stop: 19 frames, no shield, dash from 5, any attack | `sim/consts.blood:256`, `sim/consts.blood:258` | a released run skids for nineteen frames (`sim_fixture/reference_tests.blood:717`) **new**<br>a skid lasts nineteen frames and refuses the shield (`sim_fixture/reference_tests.blood:707`) **new**<br>a skid dashes again from its fifth frame (`sim_fixture/techniques_tests.blood:131`)<br>a released run attacks as if standing (`sim_fixture/turning_tests.blood:43`) | matches |
| Run turnaround: attacks and jump that keeps the speed | `sim/ground.blood:125` | a run turnaround cancels into attacks but not shield (`sim_fixture/movement_tests.blood:261`)<br>a reverse aerial rush ends in a back aerial that keeps its speed (`sim_fixture/turning_tests.blood:73`) | matches |
| Turn and jump: 9 frames | `sim/ground.blood:101` | a flick turns a jump for nine ticks and not longer (`sim_fixture/turning_tests.blood:313`) | matches |
| Late reverse aerial rush: frames 1-8 | `sim/consts.blood:264` | a flick back then forward then a jump is a reverse aerial rush from a dash too (`sim_fixture/turning_tests.blood:157`) | matches |
| Standing turn: 11 frames | `sim/consts.blood:268` | a standing turn lasts eleven frames (`sim_fixture/reference_tests.blood:727`) **new** | matches (was untested) |
| Stick let go: 4 frames | `sim/consts.blood:242` | a stick that springs past the center does not turn a standing walking or running fighter (`sim_fixture/turning_tests.blood:326`) | matches |
| Crouch from 0.66 | `sim/consts.blood:274` | the stick crouches from 0.66 (`sim_fixture/reference_tests.blood:785`) **new** | matches (was untested) |
| Traction | `sim/movement.blood:4` | traction stops a fighter who lets go (`sim_fixture/reference_tests.blood:775`) **new** | matches (was untested) |
| Wavedash and waveland | `sim/movement.blood:275` | a perfect wavedash lands on the tick it takes off (`sim_fixture/techniques_tests.blood:21`)<br>a shallower wavedash goes farther (`sim_fixture/techniques_tests.blood:42`)<br>a waveland slides on a platform and off its edge (`sim_fixture/techniques_tests.blood:77`) | matches |
| Dash slide from frame 7 | `sim/consts.blood:249` | down during a dash slides into a crouch that can shield (`sim_fixture/techniques_tests.blood:88`) | matches |
| Pivot smash: frames 1-3, 0.75 of the speed | `sim/consts.blood:252`, `sim/consts.blood:253` | a smash right after a dash dance reversal slides backward (`sim_fixture/techniques_tests.blood:108`) | matches |
| Platforms: passable from below, tap within 6 frames | `sim/consts.blood:275`, `sim/consts.blood:276` | soft platforms let bodies rise through and catch them after (`sim/collision_tests.blood:27`)<br>a platform is dropped through within six frames of the push (`sim_fixture/reference_tests.blood:793`) **new**<br>a tap down drops even when the stick is seen on its way (`sim_fixture/movement_tests.blood:313`) | matches |
| Platforms: drops at 0.5 for 2 frames | `sim/consts.blood:277`, `sim/consts.blood:278` | a platform is dropped through within six frames of the push (`sim_fixture/reference_tests.blood:793`) **new** | matches (was untested) |
| Platforms: no drop while running, attacking, crouching, shielding | `sim/act.blood:191` | running never drops through a platform (`sim_fixture/reference_tests.blood:1401`) **new**<br>no platform drop while shielding or attacking (`sim_fixture/reference_tests.blood:450`) **new**<br>a slow push down crouches instead (`sim_fixture/movement_tests.blood:337`) | matches |
| Platforms: holding down falls through, tumble lands | `sim/movement.blood:165` | holding down falls through platforms but not the main floor (`sim_fixture/movement_tests.blood:348`)<br>tumbling fighters land on platforms even holding down (`sim_fixture/knockdown_tests.blood:357`) | matches |

### Jumps and air movement

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Jumpsquat 3 frames | `sim/consts.blood:283` | a jump leaves the ground after three frames (`sim_fixture/movement_tests.blood:35`) | matches |
| Short hop: early release or two buttons | `sim/ground.blood:141` | two jump buttons make a single short hop (`sim_fixture/movement_tests.blood:77`)<br>jump heights match the attributes (`sim_fixture/movement_tests.blood:55`) | matches |
| An aerial during the squat is a short hop | `sim/ground.blood:141` | a jump with a buffered attack is a short hop aerial (`sim_fixture/combat_tests.blood:207`) | matches |
| 55% of the height in 4 frames | `sim/consts.blood:285` | a full hop does most of its climb in four frames (`sim_fixture/movement_tests.blood:70`) | matches |
| Jump curve and air times (light, middle, heavy) | `sim/ground.blood:179` | air times match the reference middleweight (`sim_fixture/movement_tests.blood:47`)<br>air times match the reference light and heavy fighters (`sim_fixture/reference_tests.blood:830`) **new** | matches |
| Short-hop weakness ends with a midair jump | `sim/air.blood:57` | a midair jump ends the weakness of a short hop (`sim_fixture/reference_tests.blood:924`) **new** | matches (was untested) |
| Midair jumps given back by landing, ledge, grab, not by a hit | `sim/ledge.blood:37` | the midair jump works once (`sim_fixture/movement_tests.blood:87`)<br>a hit gives back the air dodge but not the jump (`sim_fixture/reference_tests.blood:870`) **new**<br>a ledge and a grab give back the jump and the air dodge (`sim_fixture/reference_tests.blood:881`) **new** | matches |
| Drift, friction, gravity, fall speed | `sim/movement.blood:79`, `sim/movement.blood:103` | air drift and friction follow the attributes (`sim_fixture/movement_tests.blood:180`)<br>falling stops at the fall speed (`sim_fixture/movement_tests.blood:171`) | matches |
| Fast fall: tap within 4 frames, falling, at once | `sim/consts.blood:295` | fast fall takes a push of four frames at most (`sim_fixture/reference_tests.blood:900`) **new**<br>fast fall needs a tap while falling (`sim_fixture/movement_tests.blood:154`) | matches |
| No fast fall in tumble or air dodge, yes in an aerial | `sim/movement.blood:103` | an aerial can fast fall and an air dodge cannot (`sim_fixture/reference_tests.blood:913`) **new**<br>a tumble can act but not fast fall (`sim_fixture/knockdown_tests.blood:345`) | matches |
| Limits 2.5 and 10, raised by the speed of a move | `sim/consts.blood:300` | air speeds stop at 2.5 and 10 (`sim_fixture/reference_tests.blood:860`) **new**<br>a move keeps the speed it sets in the air (`sim_fixture/chains_tests.blood:127`)<br>the speed of a move ends with it (`sim_fixture/chains_tests.blood:150`) | matches |
| Landing: soft 1, hard after 4 full-speed frames | `sim/consts.blood:296` | a landing is hard after four frames at full speed (`sim_fixture/reference_tests.blood:836`) **new**<br>soft and hard landings (`sim_fixture/movement_tests.blood:193`) | matches |
| Landing lag and autocancel of aerials | `sim/movement.blood:284` | landing during an aerial costs its lag unless it autocancels (`sim_fixture/combat_tests.blood:326`) | matches |
| Helpless landing 29 by default | `sim/consts.blood:298` | a helpless landing lasts 29 frames unless the move says otherwise (`sim_fixture/reference_tests.blood:848`) **new** | matches (was untested) |
| Wall jump: flick of 0.8 in 3 frames, some fighters, keeps the midair jump | `sim/consts.blood:301`, `sim/consts.blood:302` | a wall jump takes a flick of three frames at most (`sim_fixture/reference_tests.blood:998`) **new**<br>only some fighters wall jump and it keeps their midair jump (`sim_fixture/reference_tests.blood:1412`) **new** | matches (was untested) |
| Wall jump: 5 frames, 4 without control, 1.3 and 2.3 | `sim/consts.blood:303`, `sim/consts.blood:307` | a wall jump leaps after five frames (`sim_fixture/movement_tests.blood:520`)<br>a wall jump gives no air control for four frames (`sim_fixture/reference_tests.blood:988`) **new** | matches |
| Wall jump: 0.96 each time | `sim/consts.blood:309` | each wall jump keeps 0.96 of the speed (`sim_fixture/reference_tests.blood:979`) **new** | matches (was untested) |

### Attacks

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Jab chain | `sim/moves.blood:117` | holding attack goes on to the next hit of a jab (`sim_fixture/combat_tests.blood:730`) | matches |
| Tilts from 0.25, aerials from 0.4 | `sim/consts.blood:383`, `sim/consts.blood:384` | attacks are aimed from 0.25 on the ground and 0.4 in the air (`sim_fixture/reference_tests.blood:1059`) **new** | matches (was untested) |
| Dash attack out of a dash or run, not once let go | `sim/act.blood:243` | a run still held gives a dash attack (`sim_fixture/turning_tests.blood:67`)<br>a released run attacks as if standing (`sim_fixture/turning_tests.blood:43`) | matches |
| Charge 1 + 0.4 * f/60, held 120 more | `sim/consts.blood:331`, `sim/consts.blood:332` | smash charge raises damage up to 40 percent (`sim_fixture/combat_tests.blood:216`) | matches |
| Lowest hitbox id wins, one hit per target | `sim/gather.blood:43` | a late or weaker hitbox loses to the lowest id (`sim_fixture/combat_tests.blood:718`)<br>a rehit strikes once per interval and the move ends (`sim_fixture/frozen_tests.blood:19`) | matches |
| Grounded and aerial specials | `sim/moves.blood:4` | each state has its own events and hitboxes (`sim_fixture/branches_tests.blood:35`) | matches |
| Turnaround special: 9 frames, momentum kept | `sim/consts.blood:338` | a neutral special turns around up to nine frames after the stick was back (`sim_fixture/reference_tests.blood:1075`) **new** | matches (was untested) |
| B-reverse: 4 frames, 3 for the stick | `sim/consts.blood:336`, `sim/consts.blood:337` | specials turn around and b reverse (`sim_fixture/combat_tests.blood:741`)<br>a real stick takes three ticks to b reverse and a slow push does not (`sim_fixture/combat_tests.blood:810`) | matches |
| Reverse up special from 0.4 | `sim/moves.blood:81` | an up special follows the stick until it comes out (`sim_fixture/combat_tests.blood:780`)<br>every up special that starts facing away turns back and grabs the ledge (`content/turning_tests.blood:25`) | matches |
| Footstool: nearest head, airborne victim tumbles, no damage | `sim/air.blood:113` | a footstool takes the nearest head and makes an airborne victim tumble (`sim_fixture/reference_tests.blood:1425`) **new**<br>a footstool jumps off a head (`sim_fixture/movement_tests.blood:537`) | matches |
| Footstool: 0.75 each, 16 frames after an attack | `sim/consts.blood:313`, `sim/consts.blood:310` | each footstool rises 0.75 as much (`sim_fixture/reference_tests.blood:1046`) **new**<br>an attack delays a footstool by sixteen frames (`sim_fixture/reference_tests.blood:1031`) **new** | matches (was untested) |
| Final Smash meter: 2000, 1 per 15 frames, 9 and 3 per 1%, 20 s | `sim/consts.blood:357`, `sim/strike.blood:445` | the final smash meter fills and drains (`sim_fixture/combat_tests.blood:1054`) | matches |

### Clank and priority

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Ground attacks: 9% apart at most, both rebound | `sim/consts.blood:341`, `sim/clank.blood:112` | clanking attacks both rebound (`sim_fixture/combat_tests.blood:352`)<br>attacks nine percent apart still clank both (`sim_fixture/reference_tests.blood:1090`) **new** | matches |
| Stronger one goes on and hits from the next frame | `sim/clank.blood:71` | a much stronger attack goes through and hits on the next frame (`sim_fixture/combat_tests.blood:368`) | matches |
| Against projectiles, on the ground and in the air | `sim/projectile.blood:224` | attacks and projectiles meet (`sim_fixture/combat_tests.blood:562`)<br>an attack that meets an attack and a shot clanks with both (`sim_fixture/crowd_tests.blood:449`) | matches |
| Projectile against projectile | `sim/projectile.blood:202` | equal projectiles destroy each other (`sim_fixture/combat_tests.blood:590`)<br>a shot that meets two shots stops both (`sim_fixture/crowd_tests.blood:423`) | matches |
| Aerials do not clank | `sim/clank.blood:41` | aerials trade and both fighters take the full hit (`sim_fixture/combat_tests.blood:400`) | matches |
| Rebound frames, 58 at most | `sim/knockback.blood:193` | rebound matches the reference values (`sim/knockback_tests.blood:75`)<br>clanking attacks both rebound (`sim_fixture/combat_tests.blood:352`) | matches |
| Electric freezes its own fighter only | `sim/clank.blood:112` | an electric clank freezes its own fighter longer (`sim_fixture/reference_tests.blood:1435`) **new** | matches (was untested) |
| Transcendent and trample | `sim/clank.blood:41` | a transcendent attack never clanks and a trample never rebounds (`sim_fixture/combat_tests.blood:385`) | matches |
| Several attacks on one tick are settled together | `sim/clank.blood:106` | three attacks that meet are settled together whatever the slots (`sim_fixture/crowd_tests.blood:380`) | matches |
| Several hits on one fighter: shields first, real damage | `sim/combat.blood:190` | the weakness of a short hop counts when the stronger of two hits is chosen (`sim_fixture/crowd_tests.blood:161`)<br>a parry answers every hit of its tick (`sim_fixture/crowd_tests.blood:60`)<br>a shield broken by one hit stays broken after the next (`sim_fixture/crowd_tests.blood:45`) | matches |
| Signature judged before the tick | `sim/combat.blood:134` | a signature counts when the stronger of two hits is chosen (`sim_fixture/crowd_tests.blood:120`)<br>a weaker hit of the same tick does not wipe a complete signature (`sim_fixture/crowd_tests.blood:143`) | matches |
| Ties settled by the parity of the tick | `sim/combat.blood:208` | neither player slot nor side has an advantage (`sim_fixture/fairness_tests.blood:51`) | matches |

### Projectiles, reflectors, counters

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Own hitbox, target-only hitlag, shieldstun 0.29 | `sim/gather.blood:217` | a projectile freezes only its target (`sim_fixture/combat_tests.blood:491`)<br>shieldstun depends on the kind of attack (`sim_fixture/defence_tests.blood:79`) | matches |
| Reflection: owner, damage, speed, lifetime | `sim/projectile.blood:273` | a reflected projectile comes back stronger (`sim_fixture/combat_tests.blood:507`)<br>a reflected projectile belongs to the reflecting move (`sim_fixture/combat_tests.blood:524`) | matches |
| Seven reflections at most | `sim/consts.blood:351` | a shot is reflected seven times at most (`sim_fixture/reference_tests.blood:1140`) **new** | matches (was untested) |
| Above 50% it ignores the reflector | `sim/consts.blood:353` | a reflector stops shots of fifty percent (`sim_fixture/reference_tests.blood:1150`) **new**<br>a projectile too strong for the reflector goes through (`sim_fixture/combat_tests.blood:548`) | matches |
| Counter: clamp(incoming * m, 8, 50), no 1v1 | `sim/strike.blood:40` | a counter answers with the incoming damage (`sim_fixture/combat_tests.blood:454`) | matches |
| Echo: smashes, throws and specials only | `sim/strike.blood:479` | only smashes, throws and specials leave an echo (`content/ghanta_tests.blood:187`) | matches |
| Echo: 16 frames after the hitlag | `sim/strike.blood:469` | an echo waits for the end of the hitlag (`sim_fixture/combat_tests.blood:910`)<br>a bell rings again where it struck (`sim_fixture/combat_tests.blood:883`) | matches |
| Echo: toward its owner now, shields too | `sim/strike.blood:469` | an echo draws toward where its owner is now (`sim_fixture/combat_tests.blood:924`)<br>an echo slides a shield toward its owner (`sim_fixture/combat_tests.blood:951`)<br>an echo on its owner sends behind her (`sim_fixture/combat_tests.blood:936`) | matches |
| Echo: never prevents a KO | `sim/strike.blood:484` | an echo never saves its victim from a KO (`sim_fixture/combat_tests.blood:1010`) | matches |
| Echo: none from a shield or an echo, stale once | `sim/strike.blood:479` | a bell hit on a shield and an echo leave no echo (`sim_fixture/combat_tests.blood:974`)<br>a move and its echo enter the stale queue once (`sim_fixture/combat_tests.blood:1020`) | matches |
| Wave of Toll draws in, toward the reflector once reflected | `sim/gather.blood:143` | the wave draws in (`content/ghanta_tests.blood:325`)<br>a reflected wave draws toward the reflector (`content/ghanta_tests.blood:378`) | matches |
| Quills: five, planted after 12 frames, 480 in the stage, 300 in a body, 3 at most | `sim/thread.blood:289` | a quill flies, plants, and leaves the crest (`sim_fixture/threads_tests.blood:81`)<br>a planted quill hurts nobody, falls in the end and grows again (`sim_fixture/threads_tests.blood:130`)<br>a quill that hits stays in the body and moves with it (`sim_fixture/threads_tests.blood:147`)<br>a body holds three quills and drops the fourth (`sim_fixture/threads_tests.blood:169`)<br>a quill that has just planted does not answer (`sim_fixture/threads_tests.blood:289`) | matches |
| Quills: regrowth 120, 45, 240 | `sim/thread.blood:64` | a planted quill hurts nobody, falls in the end and grows again (`sim_fixture/threads_tests.blood:130`)<br>a quill thrown into the void is reeled in and grows again soon (`sim_fixture/threads_tests.blood:261`)<br>a reflected quill is lost for longer (`sim_fixture/threads_tests.blood:352`) | matches |
| Quills: pull, two that draw then a burst | `sim/thread.blood:224` | a pull brings every quill home through the opponent (`sim_fixture/threads_tests.blood:198`)<br>one quill alone only drags (`sim_fixture/threads_tests.blood:229`)<br>four and five quills burst once (`sim_fixture/threads_tests.blood:275`) | matches |
| Quills: held throw, shaken out at 10%, shields, Lifeline | `sim/thread.blood:258` | a held throw goes further (`sim_fixture/threads_tests.blood:99`)<br>a strong blow on her shakes the quills out (`sim_fixture/threads_tests.blood:337`)<br>a shielded quill lands in front of the shield (`sim_fixture/threads_tests.blood:185`)<br>a lifeline hangs in the air, hauls her up to it, and can be knocked down (`sim_fixture/threads_tests.blood:370`) | matches |
| Quills: sewn by Lancet and Cross-Stitch, gone with their owner | `sim/strike.blood:275`, `sim/thread.blood:133` | a blow that sews leaves quills in its victim (`sim_fixture/threads_tests.blood:326`)<br>only the point of Lancet leaves a quill (`content/istra_tests.blood:125`)<br>quills vanish with their owner and leave a body that is gone (`sim_fixture/threads_tests.blood:429`) | matches |
| Rows: 3, 16 frames of roll, out after 70 | `sim/downhill.blood:56` | sixteen frames of roll light a row, and three is all he has (`sim_fixture/downhill_tests.blood:124`)<br>a row goes out after seventy frames without rolling (`sim_fixture/downhill_tests.blood:140`) | matches |
| Rows: spent by smashes and Ridge Punch, armor at three | `sim/downhill.blood:45` | a smash spends every row: damage, knockback and slide (`sim_fixture/downhill_tests.blood:177`)<br>only three rows give the startup its armour, up to 8% (`sim_fixture/downhill_tests.blood:202`)<br>tilts and aerials spend nothing (`sim_fixture/downhill_tests.blood:209`) | matches |
| Rows: lost on a grab and with the stock | `sim/downhill.blood:56` | a grab puts out every row (`sim_fixture/downhill_tests.blood:224`)<br>rows are lost with the stock (`sim_fixture/downhill_tests.blood:233`) | matches |
| Roll: speeds, exits, shield, edge | `sim/downhill.blood:131` | the ball comes out on 15 and gathers speed for 33 frames (`sim_fixture/downhill_tests.blood:243`)<br>a held roll brakes by itself after ninety frames (`sim_fixture/downhill_tests.blood:258`)<br>a shield stops the ball and sends it back, open for twenty frames (`sim_fixture/downhill_tests.blood:309`)<br>a strong blow or a blade goes through the ball, a weak one stops it (`sim_fixture/downhill_tests.blood:350`)<br>a roll past the edge falls, and can still be left (`sim_fixture/downhill_tests.blood:361`) | matches |
| Closed stance: 12 to 60 frames, 40% of the damage | `sim/downhill.blood:179` | a tap stays closed for twelve frames and opens on the fifth (`sim_fixture/downhill_tests.blood:384`)<br>held, it opens by itself after sixty frames (`sim_fixture/downhill_tests.blood:398`)<br>closed, he takes two fifths of the damage and does not move (`sim_fixture/downhill_tests.blood:416`)<br>a grab beats the closed stance and its rows (`sim_fixture/downhill_tests.blood:469`) | matches |
| Climb 46 + 4 per row; travel 28 + 4 per row | `sim/downhill.blood:93`, `sim/downhill.blood:186` | Chimney rises 46 units, and four more for each row (`sim_fixture/downhill_tests.blood:493`)<br>the roll with a victim covers 28 units, 40 with three rows (`sim_fixture/downhill_tests.blood:547`)<br>past the edge they open at the height of the ledge (`sim_fixture/downhill_tests.blood:589`) | matches |

### Armor and invulnerability

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Super, damage and knockback armor by threshold | `sim/strike.blood:281` | armor takes the damage without the knockback (`sim_fixture/combat_tests.blood:417`) | matches |
| Subtractive and cumulative armor | `sim/data.blood:364` | none | **differs** D3 |
| Intangible and invincible | `sim/strike.blood:72` | an invincible body only freezes the attacker and an intangible one does nothing (`sim_fixture/combat_tests.blood:438`) | matches |
| Armored: full damage and hitlag; grabs and wind ignore it | `sim/grab.blood:180` | armor takes the damage without the knockback (`sim_fixture/combat_tests.blood:417`)<br>a grab ignores armor and wind pushes through it (`sim_fixture/reference_tests.blood:627`) **new** | matches |

### KOs, stocks and respawn

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Side and bottom lines at any time | `sim/flow.blood:244` | blast lines on four sides (`sim_fixture/rules_tests.blood:23`) | matches |
| Top line: launched at 2.4 or more | `sim/consts.blood:396` | the top line kills from 2.4 and at once above 4.7 (`sim_fixture/reference_tests.blood:1177`) **new**<br>flying above the top line unhurt is safe (`sim_fixture/rules_tests.blood:49`) | matches |
| Stage bounds and platforms, three competitive forms | data and input packages | the competitive forms are the same on every stage (`content/loading_tests.blood:183`) | matches |
| Outside the camera: 1% per 60 frames up to 150% | `sim/consts.blood:401`, `sim/consts.blood:402` | camping outside the camera hurts (`sim_fixture/rules_tests.blood:258`)<br>damage outside the camera stops at 150 (`sim_fixture/reference_tests.blood:1232`) **new** | matches |
| Star or Screen KO up to speed 4.7, 140 frames | `sim/consts.blood:397`, `sim/consts.blood:398` | the top line kills from 2.4 and at once above 4.7 (`sim_fixture/reference_tests.blood:1177`) **new**<br>slow top knockouts are star or screen (`sim_fixture/rules_tests.blood:57`) | matches |
| The same in every mode | `sim/flow.blood:270` | none | **differs** D17 |
| A lost stock resets percent and queue | `sim/flow.blood:292` | a stock lost empties the percent and the stale queue (`sim_fixture/reference_tests.blood:1284`) **new** | matches (was untested) |
| Credit for 10800 frames | `sim/consts.blood:411` | a hit is credited for three minutes (`sim_fixture/reference_tests.blood:1216`) **new**<br>a fall long after a hit is a self destruct (`sim_fixture/rules_tests.blood:85`) | matches |
| Time out: most stocks, else sudden death at 300% | `sim/flow.blood:430`, `sim/consts.blood:412` | the timer gives the win to the most stocks (`sim_fixture/rules_tests.blood:163`)<br>equal stocks at the end lead to sudden death (`sim_fixture/rules_tests.blood:170`) | matches |
| Last stocks lost together: a tie, random in sudden death | `sim/flow.blood:410` | last stocks lost together are a tie and sudden death always ends (`sim_fixture/rules_tests.blood:234`) | matches |
| Respawn 60 + 60, then 240, untouchable | `sim/consts.blood:404`, `sim/consts.blood:406` | a respawn takes two seconds and waits four more (`sim_fixture/rules_tests.blood:108`)<br>a fighter on the respawn platform cannot be hit (`sim_fixture/rules_tests.blood:138`) | matches |
| Invincible 120 to 60 after leaving | `sim/consts.blood:407` | waiting on the platform shortens the protection after 120 frames (`sim_fixture/reference_tests.blood:1243`) **new**<br>leaving the platform early protects for two seconds (`sim_fixture/rules_tests.blood:122`) | matches |

### Input

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Buffer of 9 frames, held inputs run too | `sim/consts.blood:378` | a press is buffered for nine frames (`sim_fixture/movement_tests.blood:399`)<br>a held button runs however early it was pressed (`sim_fixture/movement_tests.blood:412`)<br>a held cstick runs however early it was pushed (`sim_fixture/sticks_tests.blood:178`) | matches |
| Buffered flicks | `sim/buffer.blood:239` | a dash flicked and let go during a recovery comes out (`sim_fixture/buffered_flicks_tests.blood:30`)<br>a dodge asked and let go during a recovery comes out (`sim_fixture/buffered_flicks_tests.blood:46`)<br>a newer direction replaces a buffered dash (`sim_fixture/buffered_flicks_tests.blood:76`) | matches |
| Neutral getup is not bufferable | `sim/ledge.blood:166` | a stick held since the snap does not climb (`sim_fixture/ledge_tests.blood:126`) | matches |
| A buffered aerial is never a full hop | `sim/ground.blood:141` | a jump and an attack buffered in landing lag are a short hop aerial (`sim_fixture/movement_tests.blood:474`) | matches |
| Priority special, shield, attack, jump, stick | `sim/act.blood:191` | special shield attack then jump when they are buffered together (`sim_fixture/reference_tests.blood:1108`) **new** | matches (was untested) |
| Priority on the ledge: jump, attack, roll | `sim/ledge.blood:166` | jump attack then roll when they are buffered together on the ledge (`sim_fixture/reference_tests.blood:691`) **new** | matches (was untested) |
| Jump and attack both buffered | `sim/buffer.blood:215` | a jump and an aerial buffered in an aerial both come out (`sim_fixture/movement_tests.blood:433`)<br>an attack buffered well before a jump comes first (`sim_fixture/movement_tests.blood:508`)<br>a flicked up attack buffered after a jump is an aerial once the jump would have left (`sim_fixture/movement_tests.blood:496`)<br>an aerial buffered without a jump left still comes out (`sim_fixture/movement_tests.blood:452`) | matches |
| Tap jump and attack both buffered | `sim/buffer.blood:203` | up and attack buffered with tap jump keep the air jump (`sim_fixture/movement_tests.blood:462`) | matches |
| Smash flick 6 frames sideways, 4 up or down | `sim/consts.blood:389`, `sim/consts.blood:390` | smash flicks last six frames sideways and four up or down (`sim/reference_tests.blood:156`) **new** | matches (was untested) |
| Sensitivity options 5/7 and 3/5 | `sim/consts.blood:389` | none | **differs** D21 |
| Tap jump 0.7 within 3 frames, optional | `sim/consts.blood:391`, `sim/consts.blood:392` | a tap jump and a dash take three frames at most (`sim/reference_tests.blood:167`) **new**<br>tap jump can be turned off (`sim/buffer_tests.blood:75`) | matches |
| C-stick modes | `sim/input.blood:10` | the cstick gives tilts or smashes on the ground (`sim_fixture/sticks_tests.blood:132`)<br>the cstick gives the same aerials in both modes (`sim_fixture/sticks_tests.blood:149`) | matches |
| Attack + special within 3 frames | `sim/consts.blood:380` | attack and special make a smash only when pressed together (`sim/buffer_tests.blood:51`) | matches |
| Remapping | data and input packages | rebinding moves a key between actions (`input/bindings_tests.blood:115`)<br>a press is reported once for remapping (`input/device_tests.blood:36`) | matches |

### Fighter attributes

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Calibration table: no fighter of the game uses it, the tests borrow its Fox, Mario and Bowser columns | data and input packages | air times match the reference light and heavy fighters (`sim_fixture/reference_tests.blood:830`) **new** | reference only |

### Engine choices

| Rule | Code | Test | Verdict |
|---|---|---|---|
| Run turnaround 20 frames, dash from 10 | `sim/consts.blood:259`, `sim/consts.blood:262` | a flick during a turnaround waits for frame ten then dashes (`sim_fixture/turning_tests.blood:104`)<br>a run turnaround leads back to a run (`sim_fixture/movement_tests.blood:250`) | matches |
| Air dodge: 3 of wind-up, 16 of burst | `sim/consts.blood:124`, `sim/consts.blood:127` | a directional air dodge travels twenty units (`sim_fixture/defence_tests.blood:489`) | matches |
| Wall tech: 6 frames before acting | `sim/consts.blood:174` | wall tech and wall tech jump (`sim_fixture/knockdown_tests.blood:102`) | matches |
| Weak jab lock 24, strong 38 | `sim/consts.blood:204` | a jab lock takes 7 of knockback and lasts longer from 15 (`sim_fixture/reference_tests.blood:299`) **new** | matches (was untested) |
| Footstool: reach 3, 5 and 4, height 24, 20 frames of stun | `sim/consts.blood:317`, `sim/consts.blood:315` | a footstool reaches around the head of its victim (`sim_fixture/reference_tests.blood:1020`) **new**<br>a footstool jumps off a head (`sim_fixture/movement_tests.blood:537`) | matches |
| Screen KO 25% | `sim/consts.blood:400` | a slow top knockout in four is a screen one (`sim_fixture/reference_tests.blood:1190`) **new** | matches (was untested) |
| Countdown 180, end 150 | `sim/consts.blood:414`, `sim/consts.blood:416` | nobody acts before the countdown ends (`sim_fixture/movement_tests.blood:26`)<br>the last stock ends the match (`sim_fixture/rules_tests.blood:148`) | matches |
| Signature: 16 strokes, a chain counts as its first move | `sim/consts.blood:312` | a signature never needs more strokes than a fighter can carry (`sim_fixture/chains_tests.blood:95`)<br>a chain paints one stroke and goes stale move by move (`sim_fixture/chains_tests.blood:37`) | matches |
| Ground jump 0.85 + 0.25 * stick; the edge keeps the speed | `sim/consts.blood:287`, `sim/consts.blood:288` | a ground jump keeps 0.85 of the speed and adds the stick (`sim_fixture/reference_tests.blood:948`) **new**<br>a jump started near an edge keeps its speed (`sim_fixture/movement_tests.blood:386`) | matches |
| Air jump 0.9 * stick, or keeps 0.5 | `sim/consts.blood:290`, `sim/consts.blood:291` | a midair jump takes its speed from the stick (`sim_fixture/reference_tests.blood:936`) **new** | matches (was untested) |
| Backflip | `sim/air.blood:34` | a midair jump made backward is a backflip (`sim_fixture/movement_tests.blood:120`) | matches |
| Recovery under a stage follows a slope | `sim/movement.blood:121` | a recovery under the stage slides to the ledge (`content/recovery_tests.blood:5`)<br>both sides of an underside are the same to the last bit (`sim_fixture/slopes_tests.blood:64`) | matches |
| Surface: 2 + 2 * speed, a knockdown keeps 0.4 | `sim/consts.blood:183`, `sim/consts.blood:187` | a surface freezes a body longer the faster it comes (`sim_fixture/reference_tests.blood:269`) **new**<br>a knockdown keeps 0.4 of the speed then lies for 220 frames (`sim_fixture/reference_tests.blood:278`) **new** | matches (was untested) |
| Body height 0.65 crouching, 0.35 lying | `sim/consts.blood:189`, `sim/consts.blood:190` | a footstool reaches around the head of its victim (`sim_fixture/reference_tests.blood:1020`) **new** | matches (was untested) |
| Distances: tech roll 0.9, ledge roll 34, getup 7, roll 32 | `sim/consts.blood:173`, `sim/consts.blood:229` | techs on the floor (`sim_fixture/knockdown_tests.blood:31`)<br>five ways off the ledge (`sim_fixture/ledge_tests.blood:85`)<br>rolls travel their distance and the forward one turns around (`sim_fixture/defence_tests.blood:412`) | matches |
| Counter 12 + 8 | `sim/consts.blood:349`, `sim/consts.blood:350` | a counter freezes for twelve frames and protects eight more (`sim_fixture/combat_tests.blood:472`) | matches |
| Clank recoil 0.6 | `sim/consts.blood:343` | attacks nine percent apart still clank both (`sim_fixture/reference_tests.blood:1090`) **new** | matches (was untested) |
| Projectile bounce 0.8 | `sim/consts.blood:356` | a shot that bounces keeps 0.8 of its vertical speed (`sim_fixture/reference_tests.blood:1159`) **new** | matches (was untested) |
| Autolink 0.12, 0.9, KB 12 to 75 | `sim/consts.blood:348` | an autolink launches between 12 and 75 (`sim_fixture/reference_tests.blood:120`) **new**<br>an autolink carries the victim along on both sides (`sim_fixture/combat_tests.blood:170`)<br>an autolink follows the slide and not the speed it had in mind (`sim_fixture/slopes_tests.blood:128`) | matches |
| Launched body: 11 degrees per frame, lean 0.9, spin from 4.2 | `sim/consts.blood:192` | a hit turns the body at once then it rolls at a limited pace (`sim_fixture/launched_tests.blood:45`) | matches |

### Unverified values

| Rule | Code | Test | Verdict |
|---|---|---|---|
| U1 to U19: sources of values already checked above | data and input packages | none | reference only |
