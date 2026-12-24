/**
 * What a colour says. Each one says the same in every place, and the guide
 * explains them. The classes `.tone--*` in `primitives.css` hand out the colours.
 *
 * - `talk`: something is new, or a conversation waits for you. Your accent colour.
 * - `review`: a review is asked for or going on. Blue.
 * - `go`: done, or good to go. Green.
 * - `stop`: in the way, or closed. Red.
 * - `moving`: under way. Amber.
 * - `merged`: merged. Purple.
 * - `quiet`: a draft, or nothing to do. Grey.
 */
export type Tone = "talk" | "review" | "go" | "stop" | "moving" | "merged" | "quiet";
