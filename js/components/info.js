import React from "react";
import { getLanguage } from "../language";
import { elementInfo } from "../element-info";

const Info = () => {
  if (getLanguage() === "zh") {
    return (
      <div className="Info" lang="zh-CN">
        <h1>Sandspiel</h1>
        <p>原作作者：<a href="https://maxbittker.com">Max Bittker</a></p>
        <p>这是一款自由创造的落沙沙盒游戏。选择元素和画笔大小，在地图上绘制，观察不同物质的自然交互。</p>
        <p>本项目基于原作的 MIT 许可，向自然生态模拟方向发展。<a href="https://github.com/SeptYagu/sandspiel">项目源码</a></p>
        <hr />
        <h2>元素说明</h2>
        {Object.entries(elementInfo).map(([name, item]) => (
          <React.Fragment key={name}><h4>{item.zh}</h4><p>{item.detail}</p></React.Fragment>
        ))}
      </div>
    );
  }
  return (
    <div className="Info">
      <h1>Sandspiel </h1>
      <p>
        Created by <a href="https://maxbittker.com">max bittker</a>
      </p>
      <hr />
      <br />
      <p>
        <a href="https://apps.apple.com/app/id6757886943" target="_blank">
          <img
            src="/assets/App_Store_Badge.svg.png"
            alt="Download on the App Store"
            className="app-store-badge"
          />
        </a>
      </p>
      <p>
        See also:{" "}
        <a href="https://studio.sandspiel.club/" target="_blank">
          Sandspiel Studio
        </a>{" "}
        and{" "}
        <a href="https://orb.farm" target="_blank">
          orb.farm
        </a>
        <img src="https://orb.farm/assets/favicon.ico" className="link-icon" />
      </p>
      <br />
      <p>
        Welcome, and thanks for coming by! I hope that you enjoy exploring this
        small game, and it brings you some calm.{" "}
      </p>
      <p>
        Growing up, "falling sand" games like this one provided me hours of
        entertainment and imagination. I want to particularly thank ha55ii's{" "}
        <a href="https://dan-ball.jp/en/javagame/dust/">Powder Game</a> as the
        primary inspiration for sandspiel.
      </p>
      <br />
      <p>
        If you want to read more the inspiration, architecture, and history of
        the game, I wrote a blog post (it gets technical in the middle):&nbsp;
        <a href="https://maxbittker.com/making-sandspiel">Making Sandspiel</a>
      </p>
      <br />
      <p>
        If you'd like, you can view the{" "}
        <a href="https://github.com/maxbittker/sandspiel">source code</a> or{" "}
        <a href="https://github.com/maxbittker/sandspiel/issues">report bugs</a>{" "}
        on github or feel free to reach out on twitter and I'll try to answer!
      </p>
      <br />
      <p>
        Lastly, I want to say that if you enjoy this game or share your artwork
        on it, your opinion is important to me and I want to do my best to
        ensure sandspiel is a friendly and kind place to play, without bullying,
        racism, transphobia, homophobia, or any other forms of bigotry. If something is wrong or there's some way I can
        help, feel free to contact me at <a href="mailto:maxbittker@gmail.com">maxbittker@gmail.com</a> or <a href="https://twitter.com/maxbittker">@maxbittker on twitter.</a>
      </p>
      <br />
      <hr />
      <br />
      <h2>Element Information:</h2>
      <h4>Wall </h4>
      Indestructible.
      <h4>Sand </h4>
      Sinks in water.
      <h4>Water </h4>
      Flows downhill, freezes at −2°C and boils at 100°C. Warm water can evaporate at night through an open air path.
      <h4>Stone </h4>
      Forms arches, turns into sand under pressure.
      <h4>Ice </h4>
      Exchanges heat and melts at 2°C.
      <h4>Gas </h4>
      Highly Flammable!
      <h4>Cloner </h4>
      Copies the first element it touches. 
      <h4>Mite </h4>
      Grazes grass, tree leaves, seeds and fungi. It drinks from water or thawed damp soil and flees predators.
      <h4>Wood </h4>
      Porous wood decomposes when colonized by moist fungi.
      <h4>Plant </h4>
      Needs light, moisture, nutrients and contact with rooted tissue.
      <h4>Fungus </h4>
      Decomposes damp litter and wood. Water and vapor pass through. Each layer blocks 1% of incoming light.
      <h4>Seed </h4>
      Sprouts even in darkness on moist, fertile soil or litter. Tree seeds need soil. Both can emerge through up to three layers of thawed soil, litter or water.
      <h4>Fire </h4>
      Hot!
      <h4>Lava </h4>
      Transfers heat and solidifies at 700°C.
      <h4>Steam</h4>
      Hot steam condenses at 85°C; cool evaporated moisture forms clouds in the upper atmosphere.
      <h4>Cloud</h4>
      Suspended water droplets drift in the wind and fall as rain; clouds shade the ground.
      <h4>Soil</h4>
      Absorbs rain, holds water, supports seepage and slowly releases moisture to the atmosphere.
      <h4>Organic matter</h4>
      Decomposes into fertile soil near water or moist soil at suitable temperatures.
      <h4>Animal food chain</h4>
      Mites graze plants and seeds; predators hunt mites. Both need food and water, reproduce from reserves, and become litter when they die.
      <h4>Plant ecology</h4>
      Each layer of living tissue, litter or wood transmits 99% of incoming light. Water and gases can pass through these layers. Shoots spend stored reserves to emerge. Photosynthesis needs light and water. Dead plants become organic matter, and fungi accelerate decomposition.
      <h4>Heat, Cool and Ecology data</h4>
      Modify temperature with brushes. The Ecology data panel shows live contours for temperature, light and soil, plant and animal resources.
      <h4>Acid </h4>
      Corrodes other elements.
      <h4>Dust </h4>
      Pretty, but dangerously explosive.
      <h4>Oil </h4>
      Produces smoke when set on fire.
      <h4>Rocket </h4>
      Explodes into copies of the first element it touches.
      <h4>Empty </h4>
      Erases.
      <hr />
      <hr />
      <hr />
      <hr />
    </div>
  );
};

export default Info;
