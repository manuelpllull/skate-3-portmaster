## Notes

Thanks to the skate-3-rust-engine project (SK8-ENGINE), whose reverse-engineering of Skate 3 this port's game logic is translated from, to irolup for the skate-3-vita port this handheld build comes from, and to EA Black Box for the game.

You need your own Xbox 360 disc of Skate 3. The game data is made from it on a Linux PC with the tools in the skate-3-vita repository (steps 1 to 5 of its README, "Making your own game data"). That makes a `SKATEVITA` folder of `.pak` files, about 1.3 GB. Copy the whole folder to `ports/skate3/gamedata/`, so that `ports/skate3/gamedata/SKATEVITA/sim.pak` exists.

Made for 640x480 RK3326 devices such as the R36S: the 3D world fills the screen at its normal proportions (more of the level shows above and below the 16:9 frame), and the HUD and menus keep their shape in the middle. Saves and settings go to `gamedata/SKATEVITA`. There is no on-screen keyboard yet, so names keep their defaults.

## Controls

The buttons are named by their labels on the R36S, as PortMaster names them:

| Button | Action |
|--|--|
| Left stick | Steer, lean, kick-turn, grind balance |
| Right stick | Flick-it tricks, crouch, manuals |
| B (bottom button) | Push (hold for speed), recover after a bail |
| Y (left button) | Mongo push, jump off the board |
| A (right button) | Brake, powerslide |
| X (top button) | Get off or on the board |
| L1 / R1 | Modifier, grab the world |
| L2 / R2 | Left and right grab, crouch |
| Start | Pause menu |
| Select | Replay editor |
| D-pad | Menus, up and down |
| Hotkey + Start | Quit |

## Compile

Source: https://github.com/irolup/skate-3-vita (the `port/r36s` folder). `docker build -t skate-r36s-build port/r36s/docker`, then `port/r36s/build.sh`.
