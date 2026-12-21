/** Environmental opening recipes, not running checkpoints or guarantees of survival. */
const preset=(id,size,environment,seed,name)=>Object.freeze({id,size,environment,seed,name:Object.freeze(name)});
export const OPENING_PRESETS=Object.freeze([
  preset("meadow",300,"grassland","复现 A \\ 🌱 300 grassland",{en:"Starter meadow",zh:"开局草甸"}),
  preset("wetland",450,"wetland","复现 A \\ 🌱 450 wetland",{en:"Wetland shallows",zh:"湿地浅滩"}),
  preset("ridge",450,"mountain","复现 A \\ 🌱 450 mountain",{en:"Mountain ridge",zh:"山地坡谷"}),
  preset("lake",450,"wetland","dry-ridges-native-heldout-20261221-01",{en:"Deep natural lake",zh:"天然深湖"}),
]);
export function openingPreset(id) {return OPENING_PRESETS.find(p=>p.id===id)||null;}
