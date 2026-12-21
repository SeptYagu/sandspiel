// Version 2 opening choices, in the shipping Rust calendar's clock units.
// Fixed at the first noon of each season. This is not a second clock.
const DAY_TICKS = 9600;
export const OPENING_SEASONS = Object.freeze({
  spring: Object.freeze({tick:0,heatOffset:0}),
  summer: Object.freeze({tick:10*DAY_TICKS,heatOffset:8}),
  autumn: Object.freeze({tick:20*DAY_TICKS,heatOffset:0}),
  winter: Object.freeze({tick:30*DAY_TICKS,heatOffset:-16}),
});
export const openingSeason=value => typeof value==="string"&&Object.hasOwn(OPENING_SEASONS,value) ?
  OPENING_SEASONS[value] : null;
export const optionalOpeningSeason=value => value!=="spring"&&!!openingSeason(value);
