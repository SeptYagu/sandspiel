// Descriptions reflect current Sandspiel behavior, not planned ecological rules.
export const elementInfo = {
  Sand: { zh: "沙", category: "Environment", description: "Falls under gravity and sinks in water.", detail: "受重力下落，形成沙堆，在水中下沉。" },
  Water: { zh: "水", category: "Environment", description: "Flows downhill. Freezes at -2°C; boils at 100°C.", detail: "向低处流动；达到−2°C结冰，达到100°C汽化。" },
  Stone: { zh: "岩石", category: "Environment", description: "Forms arches and breaks into sand under high pressure.", detail: "可形成拱状结构，受到较大压力时碎成沙。" },
  Ice: { zh: "冰", category: "Environment", description: "Exchanges heat and melts at 2°C.", detail: "与周围物质交换热量，达到2°C融化。" },
  Gas: { zh: "气体", category: "Environment", description: "A mobile, highly flammable gas.", detail: "易流动、可燃的气体。" },
  Wood: { zh: "木材", category: "Life", description: "A sturdy material that burns and can be broken down by organisms.", detail: "坚固的有机物，可以燃烧，也可被生物分解。" },
  Plant: { zh: "植物", category: "Life", description: "Grows especially well in contact with water.", detail: "接触水时更容易生长。" },
  Fungus: { zh: "真菌", category: "Life", description: "Spreads across nearby materials.", detail: "向周围物质蔓延。" },
  Seed: { zh: "种子", category: "Life", description: "Can grow on sand, plants and fungus.", detail: "可在沙、植物或真菌附近生长。" },
  Mite: { zh: "螨虫", category: "Life", description: "Moves around, eats wood and plants, and is attracted to dust.", detail: "能够活动、取食木材和植物，并与彩尘产生交互。" },
  Fire: { zh: "火", category: "Environment", description: "Ignites combustible neighbors and creates rising flow.", detail: "引燃附近可燃物，并产生上升气流。" },
  Lava: { zh: "熔岩", category: "Environment", description: "Hot liquid rock; transfers heat and solidifies at 700°C.", detail: "向周围传热，冷却至700°C凝固成岩石。" },
  Acid: { zh: "酸", category: "Environment", description: "Corrodes other materials on contact.", detail: "接触其他物质时发生腐蚀。" },
  Oil: { zh: "油", category: "Environment", description: "Floats above water and produces smoke when ignited.", detail: "浮在水上，燃烧时产生烟雾。" },
  Dust: { zh: "彩尘", category: "Classic", description: "Colorful falling particles that react to pressure and fire.", detail: "彩色颗粒，遇压力或火焰可发生剧烈反应。" },
  Rocket: { zh: "火箭", category: "Classic", description: "Bursts into copies of the first material it touches.", detail: "接触物质后，可爆发为该物质的复制颗粒。原版经典元素。" },
  Wall: { zh: "墙", category: "Tools", description: "Indestructible boundary material.", detail: "不可破坏的边界材料，可用于划分地形和水体。" },
  Cloner: { zh: "复制器", category: "Tools", description: "Copies the first material it touches.", detail: "持续复制首次接触的物质。" },
  Empty: { zh: "橡皮擦", category: "Tools", description: "Erases material from the world.", detail: "清除画笔覆盖的物质。" },
  Steam: { zh: "蒸汽", category: "Environment", description: "Nonflammable water vapor rises and condenses at 85°C.", detail: "不可燃的水蒸气，向上运动，冷却至85°C凝结成水。" },
  Heat: { zh: "加热", category: "Tools", description: "Raise local temperature with the brush.", detail: "提高画笔范围内的温度，不改变物质数量。" },
  Cool: { zh: "冷却", category: "Tools", description: "Lower local temperature with the brush.", detail: "降低画笔范围内的温度，不改变物质数量。" },
  Temp: { zh: "测温", category: "Tools", description: "Touch the map to read its temperature.", detail: "点击或触摸地图，查看该位置的温度。" },
  Wind: { zh: "风", category: "Tools", description: "Drag to move air and blow loose particles around.", detail: "在地图中拖动，产生气流并推动松散颗粒。" },
};

export const elementGroups = ["Environment", "Life", "Tools", "Classic"];
