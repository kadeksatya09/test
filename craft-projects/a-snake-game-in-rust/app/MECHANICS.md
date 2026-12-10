# Snake — mechanics sheet

There is no original to study (request only: "A snake game in Rust"), so every value is
**estimated** from the classic grid snake rules. Change them in `src/main.rs` constants and here.

## Board
| Value | Setting | Source |
|---|---|---|
| Grid size | 24 × 18 cells | estimated |
| Cell size | 30 px (window 720 × 588 incl. score bar) | estimated |
| Walls | touching an edge ends the game (no wrap-around) | estimated (classic rule) |

## Snake movement
| Value | Setting | Source |
|---|---|---|
| Start length | 3 cells, middle-left, heading right | estimated |
| Start speed | 8 moves per second | estimated |
| Speed gain | +0.25 moves/s per food | estimated |
| Top speed | 20 moves/s | estimated |
| Movement | one cell per move, grid-locked | estimated (classic rule) |
| Reverse turn | ignored (can't turn straight back) | estimated (classic rule) |
| Turn buffer | up to 2 queued key presses | estimated |
| Self collision | hitting own body ends the game (moving into the cell the tail is leaving is allowed) | estimated |

## Food & scoring
| Value | Setting | Source |
|---|---|---|
| Food on board | 1 at a time, random free cell | estimated |
| Points per food | 10 | estimated |
| Growth per food | +1 cell | estimated |
| Best score | kept for the session | estimated |

## Controls
| Action | Keys |
|---|---|
| Steer | Arrow keys or W A S D |
| Start / restart | Enter or Space |
| Pause / resume | P, Esc or Space |

## On-screen information
Top bar: SCORE (left), LENGTH (centre), BEST (right, gold). Title, pause and game-over messages
appear centred over the board.

## Modes
Single endless mode, one player. No computer players.
