# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.1] - 2026-12-15

The second preview: all of Adventure, from the title screen through the final boss and the ending, with saved progress and player profiles. It's still a preview, not a finished game: some pieces are missing (see below). It replaces 0.2.0, which was tagged but never published because its Windows download failed to build.

You need your own copy of Insaniquarium Deluxe. This download contains no game files; OpenInsaniquarium reads the pictures, sounds and music from your install.

### New since 0.1.0

- **All of Adventure.** Tanks 2, 3 and 4 and the final boss (5-1) now play after tank 1, with every fish, alien and pet of those tanks: Starcatchers, Guppycrunchers, Beetlemunchers and the Larvae (click one for $150), Breeders and Ultravores, alien kinds 6 to 9 with their missiles and the Bilaterus, the paired alien waves of tank 4, and the boss with his minions and his health bar. Each tank has its own backdrop and shop. After 4-5 the hatch screen shows the boss rising out of the egg; beating him brings Presto, 5000 shells and **the ending**, with Angie swimming past the pets you lost, the cast and the credits.
- **After the ending**, the main menu starts a new game at 1-1 as the original does. You keep your pets and shells, and the Instructions are skipped.
- **Bonus rounds.** After 1-5, 2-5 and 3-5 you play the bonus round before the bonus screen, as in the original: after a "BONUS ROUND" intro and a 3-2-1 countdown (or a click), shells rain down for 15, 20 or 25 seconds. Click them to collect them; clicking the same kind in a row raises its multiplier, up to ×25 on the tenth. What you collect is added to your shells. The 1-6 round is checked tick by tick against a recording of the original (shells, chain, total, when the bonus screen opens); the ×25 tenth-in-a-row and the drawing are still worked out from the code only. Start one directly with `--level 6`.
- **The bonus screen** after tanks 1 to 3, where you can buy the four bonus pets with shells.
- **Saved progress and player profiles.** Progress is saved where the original saves it (the hatch and bonus screens, a bonus purchase, Leave, Back to Main Menu, Quit), in `openinsaniquarium/userdata/` in your config folder. The first start asks for your name (NEW USER); the menu welcomes you back by name, and "If this is not you, click here." opens WHO ARE YOU? to switch players, make a new one, or rename or delete one.
- **Import from the original:** on the first start, the players, progress and high scores in the original's `userdata/` folder are copied over (or from the folder given with `--import`). The original's files aren't changed.
- **Title screen:** the game opens on the loading bar with Stinky riding along it; click it to reach the menu.
- **Instructions and Help:** the Instructions page comes up before 1-1, 1-2 and 1-3, as in the original. The menu's Help button and the in-game Menu → Help open the eight Help pages, with their animated icons and the scrolling credits.
- The hatch and pet screens show every pet, Clyde through Presto, with their own pictures, icons and descriptions.
- Many details now look as in the original: star guppies glow, Amp glows while charged, Shrapnel flashes before he drops a bomb, Beetlemunchers turn and chew, Larvae wriggle, aliens stretch as they warp in, crosshairs sit on the fish a missile is after, and the GAME OVER and shop buttons light up as in the original.

### How close it is to the original

- **Tanks 1 to 3** (every level), **all 24 pets** and **the final boss** (the fight, losing it, and beating it) are tested against recordings of the original game: the same clicks give the same fish, coins, aliens and pets, tick by tick.
- **Tank 4** (4-1, 4-2, 4-4, 4-5) is tested against recordings too, but only with the game's random numbers re-synced to the original's every tick. Without that, the guppies a Breeder gives birth to still come out a little differently. 4-3 is tested against a recording of the original, including the switch between Gus and the kind-7 + Balrog pair.
- Most of what you see was compared with the original's screen frame by frame: the fish, aliens and pets of every tank, the boss fight, the hatch and pet screens, the Help pages, the profile dialogs and the ending's text and rows. Some drawing is still worked out from the code only: the boss rising out of the egg, the Ultravore's eating and turning, the cast and credits at the end of the ending.
- Every known difference is written down in the specs (`docs/re/`).

### Known missing or different

- **No level resume.** Leaving a level saves your progress, but the level starts over next time (the original resumes it).
- Time Trial, Challenge, Virtual Tank, Hall of Fame and the screensaver aren't in this build. The story pages are built but can't be reached yet (they come with Challenge).
- Options: the volume sliders and checkboxes don't do anything yet.
- The main menu's mermaid doesn't blink or move her tail, and its trophy and hint fade are missing. The WHO ARE YOU? list doesn't scroll (eight players at most).
- Linux and Windows only (x86-64). On Linux, music needs libopenmpt from your distribution (e.g. `libopenmpt0`); without it the game is silent but plays. The Windows download includes libopenmpt.

### Fixed

Most of these are about fish and pets that are new in this release; they were fixed while it was being made.

- The Windows download builds again. The release build unpacked libopenmpt with `unzip`, which the Windows build machine doesn't have, so 0.2.0's Windows build failed and no release was made. It now unpacks with `7z`, and the check that no game files are in the download reads `.zip` files with Python.
- When Stinky or Clyde picks up a coin, the pickup and its sound now happen before the pet's turn-around choice in the same tick, as in the original. Before, the order of the random draws differed, so later events in the level could come out differently from the original.
- Shrapnel's bomb killing a Beetlemuncher is now checked against a recording of the original (it was worked out from the code only).
- The ending's cast, the bonus pets' names or eggs, the credits and the comment on how many pets you lost are now checked against a recording of the original, shot once a second through the whole scroll (they were worked out from the code only). No drawing change was needed.
- Three differences found while recording 4-3 are fixed: a newly bought Breeder now starts its first swim pattern straight away; Itchy no longer stabs a kind-7 alien that dove under earlier in the same tick; and an alien that eats a fish on the tick it changes state now draws its random numbers in the original's order.
- Alien missiles now target Guppycrunchers, Starcatchers and Beetlemunchers as well as guppies, as in the original, and show the crosshair on them. A missile hitting one kills it, and a missile whose target dies another way goes off. Aliens that fire missiles keep firing while only those fish are left.
- Beetlemunchers steer toward Larvae like the original: the chase thresholds, step sizes and speed caps, and the prey distance, are now read from the game's code (`beetlemuncher.md#prey-chase`, `#find-prey`). Before, a Beetlemuncher could drift away from a Larva it should have caught.
- Angie brings dead Guppycrunchers back, and Shrapnel's bombs hit Guppycrunchers, Beetlemunchers and Starcatchers, as in the original. Before, a Guppycruncher hit by a bomb lived on and Beetlemunchers and Starcatchers were never hit. (The Beetlemuncher and Starcatcher hits are worked out from the code only.)
- The tank is no longer "empty" (GAME OVER) while a Guppycruncher, Beetlemuncher or Ultravore is still alive, and Amp's zap no longer adds a free guppy when one of those (or a Starcatcher or Breeder) is left.
- Seymour, Shrapnel, Blip, Nimbus, Gash, Amp and Rhubarb are drawn with their own sprites. Before, they showed as Vert or Stinky.
- Stretched sprites (aliens warping in) are filtered bilinearly, as in the original.
- Beetlemunchers only eat a Larva once their mouth is over it, as in the original; before, they snapped one up from a little too far away.
- Star guppies now glow as in the original, instead of looking like ordinary large guppies.
- A dead Starcatcher keeps its shadow on the floor while it sinks and fades.
- The Destructor's crosshair now sits under fish that swim in front of the targeted one, and smoke puffs cover the missiles.
- A maxed-out shop button (MAX) no longer draws a closed button over the empty slot.
- The GAME OVER button lights up with a white label when the pointer is over it.
- A dead Guppycruncher now shows its own death frames instead of the wrong row of its sheet.
- A Guppycruncher with a missile on its way shows the crosshair.
- Guppycrunchers now swim, hunt and eat as in the original: they open their mouth when a small guppy comes near, jump off the floor at guppies above them, chomp with the gore burst, and warn you on 3-1 when one dies.
- The pet screen's descriptions of Clyde, Vert, Rufus, Meryl and Wadsworth now use the original's wording, and Clyde's and Vert's icons animate at the original's speed and direction.

## [0.2.0] - 2026-12-15

Tagged but never published: the Windows build failed, so no release was made. Everything in it is in 0.2.1.

## [0.1.0] - 2026-10-29

The first preview: Adventure's first tank with its pets, playable from the main menu. It's an early look, not a finished game.

You need your own copy of Insaniquarium Deluxe. This download contains no game files; OpenInsaniquarium reads the pictures, sounds and music from your install.

### What you can play

- **Adventure, tank 1** (levels 1-1 to 1-5): feeding, coins, the shop, egg pieces, aliens and the laser, the hatch screen and the pet you win, and choosing pets between levels once you own more than three. After 1-5 the preview ends and you go back to the menu.
- **Main menu**: Start Adventure and Quit. The other buttons are shown but don't do anything yet.
- **In-game Menu button**: opens the Options dialog and pauses the game; OK resumes, Back to Main Menu leaves (asking "Leave Game?" once your fish have eaten).
- **Game Paused** when the window loses focus; Resume Game continues.
- **GAME OVER** returns to the main menu, as in the original.
- Music and sound effects.
- **Finding your game:** it looks in every Steam library by itself. Otherwise copy the game's files into the `gameData` folder that comes with the download, or put the game's folder path into `data-path.txt` next to the program.

### How close it is to the original

- Tank 1 (all five levels) and all 24 pets are tested against recordings of the original game: the same clicks give the same fish, coins and aliens, tick by tick.
- The menus, Options, Leave Game? and Game Paused were built from the original's code and checked by eye against screenshots of it. They aren't tested pixel for pixel yet.
- Every known difference is written down in the specs (`docs/re/`).

### Known missing or different

- **No saves or profiles.** Progress lasts until you quit, and you aren't asked for a name. ("Your game will be saved" in Leave Game? isn't true yet.)
- No title screen, and no Instructions screen before the first levels.
- Options: the volume sliders, checkboxes and Help don't do anything yet.
- Tanks 2–5, bonus rounds, Time Trial, Challenge, Virtual Tank, Hall of Fame and the screensaver aren't in this build.
- The main menu's mermaid doesn't blink or move her tail, and the menu has no "Welcome back" bubble.
- Linux and Windows only (x86-64). On Linux, music needs libopenmpt from your distribution (e.g. `libopenmpt0`); without it the game is silent but plays. The Windows download includes libopenmpt.

[0.2.1]: https://github.com/elgreams/OpenInsaniquarium/releases/tag/v0.2.1
[0.2.0]: https://github.com/elgreams/OpenInsaniquarium/releases/tag/v0.2.0
[0.1.0]: https://github.com/elgreams/OpenInsaniquarium/releases/tag/v0.1.0
