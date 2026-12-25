# Offscroll

The language of the game's own fighters and mechanics. Genre terms (tilt, smash, hitlag, meteor) keep their usual platform fighter meaning.

## Match

**Combo**:
Hits in a row that the victim had no frame to escape between. Two hits with one free frame between them are not a combo.
_Avoid_: String, chain

**Route**:
A combo written down in advance: who takes it, at which percent, and the attacks to land in order. Each one comes with a demonstration.
_Avoid_: Recipe, sequence

**Combo trial**:
A route to play in training. It is cleared when every attack lands in order in one combo.
_Avoid_: Challenge, mission

**Recording**:
One of the five sequences of inputs that the player teaches the training dummy by driving it. `Take` in the code, where a recording is that of a match.
_Avoid_: Macro, replay, sequence

**Opening**:
What has just happened to the dummy and calls for a reply: a knockdown, the end of hitstun, the end of shieldstun, or a ledge.
_Avoid_: Trigger, event

**Reply**:
What the dummy does at an opening, on the first frame where the rules let it: a maneuver or a recording.
_Avoid_: Reversal, punish, answer (which belongs to the stages)

**Situation**:
A moment of a training match that the player saves and comes back to: the whole state, and what the dummy was about to do.
_Avoid_: Save state, checkpoint

**Move list**:
The pages of the pause menu that show every move of a fighter with the player's own buttons, then the fighter's mechanic and weakness.
_Avoid_: Command list, movepool

**Tally**:
The brush strokes over a victim's damage plate that count the hits of a combo, one stroke for each.
_Avoid_: Combo counter, score

**Reaction**:
The pose a victim takes for the part of its body that was struck, the side the blow came from and the way it sends the body. Light blows play theirs through hitstun, strong ones only while the hit freezes.
_Avoid_: Flinch, hurt animation

**Decisive hit**:
The finishing hit on the last stock of the last opponent. Offline, it plays in slow motion.
_Avoid_: Final hit, match point

**Form**:
The layout a stage is played in: its original one, or one of the three competitive forms (flat, 2 platforms, 3 platforms), whose ground is the same on every stage.
_Avoid_: Variant, version, omega

**Hour**:
A moment of the match that a stage has its own colours for. The scenery blends from one to the next as the timer runs.
_Avoid_: Phase, time of day

**Tension**:
How close a match is to a KO or to its end, in four levels. The battle music gains or loses players with it.
_Avoid_: Intensity, danger, excitement

**Mood**:
What the music is asked to be: a tension, the last stock or not, over or not, hushed or not.
_Avoid_: Music state, layer

**Variation**:
The way a stage's own theme is played on the last stock.
_Avoid_: Remix, second track

**Hush**:
The music muffled while a hit that will KO freezes its victim.
_Avoid_: Duck, mute

**Answer**:
The quiet sound a stage makes, with its own matter, after a KO, a long combo or a return from very far.
_Avoid_: Crowd, cheer

## Istra

**Quill**:
One of the five long needles of Istra's crest. It is thrown, planted, pulled back, and grows again when lost.
_Avoid_: Needle, spike, feather, dart

**Thread**:
What ties a quill to Istra's hand. A reflected quill has lost its thread, and can no longer be pulled.
_Avoid_: String, rope, line

**Planted**:
Said of a quill stuck in the stage, in a body, or hanging in the air at the end of a Lifeline. It hurts nobody until it is pulled.
_Avoid_: Trap, mine, armed

**Pull**:
Istra's down special, Pull the Thread: every planted quill comes back to her hand, and its taut thread strikes whoever stands in between.
_Avoid_: Recall move, detonate

**Burst**:
The third quill of one pull through the same victim. It launches, where the first two draw in.
_Avoid_: Explosion, finisher

**Crest**:
The quills on Istra's back. The number of threaded ones left in it is always what is not out on the stage.
_Avoid_: Ammo, mane

## Kawara

**Row**:
One of the three bands of scales on Kawara's tail and back. It is lit or it is dark, and nothing in between.
_Avoid_: Charge, stack, level

**Light**:
What rolling, or a blow stopped while closed, does to a row. A row that goes unused goes out.
_Avoid_: Load, charge up

**Spend**:
What a smash, Ridge Punch or Chimney does with every lit row at once.
_Avoid_: Consume, cash in

**Ball**:
Kawara curled up and rolling: his side special, Rooffall. It is a body and not a projectile.
_Avoid_: Roll (the dodge), boulder

**Unroll**:
To leave the ball by one of its four ways out: Ridge Punch, Ridge Slam, a jump or the brake.
_Avoid_: Cancel, exit

**Closed**:
Said of Kawara during Storm Shutters. Blows stop on him, and hands do not.
_Avoid_: Shielding, armored, countering

**Escort**:
To travel with the fighter one holds, as Under the Eaves does.
_Avoid_: Drag, carry (where the hands keep a victim)

## Ghanta

**Bell hit**:
A blow landed by Ghanta's bell itself, not by her body, her horns or a projectile.
_Avoid_: Toll hit, sweetspot

**Echo**:
The second, delayed hit that a bell hit of a smash, a throw or a special leaves at its point of impact, and that draws its victim toward Ghanta. An echo never leaves another echo.
_Avoid_: Shockwave, resonance

**Wave**:
The sound that Toll sends travelling forward. It is a projectile, not an echo.
_Avoid_: Sound wave, echo

**Hook**:
Ghanta's side special, Mooring Line: the bell thrown at the end of its rope to catch a fighter from afar.
_Avoid_: Grapple, tether, rope grab

**Aimed hook**:
A hook cast down and forward from the air, to catch a fighter on the floor. On the ground a hook is always straight.
_Avoid_: Diagonal grab, down special

**Reel**:
The part of a hook that follows a catch, while the victim is drawn back into Ghanta's hands.
_Avoid_: Pull

**Slam**:
The default ending of a hook: the victim is crushed on the floor with the bell and bounces up within reach.
_Avoid_: Down throw, spike
