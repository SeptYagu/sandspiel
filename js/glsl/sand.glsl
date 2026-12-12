precision highp float;
uniform float t;
uniform float dpi;
uniform vec2 resolution;
uniform bool isSnapshot;
uniform float daylight;
uniform sampler2D backBuffer;
uniform sampler2D data;

varying vec2 uv;

// clang-format off
#pragma glslify: hsv2rgb = require('glsl-hsv2rgb')
#pragma glslify: snoise3 = require(glsl-noise/simplex/3d)
#pragma glslify: snoise2 = require(glsl-noise/simplex/2d)
#pragma glslify: random = require(glsl-random)

// clang-format on

void main() {
  vec3 color;
  //   float r = abs(sin(t / 25.));
  //   if (length(uv) < r && length(uv) > r - 0.1) {
  // color = hsv2rgb(vec3(sin(t * 0.01), 0.5, 0.5));

  vec2 textCoord = ((uv * vec2(0.5, -0.5)) + vec2(0.5)).yx;
  // vec3 bb = texture2D(backBuffer, (uv * 0.5) + vec2(0.5)).rgb;

  vec4 data = texture2D(data, textCoord);
  int type = int((data.r * 255.) + 0.1);
  float hue = 0.0;
  float saturation = 0.6;
  float lightness = 0.3 + data.g * 0.5;
  float noise = 0.0;
  if (type == 3 || type == 6 || type == 8 || type == 12 || type == 20 || type == 21) {
    noise = snoise3(vec3(floor(uv * resolution / dpi), t * 0.05));
  }
  float a = 1.0;

  if (type == 0) {
    hue = 0.0;
    saturation = 0.1;
    lightness = 0.1;
    a = 0.1;
    if (isSnapshot) {
      saturation = 0.05;
      lightness = 1.01;
      a = 1.0;
    }
  } else if (type == 1) {
    hue = 0.1;
    saturation = 0.1;
    lightness = 0.4;
  } else if (type == 2) {
    hue = 0.1;
    saturation = 0.5;
    lightness += 0.3;
  } else if (type == 3) { // water
    hue = 0.6;
    lightness = 0.7 + data.g * 0.25 + noise * 0.1;
    int polarity = int( mod(data.g * 255. ,2.) + 0.1);
    if(polarity == 0){
      lightness += 0.01;
    }

  } else if (type == 4) { // gas
    hue = 0.0;
    lightness += 0.4;
    saturation = 0.2 + (data.b * 1.5);
  } else if (type == 5) { // clone
    hue = 0.9;
    saturation = 0.3;
  } else if (type == 6) { // fire
  
    hue = (data.g * 0.1);
    saturation = 0.7;

    lightness = 0.7 + (data.g * 0.3) + ((noise + 0.8) * 0.5);
    if(isSnapshot){
      lightness -=0.2;
    }
  } else if (type == 7) { // wood
    hue = (data.g * 0.1);
    saturation = 0.3;
    lightness = 0.3 + data.g * 0.3;
  } else if (type == 8) { // lava
    hue = (data.g * 0.1);
    lightness = 0.7 + data.g * 0.25 + noise * 0.1;
  } else if (type == 9) { // ice
    hue = 0.515;
    saturation = 0.19;
    lightness = 0.88 + data.g * 0.12;
  } else if (type == 10) { // sink
    hue = 0.9;
    saturation = 0.4;
    lightness = 1.0;
   } else if (type == 11) { // resource-limited plants
    float vitality = clamp(data.g * 2.55, 0., 1.);
    hue = 0.12 + vitality * 0.22;
    saturation = 0.45 + vitality * 0.2;
    lightness = 0.55 + vitality * 0.22;
  } else if (type == 12) { // acid
    hue = 0.18;
    saturation = 0.9;
    lightness = 0.8 + data.g * 0.2 + noise * 0.05;
  } else if (type == 13) { // stone
    hue = -0.4 + (data.g * 0.5);
    saturation = 0.1;
    // lightness = 0.2 + data.g * 0.5;
  } else if (type == 14) { // dust
    hue = (data.g * 2.0) + t * .0008;
    saturation = 0.4;
    lightness = 0.8;
  } else if (type == 15) { // mite
    hue = 0.8;
    saturation = 0.9;
    lightness = 0.48 + clamp(data.g*2.55,0.,1.)*0.38;
  } else if (type == 16) { // oil
    hue = (data.g * 5.0) + t * .008;

    saturation = 0.2;
    lightness = 0.3;
  } else if (type == 17) { // Rocket
    hue = 0.0;
    saturation = 0.4 + data.b;
    lightness = 0.9;
  } else if (type == 18) { // fungus
    // Static flecks break up the solid white mat without animated noise.
    float fleck = random(floor(textCoord * 1024.));
    float vigor = clamp(data.g * 2.55, 0., 1.);
    hue = 0.085 + 0.03 * vigor;
    saturation = 0.12 + 0.23 * (1. - vigor);
    lightness = 0.56 + 0.23 * vigor + 0.18 * fleck;
  } else if (type == 19) { // seed/flower

    hue = fract(fract(data.b * 2.) * 0.5) - 0.3;
    saturation = 0.7 * (data.g + 0.4) + data.b * 0.2;
    lightness = 0.9 * (data.g + 0.9);
  } else if (type == 20) { // steam: nonflammable water vapor
    hue = 0.55;
    saturation = 0.15;
    lightness = 0.85 + noise * 0.07;
  } else if (type == 21) { // suspended cloud droplets
    hue = 0.58;
    saturation = 0.09;
    lightness = 0.93 + noise * 0.06;
  } else if (type == 22) { // soil: fertility in ra, water in rb
    float wet = clamp(data.b * 255. / 6., 0., 1.);
    float fertile = clamp(data.g * 255. / 15., 0., 1.);
    hue = 0.085 - fertile * 0.015;
    saturation = 0.45 + wet * 0.15;
    lightness = 0.62 - wet * 0.24 - fertile * 0.08;
  } else if (type == 23) { // litter / organic matter
    hue = 0.12;
    saturation = 0.6;
    lightness = 0.50 + clamp(data.b * 255. / 96., 0., 1.) * 0.08;
  } else if (type == 24) { // predator
    hue = 0.015;
    saturation = 0.85;
    lightness = 0.40 + clamp(data.g*2.55,0.,1.)*0.42;
  } else if (type == 25) { // acorn
    hue = 0.135; saturation = 0.74; lightness = 0.58;
  } else if (type == 26) { // root
    hue = 0.09; saturation = 0.68; lightness = 0.34;
  } else if (type == 27) { // stem
    hue = 0.108; saturation = 0.63; lightness = 0.46;
  } else if (type == 28) { // oak leaf
    hue = 0.275; saturation = 0.71; lightness = 0.40 + clamp(data.g*1.27,0.,1.)*0.26;
  }
  if (isSnapshot == false) {
    lightness *= (0.975 + snoise2(floor(uv * resolution / dpi)) * 0.025);
  }
  color = hsv2rgb(vec3(hue, saturation, lightness));
  if (!isSnapshot && type != 6 && type != 8) {
    color *= mix(vec3(0.67,0.76,0.94),vec3(1.0),daylight);
  }
  gl_FragColor = vec4(color, a);
}