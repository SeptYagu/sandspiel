// Only upstream deployments offer the classic public gallery. Private
// world sync uses its own same-origin adapter, independent of this bundle.
export const selfHosted=!["sandspiel.club","www.sandspiel.club"].includes(location.hostname);
export const community={};
export async function prepareCommunity() {
  if(!selfHosted) Object.assign(community,await import("./community.js"));
}
