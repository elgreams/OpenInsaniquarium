# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Adventure, tanks 2 and 3** (levels 2-1 through 3-5): the preview now plays through three full tanks. Starcatchers, Guppycrunchers, Beetlemunchers, Larvae, alien kinds 6 and 7, kind-1 missiles, the Beetlemuncher's pearls, and dead fish kinds 8/9 are all drawn.
- Shop button icons for Starcatcher, Guppycruncher, and Beetlemuncher.
- Pet selection screen icons for pets 5–9 (Clyde through Wadsworth).
- Tank-specific backdrops and masks for tanks 2 and 3.
- Beetlemunchers face the way they swim and show their turning and eating frames, as in the original.
- Larvae now wriggle through their ten animation frames instead of showing a still picture.
- Larvae rise out of the tank, and once they're above the lower part of the tank you can click them: they fly up to the money counter and pay $150. A Larva nobody catches or eats leaves at the top.
- **Saved progress and player profiles.** Progress is saved where the original saves it (the hatch screen, the bonus screen, a bonus purchase, and LEAVE), in `openinsaniquarium/userdata/` in your config folder. The main menu welcomes you by name; the first start asks for a name (NEW USER), and "If this is not you, click here." switches players or makes a new one (WHO ARE YOU?).
- **Title screen:** the game now opens on the loading bar with Stinky riding along it. Click the bar to reach the main menu.
- **Instructions and Help:** Adventure shows the Instructions page before levels 1-1 to 1-3, and Continue starts the level. The menu's Help button and the in-game Menu → Help open the eight Help pages. Their text comes from your copy of the game.
- **Adventure, tank 4 and the final boss** (levels 4-1 through 5-1): the preview now plays to the end of the game. Breeders (with their hungry look, the growth pulse when they reach a new stage, and their corpses), Ultravores (gold when hungry), the Bilaterus (warping in head first, then its bones), the paired alien waves, and the shop icons for the Breeder and the Ultravore are all drawn. After 4-5 the hatch screen shows the boss rising out of the egg, with its laugh. Beating the boss leads to Presto, the 5000-shell award and **the ending**. The Breeders (swimming, eating, hungry, the growth pulse, a stage-2 Breeder, the fade after eating, and corpses), the hungry Ultravore and its corpse, the Bilaterus warp-in, wave and game over, and the boss sitting on the hatch screen after 4-5 have been compared with the original's screen frame by frame and match it. The boss rising out of the egg, the Ultravore's eating and turning, and the Bilaterus stretching as it warps in are still worked out from the code only.
- **The ending now looks like the original's.** Angie swims across a row for every five pets lost in the boss fight, and each lost pet's portrait fades in as she passes. Two columns of cast follow, with names and animated sprites (Amp's charge and Angie's halo pulse). Owned bonus pets are named, and the others show their egg. Then come the credits, between black bars. The text, the dead-pet rows and Angie's halo were compared with screenshots of the original at six points in the scroll and match them, apart from the bubbles. The cast and credits are still worked out from the code only.
- Amp glows while he is charged, and the glow turns orange and then red with each click, as in the original. Shrapnel flashes white before he drops a bomb, and his bombs (with their lit fuse) are now drawn; they were invisible before.
- The hatch and pet screens show the pets of tanks 2 to 4 (Clyde through Presto) with their own pictures and icons.
- **The story pages** are in the engine but can't be reached in play yet (they need Challenge or Virtual Tank).
- The profile dialogs (NEW USER, WHO ARE YOU? with its Rename and Delete buttons, the name notices) and the menu's welcome bubble now look and sit exactly as in the original. An empty name gets "Enter Your Name", as in the original. Progress is now also saved on Back to Main Menu before a level has started, on the bonus screen's Menu, and on Quit, as the original does.
- WHO ARE YOU?'s **Rename** and **Delete** buttons work: Rename opens RENAME USER with the name filled in, Delete asks "Are You Sure?" and removes the player and their saved progress.
- The eight Help pages now look as in the original: one framed block with an animated icon in each row's square, the shimmering row text, the game-mode words on page 4, and the two-column, gently waving credits on page 8.
- **Import from the original:** on the first start, profiles, progress and high scores are imported from the original's `userdata/` folder (or the folder given with `--import`). The original's files are left untouched.

### Fixed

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

[0.1.0]: https://github.com/elgreams/OpenInsaniquarium/releases/tag/v0.1.0
